//! Mise à jour de toutes les machines, menée par la principale, en deux temps :
//! chaque machine télécharge et vérifie d'abord la nouvelle version, puis les
//! pilotées l'installent, et la principale en dernier.
//!
//! Rien n'est installé tant qu'une machine n'a pas fini de se préparer : deux
//! versions dont le protocole diffère ne se connectent plus, et une machine
//! laissée en arrière ne pourrait plus être mise à jour à distance.
//!
//! Une pilotée peut la lancer aussi : elle le demande à la principale, qui lui
//! envoie en retour où en est chaque machine.

use crate::i18n;
use crate::net::{LinkHandle, PeerId};
use crate::protocol::{
    InstalledVersion, MachineUpdate as Machine, Message, Role, UpdateMessage, UpdateOverview, UpdatePhase as Phase,
    UpdateProgress, UpdateReport, UpdateRun, UpdateStep as Step,
};
use crate::services;
use crate::update;
use crate::version::is_newer;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(500);
const REPORT_EVERY: Duration = Duration::from_secs(1);
/// Une pilotée connectée depuis plus longtemps sans `Report` ne connaît pas
/// ce message.
const REPORT_GRACE: Duration = Duration::from_secs(5);
/// Coupure tolérée pendant la préparation.
const LOST_GRACE: Duration = Duration::from_secs(15);
/// Plus long que le téléchargement le plus long (voir `update::download`).
const PREPARE_TIMEOUT: Duration = Duration::from_secs(35 * 60);
const INSTALL_TIMEOUT: Duration = Duration::from_secs(2 * 60);
/// Attente de la réponse de la principale à un lancement demandé d'ici.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(3);

static RUN: Mutex<UpdateRun> = Mutex::new(UpdateRun::IDLE);

/// Principale : dernier `Report` de chaque pilotée.
static REPORTS: Mutex<Option<HashMap<PeerId, UpdateReport>>> = Mutex::new(None);

/// Principale : pilotées qui ont demandé les `Overview`.
static FOLLOWERS: Mutex<Vec<PeerId>> = Mutex::new(Vec::new());

/// Pilotée : dernier `Prepare` terminé.
static ANSWERED: AtomicU64 = AtomicU64::new(0);

/// Pilotée : dernier `Overview`, avec la connexion d'où il vient.
static RECEIVED: Mutex<Option<(PeerId, UpdateOverview)>> = Mutex::new(None);

fn run_state() -> std::sync::MutexGuard<'static, UpdateRun> {
    RUN.lock().unwrap_or_else(|e| e.into_inner())
}

fn report_of(peer: PeerId) -> Option<UpdateReport> {
    REPORTS.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(&peer).cloned()
}

fn store_report(peer: PeerId, report: UpdateReport) {
    let connected: Vec<PeerId> = services::link().map_or(Vec::new(), |l| l.peers().iter().map(|p| p.id).collect());
    let mut reports = REPORTS.lock().unwrap_or_else(|e| e.into_inner());
    let reports = reports.get_or_insert_default();
    reports.retain(|id, _| connected.contains(id));
    reports.insert(peer, report);
}

/// Avant le démarrage du réseau.
pub fn start(role: Role) {
    services::set_update_handler(move |peer, msg| match (role, msg) {
        (Role::Primary, UpdateMessage::Report(report)) => store_report(peer, report),
        (Role::Primary, UpdateMessage::Follow) => FOLLOWERS.lock().unwrap_or_else(|e| e.into_inner()).push(peer),
        (Role::Primary, UpdateMessage::Launch { version }) => {
            log::info!("une pilotée demande la mise à jour de toutes les machines (version {version})");
            if let Err(e) = launch_here(Some(version)) {
                log::warn!("{e}");
            }
        }
        (Role::Secondary, UpdateMessage::Overview(overview)) => {
            *RECEIVED.lock().unwrap_or_else(|e| e.into_inner()) = Some((peer, *overview));
        }
        (Role::Secondary, UpdateMessage::Prepare { order, version }) => prepare_here(order, version),
        (Role::Secondary, UpdateMessage::Install) => {
            log::info!("mise à jour lancée depuis la machine principale");
            if let Err(e) = update::install(None) {
                log::warn!("{e}");
            }
        }
        (_, msg) => log::debug!("message de mise à jour ignoré : {msg:?}"),
    });
    let send_changes = match role {
        Role::Primary => share_overview,
        Role::Secondary => report_changes,
    };
    let _ = std::thread::Builder::new().name("baskul-update-report".into()).spawn(send_changes);
}

// ---------------------------------------------------------------------------
// Pilotée
// ---------------------------------------------------------------------------

fn prepare_here(order: u64, version: String) {
    let _ = std::thread::Builder::new().name("baskul-update-prepare".into()).spawn(move || {
        let is_ready = update::ready_version().is_some_and(|ready| !is_newer(&version, &ready));
        if is_newer(&version, crate::VERSION) && !is_ready {
            log::info!("la machine principale demande la version {version}");
            update::prepare_requested(&version);
        }
        ANSWERED.store(order, Ordering::Release);
    });
}

fn report_changes() {
    let mut sent: Option<(PeerId, UpdateReport)> = None;
    loop {
        std::thread::sleep(REPORT_EVERY);
        let Some(link) = services::link() else { continue };
        let Some(primary) = link.primary() else { continue };
        // `answered` d'abord : l'état lu ensuite est celui d'après la préparation.
        let answered = ANSWERED.load(Ordering::Acquire);
        let report = UpdateReport { version: crate::VERSION.into(), answered, state: update::progress() };
        if sent.as_ref().is_none_or(|(id, _)| *id != primary) {
            link.send_input(primary, Message::Update(UpdateMessage::Follow));
        }
        let current = Some((primary, report.clone()));
        if sent != current {
            link.send_input(primary, Message::Update(UpdateMessage::Report(report)));
            sent = current;
        }
    }
}

/// Demande à la principale de tout mettre à jour, et attend qu'elle commence.
fn ask_primary() -> Result<(), String> {
    let unreachable = || i18n::t("update.primaryUnreachable");
    let before = overview().ok_or_else(unreachable)?.run;
    if before.is_running() {
        return Err(i18n::t("update.alreadyRunning"));
    }
    let link = services::link().ok_or_else(unreachable)?;
    let primary = link.primary().ok_or_else(unreachable)?;
    let version = update::ready_version().unwrap_or_else(|| crate::VERSION.into());
    link.send_input(primary, Message::Update(UpdateMessage::Launch { version }));
    let asked = Instant::now();
    while asked.elapsed() < LAUNCH_TIMEOUT {
        std::thread::sleep(Duration::from_millis(100));
        if overview().is_some_and(|o| o.run.launches != before.launches) {
            return Ok(());
        }
    }
    Err(unreachable())
}

// ---------------------------------------------------------------------------
// Les deux
// ---------------------------------------------------------------------------

/// `None` sur une pilotée déconnectée, ou dont la principale ne connaît pas ce
/// message.
fn overview() -> Option<UpdateOverview> {
    let switcher = services::switcher()?;
    let link = services::link()?;
    match switcher.role {
        Role::Primary => Some(overview_here(&link, switcher.name)),
        Role::Secondary => {
            let received = RECEIVED.lock().unwrap_or_else(|e| e.into_inner()).clone();
            received.filter(|(id, _)| link.primary() == Some(*id)).map(|(_, overview)| overview)
        }
    }
}

/// Machines plus anciennes que la principale, ou que celle-ci (en version
/// `here`) si elle est plus récente.
fn outdated(overview: &UpdateOverview, here: &str) -> Vec<String> {
    let primary = &overview.primary;
    let newest = if is_newer(here, &primary.version) { here } else { &primary.version };
    std::iter::once(primary)
        .chain(&overview.secondaries)
        .filter(|m| is_newer(newest, &m.version))
        .map(|m| m.name.clone())
        .collect()
}

/// Une mise à jour de toutes les machines aurait un effet.
pub fn is_available() -> bool {
    let has_peers = services::link().is_some_and(|l| !l.peers().is_empty());
    has_peers && overview().is_some_and(|o| has_effect(&o, update::ready_version().is_some(), crate::VERSION))
}

fn has_effect(overview: &UpdateOverview, is_ready_here: bool, here: &str) -> bool {
    !overview.run.is_running() && (is_ready_here || overview.is_ready || !outdated(overview, here).is_empty())
}

pub fn is_running() -> bool {
    overview().is_some_and(|o| o.run.is_running())
}

/// État pour la fenêtre de réglages.
pub fn info() -> Value {
    let overview = overview();
    let outdated = overview.as_ref().map_or(Vec::new(), |o| outdated(o, crate::VERSION));
    let run = overview.map_or(UpdateRun::IDLE, |o| o.run);
    json!({
        "available": is_available(),
        "outdated": outdated,
        "phase": run.phase,
        "version": run.version,
        "error": run.error,
        "machines": run.machines.iter().map(machine_info).collect::<Vec<_>>(),
    })
}

fn machine_info(machine: &Machine) -> Value {
    let name = &machine.name;
    match &machine.step {
        Step::Preparing { done, total } => json!({ "name": name, "step": "preparing", "done": done, "total": total }),
        Step::Ready => json!({ "name": name, "step": "ready" }),
        Step::Installing => json!({ "name": name, "step": "installing" }),
        Step::Updated => json!({ "name": name, "step": "updated" }),
        Step::Manual => json!({ "name": name, "step": "manual" }),
        Step::Failed { message } => json!({ "name": name, "step": "failed", "message": message }),
    }
}

/// Lance la mise à jour de toutes les machines connectées, celle-ci comprise.
/// Attend la réponse de la principale sur une pilotée : ne pas appeler depuis
/// le thread de l'interface.
pub fn launch() -> Result<(), String> {
    match services::switcher().map(|s| s.role) {
        Some(Role::Primary) => launch_here(None),
        _ => ask_primary(),
    }
}

/// Cette machine seulement.
pub fn go_back() -> Result<(), String> {
    if is_running() {
        return Err(i18n::t("update.alreadyRunning"));
    }
    update::go_back()
}

// ---------------------------------------------------------------------------
// Principale
// ---------------------------------------------------------------------------

fn overview_here(link: &LinkHandle, name: String) -> UpdateOverview {
    let secondaries = link
        .peers()
        .into_iter()
        .filter_map(|p| report_of(p.id).map(|r| InstalledVersion { name: p.name, version: r.version }))
        .collect();
    let mut run = run_state().clone();
    if run.phase == Phase::Finished && update::progress() == UpdateProgress::Installing {
        run.phase = Phase::Installing;
    }
    UpdateOverview {
        primary: InstalledVersion { name, version: crate::VERSION.into() },
        secondaries,
        is_ready: update::ready_version().is_some(),
        run,
    }
}

/// Envoie aux pilotées qui l'ont demandé chaque changement de l'`Overview`.
fn share_overview() {
    let mut sent: HashMap<PeerId, UpdateOverview> = HashMap::new();
    loop {
        std::thread::sleep(TICK);
        let (Some(link), Some(overview)) = (services::link(), overview()) else { continue };
        let followers = {
            let mut followers = FOLLOWERS.lock().unwrap_or_else(|e| e.into_inner());
            followers.retain(|id| link.is_connected(*id));
            followers.clone()
        };
        sent.retain(|id, _| followers.contains(id));
        for id in followers {
            if sent.get(&id) != Some(&overview) {
                link.send_input(id, Message::Update(UpdateMessage::Overview(Box::new(overview.clone()))));
                sent.insert(id, overview.clone());
            }
        }
    }
}

/// `requested` : version demandée par la pilotée qui lance la mise à jour.
fn launch_here(requested: Option<String>) -> Result<(), String> {
    let link = services::link().ok_or_else(|| i18n::t("update.primaryUnreachable"))?;
    {
        let mut run = run_state();
        if run.is_running() {
            return Err(i18n::t("update.alreadyRunning"));
        }
        let waiting = Step::Preparing { done: 0, total: 0 };
        let machines = link.peers().into_iter().map(|p| Machine { name: p.name, step: waiting.clone() }).collect();
        *run = UpdateRun { launches: run.launches + 1, phase: Phase::Preparing, machines, ..UpdateRun::IDLE };
    }
    std::thread::Builder::new()
        .name("baskul-update-all".into())
        .spawn(move || {
            log::info!("mise à jour de toutes les machines");
            if let Err(e) = update_all(&link, requested.as_deref()) {
                log::warn!("mise à jour de toutes les machines arrêtée : {e}");
                let mut run = run_state();
                run.phase = Phase::Failed;
                run.error = Some(e);
            }
        })
        .map(drop)
        .map_err(|e| {
            run_state().phase = Phase::Idle;
            e.to_string()
        })
}

fn update_all(link: &LinkHandle, requested: Option<&str>) -> Result<(), String> {
    match requested {
        Some(version) if is_newer(version, crate::VERSION) => update::prepare_requested(version),
        _ => update::prepare_latest(),
    }
    let version = target_version(update::progress(), requested)?;
    run_state().version = Some(version.clone());
    prepare_peers(link, &version)?;
    run_state().phase = Phase::Installing;
    install_peers(link, &version)?;
    if update::ready_version().is_some() {
        // La fenêtre ouverte se rouvre après le redémarrage (voir `platform::relaunch`).
        update::install(None)?;
    }
    run_state().phase = Phase::Finished;
    Ok(())
}

/// Version à installer partout, une fois cette machine préparée. Jamais plus
/// ancienne que `requested` : la pilotée qui la demande l'installerait quand
/// même, et ne pourrait peut-être plus se connecter.
fn target_version(here: UpdateProgress, requested: Option<&str>) -> Result<String, String> {
    let version = match here {
        UpdateProgress::Ready { version } => version,
        UpdateProgress::Idle => crate::VERSION.into(),
        UpdateProgress::Failed { reason } => return Err(reason),
        UpdateProgress::Manual => return Err(i18n::t("update.manualPrimary")),
        UpdateProgress::Downloading { .. } | UpdateProgress::Installing => {
            return Err(i18n::t("update.alreadyRunning"));
        }
    };
    if requested.is_some_and(|r| is_newer(r, &version)) {
        return Err(i18n::t("update.versionNotFound"));
    }
    Ok(version)
}

/// Connexion d'une pilotée pendant la préparation.
struct Contact {
    peer: Option<PeerId>,
    since: Instant,
}

/// Attend que toutes les pilotées soient prêtes, sans rien installer.
fn prepare_peers(link: &LinkHandle, version: &str) -> Result<(), String> {
    let order = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64);
    let started = Instant::now();
    let mut contacts: HashMap<String, Contact> = HashMap::new();
    loop {
        let peers: HashMap<String, PeerId> = link.peers().into_iter().map(|p| (p.name, p.id)).collect();
        let mut machines = run_state().machines.clone();
        add_newcomers(&mut machines, peers.keys());
        for m in &mut machines {
            let peer = peers.get(&m.name).copied();
            if contacts.get(&m.name).is_none_or(|c| c.peer != peer) {
                contacts.insert(m.name.clone(), Contact { peer, since: Instant::now() });
                // Une pilotée revenue après une coupure a pu redémarrer : l'ordre est à refaire.
                if let Some(id) = peer {
                    let prepare = UpdateMessage::Prepare { order, version: version.into() };
                    link.send_input(id, Message::Update(prepare));
                }
            }
            let elapsed = contacts[&m.name].since.elapsed();
            m.step = preparation(peer.map(report_of), elapsed, order, version);
        }
        let is_waiting = machines.iter().any(|m| matches!(m.step, Step::Preparing { .. }));
        let failed = failures(&machines);
        run_state().machines = machines;
        if !failed.is_empty() {
            return Err(i18n::tf("update.stopped", &[("names", &failed)]));
        }
        if !is_waiting {
            return Ok(());
        }
        if started.elapsed() > PREPARE_TIMEOUT {
            return Err(i18n::t("update.timeout"));
        }
        std::thread::sleep(TICK);
    }
}

/// Une pilotée qui se connecte pendant la préparation y participe aussi.
fn add_newcomers<'a>(machines: &mut Vec<Machine>, connected: impl Iterator<Item = &'a String>) {
    for name in connected {
        if !machines.iter().any(|m| &m.name == name) {
            machines.push(Machine { name: name.clone(), step: Step::Preparing { done: 0, total: 0 } });
        }
    }
}

/// Où en est une pilotée. `report` : `None` si elle n'est pas connectée,
/// `Some(None)` si elle n'a encore rien dit. `elapsed` : depuis sa dernière
/// connexion ou déconnexion.
fn preparation(report: Option<Option<UpdateReport>>, elapsed: Duration, order: u64, version: &str) -> Step {
    let waiting = Step::Preparing { done: 0, total: 0 };
    let report = match report {
        None if elapsed > LOST_GRACE => return Step::Failed { message: i18n::t("update.disconnected") },
        Some(None) if elapsed > REPORT_GRACE => return Step::Manual,
        None | Some(None) => return waiting,
        Some(Some(report)) => report,
    };
    if !is_newer(version, &report.version) {
        return Step::Updated;
    }
    match report.state {
        UpdateProgress::Downloading { done, total } => Step::Preparing { done, total },
        // État d'avant l'ordre : une ancienne erreur ne compte pas.
        _ if report.answered != order => waiting,
        UpdateProgress::Ready { version: ready } if !is_newer(version, &ready) => Step::Ready,
        UpdateProgress::Manual => Step::Manual,
        UpdateProgress::Failed { reason } => Step::Failed { message: reason },
        UpdateProgress::Installing => waiting,
        UpdateProgress::Ready { .. } | UpdateProgress::Idle => {
            Step::Failed { message: i18n::t("update.versionNotFound") }
        }
    }
}

/// Fait installer la version aux pilotées prêtes, et attend qu'elles redémarrent.
fn install_peers(link: &LinkHandle, version: &str) -> Result<(), String> {
    let ready: Vec<String> =
        run_state().machines.iter().filter(|m| m.step == Step::Ready).map(|m| m.name.clone()).collect();
    for p in link.peers().iter().filter(|p| ready.contains(&p.name)) {
        link.send_input(p.id, Message::Update(UpdateMessage::Install));
    }
    let started = Instant::now();
    loop {
        let peers: HashMap<String, PeerId> = link.peers().into_iter().map(|p| (p.name, p.id)).collect();
        let mut machines = run_state().machines.clone();
        for m in machines.iter_mut().filter(|m| ready.contains(&m.name)) {
            let report = peers.get(&m.name).map(|id| report_of(*id));
            m.step = installation(report, started.elapsed(), version);
        }
        let is_waiting = machines.iter().any(|m| m.step == Step::Installing);
        run_state().machines = machines.clone();
        if !is_waiting {
            return installed(&machines, &ready);
        }
        std::thread::sleep(TICK);
    }
}

fn installation(report: Option<Option<UpdateReport>>, elapsed: Duration, version: &str) -> Step {
    match report {
        // Coupée : elle redémarre dans la nouvelle version.
        None => Step::Updated,
        Some(Some(r)) if !is_newer(version, &r.version) => Step::Updated,
        Some(Some(UpdateReport { state: UpdateProgress::Failed { reason }, .. })) => Step::Failed { message: reason },
        _ if elapsed > INSTALL_TIMEOUT => Step::Failed { message: i18n::t("update.timeout") },
        _ => Step::Installing,
    }
}

/// La principale s'installe à son tour, sauf si aucune pilotée n'y est
/// arrivée : toutes les machines gardent alors la même version. Si une seule a
/// réussi, il faut continuer, sinon elle ne pourrait plus se connecter.
fn installed(machines: &[Machine], ready: &[String]) -> Result<(), String> {
    let has_updated = machines.iter().any(|m| ready.contains(&m.name) && m.step == Step::Updated);
    let failed = failures(machines);
    if failed.is_empty() || has_updated {
        if !failed.is_empty() {
            log::warn!("mise à jour impossible sur {failed}");
        }
        return Ok(());
    }
    Err(i18n::tf("update.stopped", &[("names", &failed)]))
}

/// Noms des machines en échec.
fn failures(machines: &[Machine]) -> String {
    let names: Vec<&str> =
        machines.iter().filter(|m| matches!(m.step, Step::Failed { .. })).map(|m| m.name.as_str()).collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDER: u64 = 42;
    const TARGET: &str = "0.10.0";
    const NOW: Duration = Duration::ZERO;

    fn report(version: &str, answered: u64, state: UpdateProgress) -> Option<Option<UpdateReport>> {
        Some(Some(UpdateReport { version: version.into(), answered, state }))
    }

    fn ready(version: &str) -> UpdateProgress {
        UpdateProgress::Ready { version: version.into() }
    }

    fn failed(reason: &str) -> UpdateProgress {
        UpdateProgress::Failed { reason: reason.into() }
    }

    fn prepared(report: Option<Option<UpdateReport>>, elapsed: Duration) -> Step {
        preparation(report, elapsed, ORDER, TARGET)
    }

    fn machine(name: &str, step: Step) -> Machine {
        Machine { name: name.into(), step }
    }

    #[test]
    fn preparation_waits_for_the_answer_to_this_order() {
        let waiting = Step::Preparing { done: 0, total: 0 };
        // Erreur ou version prête d'avant l'ordre : la pilotée cherche encore.
        assert_eq!(prepared(report("0.9.2", 0, failed("ancienne")), NOW), waiting);
        assert_eq!(prepared(report("0.9.2", 0, ready("0.9.3")), NOW), waiting);
        assert_eq!(
            prepared(report("0.9.2", 0, UpdateProgress::Downloading { done: 1, total: 4 }), NOW),
            Step::Preparing { done: 1, total: 4 }
        );
        assert_eq!(prepared(report("0.9.2", ORDER, ready(TARGET)), NOW), Step::Ready);
        assert_eq!(prepared(report("0.9.2", ORDER, ready("0.10.1")), NOW), Step::Ready);
        assert_eq!(prepared(report("0.9.2", ORDER, failed("réseau")), NOW), Step::Failed { message: "réseau".into() });
        assert!(matches!(prepared(report("0.9.2", ORDER, ready("0.9.3")), NOW), Step::Failed { .. }));
        assert!(matches!(prepared(report("0.9.2", ORDER, UpdateProgress::Idle), NOW), Step::Failed { .. }));
    }

    #[test]
    fn machines_that_cannot_be_updated_from_here_do_not_block() {
        assert_eq!(prepared(report(TARGET, 0, UpdateProgress::Idle), NOW), Step::Updated);
        assert_eq!(prepared(report("0.9.2", ORDER, UpdateProgress::Manual), NOW), Step::Manual);
        // Version trop ancienne pour répondre.
        assert!(matches!(prepared(Some(None), NOW), Step::Preparing { .. }));
        assert_eq!(prepared(Some(None), REPORT_GRACE * 2), Step::Manual);
    }

    #[test]
    fn short_disconnection_is_tolerated_while_preparing() {
        assert!(matches!(prepared(None, NOW), Step::Preparing { .. }));
        assert!(matches!(prepared(None, LOST_GRACE * 2), Step::Failed { .. }));
    }

    #[test]
    fn installation_ends_when_the_machine_restarts() {
        let step = |r, elapsed| installation(r, elapsed, TARGET);
        assert_eq!(step(report("0.9.2", ORDER, ready(TARGET)), NOW), Step::Installing);
        assert_eq!(step(report("0.9.2", ORDER, UpdateProgress::Installing), NOW), Step::Installing);
        assert_eq!(step(None, NOW), Step::Updated);
        assert_eq!(step(report(TARGET, 0, UpdateProgress::Idle), NOW), Step::Updated);
        assert_eq!(step(report("0.9.2", ORDER, failed("droits")), NOW), Step::Failed { message: "droits".into() });
        assert!(matches!(step(report("0.9.2", ORDER, ready(TARGET)), INSTALL_TIMEOUT * 2), Step::Failed { .. }));
    }

    #[test]
    fn primary_follows_as_soon_as_one_machine_succeeded() {
        let failure = Step::Failed { message: "droits".into() };
        let all = ["Atelier".to_string(), "Salon".to_string()];
        assert!(installed(&[], &[]).is_ok());
        assert!(installed(&[machine("Atelier", Step::Updated), machine("Salon", failure.clone())], &all).is_ok());
        let error = installed(&[machine("Atelier", failure.clone())], &all[..1]).unwrap_err();
        assert!(error.contains("Atelier"), "{error}");
        // Salon était déjà à jour : elle ne compte pas comme une réussite.
        let machines = [machine("Atelier", failure), machine("Salon", Step::Updated)];
        assert!(installed(&machines, &all[..1]).is_err());
    }

    #[test]
    fn target_is_the_ready_version_or_the_current_one() {
        let target = |here| target_version(here, None);
        assert_eq!(target(ready(TARGET)).as_deref(), Ok(TARGET));
        assert_eq!(target(UpdateProgress::Idle).as_deref(), Ok(crate::VERSION));
        assert_eq!(target(failed("réseau")), Err("réseau".into()));
        assert!(target(UpdateProgress::Manual).is_err());
    }

    #[test]
    fn target_reaches_the_version_a_secondary_asks_for() {
        let target = |requested| target_version(ready("0.14.0-beta.1"), Some(requested));
        assert_eq!(target("0.14.0-beta.1").as_deref(), Ok("0.14.0-beta.1"));
        assert_eq!(target("0.13.1").as_deref(), Ok("0.14.0-beta.1"));
        assert!(target("0.14.0").is_err());
        assert!(target_version(UpdateProgress::Idle, Some("999.0.0")).is_err());
    }

    fn installed_version(name: &str, version: &str) -> InstalledVersion {
        InstalledVersion { name: name.into(), version: version.into() }
    }

    fn seen(primary: &str, atelier: &str, salon: &str) -> UpdateOverview {
        UpdateOverview {
            primary: installed_version("Bureau", primary),
            secondaries: vec![installed_version("Atelier", atelier), installed_version("Salon", salon)],
            is_ready: false,
            run: UpdateRun::IDLE,
        }
    }

    #[test]
    fn outdated_machines_are_older_than_the_primary_or_this_one() {
        assert!(outdated(&seen("0.14.0", "0.14.0", "0.14.0"), "0.14.0").is_empty());
        assert_eq!(outdated(&seen("0.14.0", "0.13.1", "0.14.0"), "0.14.0"), ["Atelier"]);
        // Vu d'Atelier, elle-même en retard.
        assert_eq!(outdated(&seen("0.14.0", "0.13.1", "0.14.0"), "0.13.1"), ["Atelier"]);
        // Vu d'Atelier, en avance sur les autres.
        assert_eq!(outdated(&seen("0.13.1", "0.14.0", "0.13.1"), "0.14.0"), ["Bureau", "Salon"]);
    }

    #[test]
    fn a_secondary_offers_the_update_until_it_is_running() {
        let mut overview = seen("0.13.1", "0.13.1", "0.13.1");
        assert!(!has_effect(&overview, false, "0.13.1"));
        assert!(has_effect(&overview, true, "0.13.1"));
        overview.is_ready = true;
        assert!(has_effect(&overview, false, "0.13.1"));
        overview.run.phase = Phase::Preparing;
        assert!(!has_effect(&overview, true, "0.13.1"));
    }

    #[test]
    fn machines_are_flat_in_json() {
        let m = machine("Atelier", Step::Preparing { done: 1, total: 4 });
        assert_eq!(machine_info(&m), json!({ "name": "Atelier", "step": "preparing", "done": 1, "total": 4 }));
        assert_eq!(json!(Phase::Preparing), json!("preparing"));
    }
}
