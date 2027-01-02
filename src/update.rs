//! Mises à jour, façon Discord : Baskul cherche la dernière version de son
//! canal parmi les Releases de GitHub, la télécharge en arrière-plan et vérifie son
//! empreinte SHA-256 ; il ne reste qu'à redémarrer pour l'installer (menu de
//! l'icône ou fenêtre de réglages).
//!
//! Les téléchargements passent par `curl`, présent sur macOS et sur Windows
//! (depuis Windows 10 1803) : aucune bibliothèque TLS à embarquer.

use crate::config;
use crate::i18n;
use crate::protocol::UpdateProgress;
use crate::version::{Channel, Version, is_newer};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Dépôt dont les Releases sont suivies.
pub const REPO: &str = "StarbreakersNet/baskul";
/// Première vérification après le démarrage, puis intervalle.
const FIRST_CHECK: Duration = Duration::from_secs(30);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);
/// Fichier des empreintes publié avec chaque Release.
const SUMS: &str = "SHA256SUMS";
/// Les versions d'avant refusent le réglage `channel` et ne démarreraient pas.
const OLDEST_GO_BACK: &str = "0.13.0";
const NOT_PUBLISHED: &str = "aucune version publiée (dépôt introuvable ou privé)";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum State {
    /// Pas encore vérifié.
    Idle,
    Checking,
    UpToDate,
    /// Nouvelle version, à installer à la main (Linux, ou installation
    /// automatique impossible).
    Available {
        version: String,
        notes: String,
        url: String,
    },
    Downloading {
        version: String,
        done: u64,
        total: u64,
    },
    /// Téléchargée et vérifiée : un redémarrage l'installe.
    Ready {
        version: String,
        notes: String,
        url: String,
    },
    Installing {
        version: String,
    },
    Error {
        message: String,
    },
}

struct Shared {
    state: State,
    /// Dernière vérification (ms depuis 1970).
    checked_at: Option<u64>,
    /// Archive téléchargée, prête à installer.
    archive: Option<PathBuf>,
    go_back: Option<Release>,
    busy: bool,
}

static SHARED: Mutex<Shared> =
    Mutex::new(Shared { state: State::Idle, checked_at: None, archive: None, go_back: None, busy: false });

static CHANNEL: OnceLock<Channel> = OnceLock::new();

/// Au démarrage. Une beta ou une alpha installée à la main enregistre son canal :
/// sa machine y reste une fois passée à la stable du même numéro.
pub fn start_channel(config_path: &Path, chosen: Option<Channel>) {
    let channel = chosen.unwrap_or_else(|| Channel::of(crate::VERSION));
    let _ = CHANNEL.set(channel);
    if chosen.is_none() && channel != Channel::Stable {
        if let Err(e) = save_channel(config_path, channel) {
            log::warn!("canal de mise à jour non enregistré : {e}");
        }
    }
}

fn save_channel(config_path: &Path, channel: Channel) -> Result<(), String> {
    let (mut cfg, _) = config::load_or_create(config_path)?;
    cfg.updates.channel = Some(channel);
    config::write_config(config_path, &cfg)
}

fn channel() -> Channel {
    *CHANNEL.get_or_init(|| Channel::of(crate::VERSION))
}

fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

fn set_state(state: State) {
    shared().state = state;
}

pub fn state() -> State {
    shared().state.clone()
}

/// État pour la fenêtre de réglages.
pub fn info() -> serde_json::Value {
    let s = shared();
    let mut v = serde_json::to_value(&s.state).unwrap_or_default();
    v["current"] = crate::VERSION.into();
    v["channel"] = serde_json::json!(channel());
    v["checkedAt"] = s.checked_at.into();
    v["canInstall"] = can_install().into();
    v["goBackVersion"] = s.go_back.as_ref().map(|r| r.version.clone()).into();
    v["releases"] = format!("https://github.com/{REPO}/releases").into();
    v
}

/// Version prête à installer (menu de l'icône).
pub fn ready_version() -> Option<String> {
    match state() {
        State::Ready { version, .. } => Some(version),
        _ => None,
    }
}

/// État pour la principale, qui met à jour toutes les machines.
pub fn progress() -> UpdateProgress {
    match state() {
        State::Idle | State::UpToDate => UpdateProgress::Idle,
        State::Checking => UpdateProgress::Downloading { done: 0, total: 0 },
        State::Downloading { done, total, .. } => UpdateProgress::Downloading { done, total },
        State::Ready { version, .. } => UpdateProgress::Ready { version },
        State::Available { .. } if can_install() => UpdateProgress::Failed { reason: i18n::t("update.downloadFailed") },
        State::Available { .. } => UpdateProgress::Manual,
        State::Installing { .. } => UpdateProgress::Installing,
        State::Error { message } => UpdateProgress::Failed { reason: message },
    }
}

/// Vérifications automatiques : peu après le démarrage, puis toutes les six
/// heures.
pub fn start_auto_check() {
    let _ = std::thread::Builder::new().name("baskul-update".into()).spawn(|| {
        // Canal plus stable que la version en place : le retour se propose sans attendre.
        if Version::parse(crate::VERSION).is_some_and(|v| !channel().accepts(v)) {
            check(false);
        }
        std::thread::sleep(FIRST_CHECK);
        loop {
            check(false);
            std::thread::sleep(CHECK_EVERY);
        }
    });
}

/// Vérifie maintenant, dans un thread (bouton de la fenêtre de réglages).
pub fn check_in_background() {
    let _ = std::thread::Builder::new().name("baskul-update-check".into()).spawn(|| check(true));
}

/// Cherche une nouvelle version et la télécharge.
fn check(manual: bool) {
    {
        let mut s = shared();
        // Déjà en cours, ou déjà prête : rien à refaire.
        if s.busy || matches!(s.state, State::Ready { .. } | State::Installing { .. }) {
            return;
        }
        s.busy = true;
        s.state = State::Checking;
    }
    search(manual, channel());
}

/// Cherche et télécharge la dernière version, et attend la fin. Une version
/// déjà prête est gardée, sauf si une plus récente est parue depuis.
pub fn prepare_latest() {
    prepare(channel());
}

/// Pareil, pour la version que demande la principale, même si le canal de cette
/// machine ne la propose pas.
pub fn prepare_requested(version: &str) {
    prepare(channel_reaching(version, channel()));
}

/// Le moins stable des deux canaux, celui de `version` et `own`.
fn channel_reaching(version: &str, own: Channel) -> Channel {
    own.min(Channel::of(version))
}

fn prepare(channel: Channel) {
    match reserve() {
        Some(State::Ready { version, .. }) => refresh(&version, channel),
        Some(_) => search(true, channel),
        None => {}
    }
}

/// Attend la fin de la recherche en cours et prend sa place. Renvoie l'état
/// trouvé ; `None` : une installation est en cours.
fn reserve() -> Option<State> {
    loop {
        {
            let mut s = shared();
            if matches!(s.state, State::Installing { .. }) {
                return None;
            }
            if !s.busy {
                let found = s.state.clone();
                s.busy = true;
                if !matches!(found, State::Ready { .. }) {
                    s.state = State::Checking;
                }
                return Some(found);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Remplace la version `ready`, déjà téléchargée, si une plus récente est parue.
fn refresh(ready: &str, channel: Channel) {
    let newer = match find_update(channel) {
        Ok(Found::Newer(release)) => Some(release),
        Ok(_) => None,
        Err(e) => {
            log::warn!("recherche de mise à jour : {e}");
            None
        }
    };
    let mut s = shared();
    s.checked_at = Some(now_ms());
    match newer {
        Some(release) if is_newer(&release.version, ready) && matches!(s.state, State::Ready { .. }) => {
            s.archive = None;
            s.state = State::Checking;
            drop(s);
            fetch(release);
        }
        _ => s.busy = false,
    }
}

fn search(manual: bool, searched: Channel) {
    let result = find_update(searched);
    {
        let mut s = shared();
        s.checked_at = Some(now_ms());
        // La principale peut faire chercher sur un autre canal que celui de cette machine.
        if let (Ok(found), true) = (&result, searched == channel()) {
            s.go_back = found.go_back().filter(|r| r.asset.is_some() && can_install()).cloned();
        }
    }
    match result {
        Ok(Found::Newer(release)) => fetch(release),
        Ok(Found::GoBack(_) | Found::Nothing) => {
            if manual {
                log::info!("Baskul est à jour ({})", crate::VERSION);
            }
            finish(State::UpToDate);
        }
        Err(e) => {
            log::warn!("recherche de mise à jour : {e}");
            finish(State::Error { message: e });
        }
    }
}

/// Télécharge une nouvelle version.
fn fetch(release: Release) {
    log::info!("nouvelle version disponible : {}", release.version);
    let available =
        State::Available { version: release.version.clone(), notes: release.notes.clone(), url: release.url.clone() };
    let (Some(asset), true) = (release.asset.clone(), can_install()) else {
        finish(available);
        return;
    };
    match download(&release, &asset) {
        Ok(path) => {
            log::info!("version {} téléchargée et vérifiée : prête à installer", release.version);
            let mut s = shared();
            s.archive = Some(path);
            s.busy = false;
            s.state = State::Ready { version: release.version, notes: release.notes, url: release.url };
        }
        Err(e) => {
            log::warn!("téléchargement de la mise à jour : {e}");
            finish(available);
        }
    }
}

/// Télécharge la version plus ancienne que propose le canal, l'installe et
/// redémarre. Elle ne passe jamais par `State::Ready` : "Tout mettre à jour" la
/// prendrait pour une nouvelle version.
pub fn go_back() -> Result<(), String> {
    let (release, asset) = {
        let mut s = shared();
        if s.busy || matches!(s.state, State::Installing { .. }) {
            return Err(i18n::t("update.alreadyRunning"));
        }
        let found = s.go_back.clone().and_then(|r| r.asset.clone().map(|asset| (r, asset)));
        let (release, asset) = found.ok_or_else(|| i18n::t("update.noOlderVersion"))?;
        s.busy = true;
        s.archive = None;
        s.state = State::Downloading { version: release.version.clone(), done: 0, total: asset.size };
        (release, asset)
    };
    std::thread::Builder::new()
        .name("baskul-go-back".into())
        .spawn(move || {
            log::info!("retour à la version {}", release.version);
            match download(&release, &asset) {
                Ok(archive) => {
                    finish(State::Installing { version: release.version.clone() });
                    install_archive(&archive, &release.version, None);
                }
                Err(e) => {
                    log::warn!("téléchargement de la version {} : {e}", release.version);
                    finish(State::Error { message: e });
                }
            }
        })
        .map(drop)
        .map_err(|e| {
            finish(State::Error { message: e.to_string() });
            e.to_string()
        })
}

fn finish(state: State) {
    let mut s = shared();
    s.state = state;
    s.busy = false;
}

/// Installation automatique possible : macOS (dans Baskul.app) et Windows.
fn can_install() -> bool {
    match std::env::consts::OS {
        "macos" => std::env::current_exe().ok().and_then(|e| crate::platform::app_bundle(&e)).is_some(),
        "windows" => true,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Recherche
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Clone, PartialEq)]
struct Release {
    version: String,
    notes: String,
    url: String,
    /// Archive pour ce système.
    asset: Option<GhAsset>,
    sums: Option<GhAsset>,
}

/// Archive publiée pour ce système.
fn asset_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "Baskul-macOS.zip",
        "windows" => "Baskul-Windows.zip",
        _ => "Baskul-Linux.tar.gz",
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Found {
    Newer(Release),
    /// Plus ancienne que celle en place, qui vient d'un canal moins stable.
    GoBack(Release),
    Nothing,
}

impl Found {
    fn go_back(&self) -> Option<&Release> {
        match self {
            Found::GoBack(release) => Some(release),
            _ => None,
        }
    }
}

fn find_update(channel: Channel) -> Result<Found, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=100");
    let out = curl().args(["-H", "Accept: application/vnd.github+json", &url]).output().map_err(curl_missing)?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(if err.contains("404") {
            NOT_PUBLISHED.into()
        } else {
            format!("GitHub injoignable ({})", err.trim())
        });
    }
    parse_releases(&String::from_utf8_lossy(&out.stdout), crate::VERSION, channel, asset_name())
}

fn parse_releases(json: &str, current: &str, channel: Channel, asset: &str) -> Result<Found, String> {
    let releases: Vec<GhRelease> =
        serde_json::from_str(json).map_err(|e| format!("réponse de GitHub illisible : {e}"))?;
    if releases.is_empty() {
        return Err(NOT_PUBLISHED.into());
    }
    let newest = releases
        .into_iter()
        .filter_map(|r| Some((r.version()?, r)))
        .filter(|(version, _)| channel.accepts(*version))
        .max_by_key(|(version, _)| *version);
    let (Some((version, release)), Some(current)) = (newest, Version::parse(current)) else {
        return Ok(Found::Nothing);
    };
    let can_go_back =
        !channel.accepts(current) && Version::parse(OLDEST_GO_BACK).is_some_and(|oldest| version >= oldest);
    Ok(match version.cmp(&current) {
        Ordering::Greater => Found::Newer(release.into_release(asset)),
        Ordering::Less if can_go_back => Found::GoBack(release.into_release(asset)),
        _ => Found::Nothing,
    })
}

impl GhRelease {
    fn number(&self) -> &str {
        self.tag_name.trim().trim_start_matches(['v', 'V'])
    }

    /// Une stable encore marquée "pre-release" sur GitHub n'est pas publiée pour tous.
    fn version(&self) -> Option<Version> {
        Version::parse(self.number()).filter(|v| v.channel() != Channel::Stable || !self.prerelease)
    }

    fn into_release(self, asset: &str) -> Release {
        let find = |name: &str| self.assets.iter().find(|a| a.name == name).cloned();
        Release {
            version: self.number().to_string(),
            asset: find(asset),
            sums: find(SUMS),
            notes: self.body.unwrap_or_default(),
            url: self.html_url,
        }
    }
}

// ---------------------------------------------------------------------------
// Téléchargement
// ---------------------------------------------------------------------------

fn curl() -> Command {
    let mut c = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    c.args(["-fsSL", "--connect-timeout", "20", "--retry", "2", "-A"]).arg(format!("Baskul/{}", crate::VERSION));
    c.stdin(Stdio::null());
    no_window(&mut c);
    c
}

/// Windows : pas de fenêtre de console pour les outils lancés.
fn no_window(_c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        _c.creation_flags(CREATE_NO_WINDOW);
    }
}

fn curl_missing(e: std::io::Error) -> String {
    format!("curl introuvable ({e})")
}

fn update_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("Baskul").join("update")
}

fn download(release: &Release, asset: &GhAsset) -> Result<PathBuf, String> {
    let dir = update_dir();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{} : {e}", dir.display()))?;
    let expected = match &release.sums {
        Some(sums) => {
            let out = curl().arg(&sums.browser_download_url).output().map_err(curl_missing)?;
            if !out.status.success() {
                return Err(format!("{SUMS} : téléchargement impossible"));
            }
            Some(
                checksum_for(&String::from_utf8_lossy(&out.stdout), &asset.name)
                    .ok_or_else(|| format!("{SUMS} : pas d'empreinte pour {}", asset.name))?,
            )
        }
        None => {
            log::warn!("pas de fichier {SUMS} dans la Release : seule la taille est vérifiée");
            None
        }
    };
    let path = dir.join(&asset.name);
    let mut child = curl()
        .arg("-o")
        .arg(&path)
        .arg(&asset.browser_download_url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(curl_missing)?;
    let started = Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            break st;
        }
        if started.elapsed() > Duration::from_secs(30 * 60) {
            let _ = child.kill();
            return Err("téléchargement trop long".into());
        }
        let done = std::fs::metadata(&path).map_or(0, |m| m.len());
        set_state(State::Downloading { version: release.version.clone(), done, total: asset.size });
        std::thread::sleep(Duration::from_millis(250));
    };
    if !status.success() {
        return Err(format!("téléchargement de {} impossible", asset.name));
    }
    let data = std::fs::read(&path).map_err(|e| e.to_string())?;
    if data.len() as u64 != asset.size {
        return Err(format!("{} : taille inattendue ({} octets au lieu de {})", asset.name, data.len(), asset.size));
    }
    if let Some(expected) = expected {
        let actual = hex(&Sha256::digest(&data));
        if actual != expected {
            let _ = std::fs::remove_file(&path);
            return Err(format!("{} : empreinte SHA-256 incorrecte", asset.name));
        }
    }
    Ok(path)
}

/// Empreinte d'un fichier dans un `SHA256SUMS` (`<hex>  <nom>` ou
/// `<hex> *<nom>`).
fn checksum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim_start().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

// ---------------------------------------------------------------------------
// Installation
// ---------------------------------------------------------------------------

/// Installe la version téléchargée puis redémarre Baskul (menu de l'icône,
/// fenêtre de réglages). Les fichiers sont remplacés depuis un thread ; la boucle
/// principale redémarre ensuite comme après un changement de réglages.
/// `settings` : demandé par la fenêtre de réglages (fichier de configuration),
/// qui se ferme pendant l'installation et que Baskul rouvre ensuite.
pub fn install(settings: Option<PathBuf>) -> Result<(), String> {
    let (archive, version) = {
        let mut s = shared();
        let (Some(archive), State::Ready { version, .. }) = (s.archive.clone(), s.state.clone()) else {
            return Err("aucune mise à jour prête".into());
        };
        s.state = State::Installing { version: version.clone() };
        (archive, version)
    };
    let _ = std::thread::Builder::new()
        .name("baskul-update-install".into())
        .spawn(move || install_archive(&archive, &version, settings));
    Ok(())
}

fn install_archive(archive: &Path, version: &str, settings: Option<PathBuf>) {
    log::info!("installation de la version {version}…");
    // Chemin d'origine, relevé avant que l'installation ne déplace le
    // programme en cours : c'est lui qu'il faudra relancer.
    let exe = std::env::current_exe();
    let result = if cfg!(target_os = "macos") { install_macos(archive) } else { install_files(archive) };
    match result {
        Ok(()) => {
            log::info!("version {version} installée : redémarrage");
            if let Ok(exe) = exe {
                crate::platform::set_relaunch_exe(exe);
            }
            if settings.is_some() {
                let _ = std::fs::write(reopen_marker(), b"");
            }
            crate::api::request_restart();
        }
        Err(e) => {
            log::error!("installation de la mise à jour impossible : {e}");
            let url = format!("https://github.com/{REPO}/releases/tag/{version}");
            {
                let mut s = shared();
                s.archive = None;
                s.state = State::Error { message: format!("installation impossible : {e} — {url}") };
            }
            // La fenêtre de réglages s'est fermée : elle revient avec l'erreur.
            if let Some(path) = settings {
                std::thread::sleep(Duration::from_secs(1));
                crate::platform::open_settings(&path, false);
            }
        }
    }
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let mut c = Command::new(program);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null());
    no_window(&mut c);
    let out = c.output().map_err(|e| format!("{program} : {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("{program} : {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

/// macOS : la nouvelle Baskul.app remplace l'ancienne, au même endroit.
fn install_macos(archive: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bundle = crate::platform::app_bundle(&exe).ok_or("Baskul ne tourne pas depuis Baskul.app")?;
    let parent = bundle.parent().ok_or("dossier de Baskul.app introuvable")?;
    // Dossier de travail à côté de l'app : les renommages restent sur le
    // même disque.
    let work = parent.join(format!(".baskul-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)
        .map_err(|e| format!("écriture impossible dans {} ({e}) : droits insuffisants ?", parent.display()))?;
    let result = (|| {
        run("/usr/bin/ditto", &["-x".as_ref(), "-k".as_ref(), archive.as_os_str(), work.as_os_str()])?;
        let new = work.join("Baskul.app");
        if !new.join("Contents/MacOS/baskul").is_file() {
            return Err("archive inattendue (Baskul.app absente)".to_string());
        }
        let old = work.join("Baskul-old.app");
        std::fs::rename(&bundle, &old).map_err(|e| format!("{} : {e}", bundle.display()))?;
        if let Err(e) = std::fs::rename(&new, &bundle) {
            let _ = std::fs::rename(&old, &bundle);
            return Err(format!("{} : {e}", bundle.display()));
        }
        // Téléchargée par curl, l'app n'a normalement pas d'attribut de
        // quarantaine ; on s'en assure.
        let _ = run("/usr/bin/xattr", &["-dr".as_ref(), "com.apple.quarantine".as_ref(), bundle.as_os_str()]);
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Windows (et Linux) : les programmes sont remplacés à côté de l'actuel.
/// Un programme en cours d'exécution ne peut pas être effacé mais peut être
/// renommé : l'ancien devient `….old`, effacé au démarrage suivant.
fn install_files(archive: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("dossier de Baskul introuvable")?.to_path_buf();
    let work = update_dir().join("extract");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let tar = if cfg!(windows) { "tar.exe" } else { "tar" };
    run(tar, &["-xf".as_ref(), archive.as_os_str(), "-C".as_ref(), work.as_os_str()])?;
    // Archive : un dossier (Baskul\ ou baskul/) avec le programme.
    let ext = std::env::consts::EXE_SUFFIX;
    let main = format!("baskul{ext}");
    let src = std::fs::read_dir(&work)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.join(&main).is_file())
        .ok_or("archive inattendue (programme absent)")?;
    replace_programs(&[(src.join(&main), exe.clone())])?;
    // Programme de réglages séparé des versions 0.7 et antérieures : devenu inutile.
    let settings = dir.join(format!("baskul-settings{ext}"));
    if settings.is_file() && std::fs::rename(&settings, old_path(&settings)).is_err() {
        log::warn!("{} : ancienne app de réglages laissée en place", settings.display());
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(())
}

/// Remplace chaque programme `(nouveau, cible)` ; en cas d'échec, tout
/// revient à l'état d'origine.
fn replace_programs(pairs: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    let mut done: Vec<(&Path, PathBuf)> = Vec::new();
    for (new, target) in pairs {
        if !new.is_file() {
            continue;
        }
        let old = old_path(target);
        let _ = std::fs::remove_file(&old);
        let moved = target.exists();
        let step = (|| {
            if moved {
                std::fs::rename(target, &old)?;
            }
            std::fs::copy(new, target).map(drop)
        })();
        if let Err(e) = step {
            // Retour à l'état d'origine.
            if moved {
                let _ = std::fs::rename(&old, target);
            }
            for (target, old) in done.into_iter().rev() {
                let _ = std::fs::remove_file(target);
                let _ = std::fs::rename(&old, target);
            }
            return Err(format!("{} : {e}", target.display()));
        }
        if moved {
            done.push((target, old));
        }
    }
    Ok(())
}

fn old_path(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    target.with_file_name(name)
}

/// Marque "rouvrir la fenêtre de réglages après la mise à jour".
fn reopen_marker() -> PathBuf {
    crate::config::config_dir().join(".reopen-settings")
}

/// Au démarrage : la fenêtre de réglages a lancé la mise à jour ; elle se rouvre.
pub fn take_reopen_settings() -> bool {
    std::fs::remove_file(reopen_marker()).is_ok()
}

/// Au démarrage : restes d'une installation précédente.
pub fn cleanup() {
    let Ok(exe) = std::env::current_exe() else { return };
    let ext = std::env::consts::EXE_SUFFIX;
    if let Some(dir) = exe.parent() {
        for name in [format!("baskul{ext}"), format!("baskul-settings{ext}")] {
            let _ = std::fs::remove_file(old_path(&dir.join(name)));
        }
    }
    let _ = std::fs::remove_dir_all(update_dir());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_is_read_from_github_json() {
        let json = r#"[{
            "tag_name": "v0.7.1",
            "html_url": "https://github.com/StarbreakersNet/baskul/releases/tag/0.7.1",
            "body": "Corrections",
            "assets": [
                {"name": "Baskul-macOS.zip", "size": 1234, "browser_download_url": "https://x/mac.zip"},
                {"name": "Baskul-Windows.zip", "size": 999, "browser_download_url": "https://x/win.zip"},
                {"name": "SHA256SUMS", "size": 300, "browser_download_url": "https://x/sums"}
            ]
        }]"#;
        let parse_release = |json, current, asset| parse_releases(json, current, Channel::Stable, asset).map(newer);
        let r = parse_release(json, "0.7.0", "Baskul-Windows.zip").unwrap().unwrap();
        assert_eq!(r.version, "0.7.1");
        assert_eq!(r.notes, "Corrections");
        assert_eq!(r.asset.unwrap().browser_download_url, "https://x/win.zip");
        assert_eq!(r.sums.unwrap().name, "SHA256SUMS");
        // Déjà à jour.
        assert_eq!(parse_release(json, "0.7.1", "Baskul-Windows.zip").unwrap(), None);
        // Pas d'archive pour ce système.
        assert_eq!(parse_release(json, "0.7.0", "Baskul-Linux.tar.gz").unwrap().unwrap().asset, None);
        assert!(parse_release("<html>", "0.7.0", "x").is_err());
    }

    /// Dans l'ordre de GitHub : par date, pas par numéro.
    fn published(tags: &[(&str, bool)]) -> String {
        let releases: Vec<_> = tags
            .iter()
            .map(|(tag, prerelease)| serde_json::json!({ "tag_name": tag, "html_url": "", "prerelease": prerelease }))
            .collect();
        serde_json::json!(releases).to_string()
    }

    fn newer(found: Found) -> Option<Release> {
        match found {
            Found::Newer(release) => Some(release),
            _ => None,
        }
    }

    fn found(json: &str, current: &str, channel: Channel) -> Option<String> {
        newer(parse_releases(json, current, channel, "").unwrap()).map(|r| r.version)
    }

    fn go_back_version(json: &str, current: &str, channel: Channel) -> Option<String> {
        parse_releases(json, current, channel, "").unwrap().go_back().map(|r| r.version.clone())
    }

    #[test]
    fn a_calmer_channel_offers_to_go_back() {
        let json = published(&[("0.16.0-alpha.1", true), ("0.15.0-beta.2", true), ("0.14.0", false)]);
        assert_eq!(go_back_version(&json, "0.15.0-beta.2", Channel::Stable).as_deref(), Some("0.14.0"));
        assert_eq!(go_back_version(&json, "0.16.0-alpha.1", Channel::Beta).as_deref(), Some("0.15.0-beta.2"));
        assert_eq!(go_back_version(&json, "0.15.0-beta.2", Channel::Beta), None);
        // Stable retirée de GitHub : celle en place n'est pas à quitter.
        assert_eq!(go_back_version(&json, "0.14.1", Channel::Stable), None);
    }

    #[test]
    fn a_version_without_channels_is_not_offered() {
        let json = published(&[("0.13.0-beta.1", true), ("0.12.2", false)]);
        assert_eq!(go_back_version(&json, "0.13.0-beta.1", Channel::Stable), None);
    }

    #[test]
    fn nothing_to_go_back_to_before_a_check() {
        assert!(go_back().is_err());
        assert_eq!(state(), State::Idle);
    }

    #[test]
    fn each_channel_gets_its_newest_version() {
        let json = published(&[
            ("0.12.3", false),
            ("0.14.0-alpha.1", true),
            ("0.13.0-beta.10", true),
            ("0.13.0-beta.9", true),
            ("nightly", true),
            ("0.12.2", false),
        ]);
        assert_eq!(found(&json, "0.12.2", Channel::Stable).as_deref(), Some("0.12.3"));
        assert_eq!(found(&json, "0.13.0-beta.9", Channel::Beta).as_deref(), Some("0.13.0-beta.10"));
        assert_eq!(found(&json, "0.12.2", Channel::Alpha).as_deref(), Some("0.14.0-alpha.1"));
        assert_eq!(found(&json, "0.13.0-beta.10", Channel::Beta), None);
        // De retour sur le canal stable : la beta installée reste.
        assert_eq!(found(&json, "0.13.0-beta.10", Channel::Stable), None);
    }

    #[test]
    fn a_beta_moves_on_to_its_stable() {
        let json = published(&[("0.13.0", false), ("0.13.0-beta.3", true)]);
        for channel in [Channel::Stable, Channel::Beta, Channel::Alpha] {
            assert_eq!(found(&json, "0.13.0-beta.3", channel).as_deref(), Some("0.13.0"));
        }
    }

    #[test]
    fn a_stable_number_marked_as_a_pre_release_is_not_offered() {
        let json = published(&[("0.13.0", true), ("0.12.3", false)]);
        assert_eq!(found(&json, "0.12.2", Channel::Alpha).as_deref(), Some("0.12.3"));
        assert_eq!(parse_releases("[]", "0.12.2", Channel::Stable, ""), Err(NOT_PUBLISHED.into()));
    }

    #[test]
    fn a_requested_version_is_reached_from_a_calmer_channel() {
        assert_eq!(channel_reaching("0.13.0-beta.1", Channel::Stable), Channel::Beta);
        assert_eq!(channel_reaching("0.13.0", Channel::Beta), Channel::Beta);
        assert_eq!(channel_reaching("0.13.0", Channel::Stable), Channel::Stable);
    }

    #[test]
    fn the_channel_is_saved_with_the_other_settings() {
        let path = std::env::temp_dir().join(format!("baskul-channel-test-{}.toml", std::process::id()));
        let (before, _) = config::load_or_create(&path).unwrap();
        save_channel(&path, Channel::Beta).unwrap();
        let (after, _) = config::load_or_create(&path).unwrap();
        assert_eq!(after.updates.channel, Some(Channel::Beta));
        assert_eq!(after.network.secret, before.network.secret);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn checksums_are_found_by_file_name() {
        let a = "a".repeat(64);
        let b = "B".repeat(64);
        let sums = format!("{a}  Baskul-macOS.zip\n{b} *Baskul-Windows.zip\nnimportequoi\n");
        assert_eq!(checksum_for(&sums, "Baskul-macOS.zip"), Some(a));
        assert_eq!(checksum_for(&sums, "Baskul-Windows.zip"), Some("b".repeat(64)));
        assert_eq!(checksum_for(&sums, "Baskul-Linux.tar.gz"), None);
        assert_eq!(hex(&Sha256::digest(b"abc"))[..8], *"ba7816bf");
    }

    #[test]
    fn old_programs_keep_their_name() {
        assert_eq!(old_path(Path::new("/opt/baskul/baskul")), PathBuf::from("/opt/baskul/baskul.old"));
        assert_eq!(old_path(Path::new("C:/Baskul/baskul.exe")), PathBuf::from("C:/Baskul/baskul.exe.old"));
    }

    #[test]
    fn programs_are_replaced_with_a_way_back() {
        let dir = std::env::temp_dir().join(format!("baskul-update-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (new, app) = (dir.join("new"), dir.join("app"));
        std::fs::create_dir_all(&new).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        for name in ["baskul", "baskul-settings"] {
            std::fs::write(new.join(name), format!("{name} 2")).unwrap();
            std::fs::write(app.join(name), format!("{name} 1")).unwrap();
        }
        let pairs = |second: PathBuf| [(new.join("baskul"), app.join("baskul")), (new.join("baskul-settings"), second)];
        // Échec sur le second programme (dossier absent) : le premier revient.
        assert!(replace_programs(&pairs(dir.join("absent").join("baskul-settings"))).is_err());
        assert_eq!(read(&app.join("baskul")), "baskul 1");
        assert!(!old_path(&app.join("baskul")).exists());
        // Réussite : nouveaux programmes, anciens mis de côté.
        replace_programs(&pairs(app.join("baskul-settings"))).unwrap();
        assert_eq!(read(&app.join("baskul")), "baskul 2");
        assert_eq!(read(&app.join("baskul-settings")), "baskul-settings 2");
        assert_eq!(read(&old_path(&app.join("baskul"))), "baskul 1");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
