//! Mise à jour de toutes les machines depuis la principale, en deux temps :
//! chaque machine télécharge et vérifie d'abord la nouvelle version, puis les
//! pilotées l'installent, et la principale en dernier.
//!
//! Rien n'est installé tant qu'une machine n'a pas fini de se préparer : deux
//! versions dont le protocole diffère ne se connectent plus, et une machine
//! laissée en arrière ne pourrait plus être mise à jour à distance.

use crate::i18n;
use crate::net::{LinkHandle, PeerId};
use crate::protocol::{Message, Role, UpdateMessage, UpdateProgress, UpdateReport};
use crate::services;
use crate::update::{self, is_newer};
use serde::Serialize;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Idle,
    Preparing,
    Installing,
    Finished,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "step", rename_all = "camelCase")]
enum Step {
    Preparing {
        done: u64,
        total: u64,
    },
    Ready,
    Installing,
    Updated,
    /// À mettre à jour sur place (Linux, ou version trop ancienne).
    Manual,
    Failed {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Machine {
    name: String,
    #[serde(flatten)]
    step: Step,
}

struct Run {
    phase: Phase,
    version: Option<String>,
    error: Option<String>,
    machines: Vec<Machine>,
}

static RUN: Mutex<Run> = Mutex::new(Run { phase: Phase::Idle, version: None, error: None, machines: Vec::new() });

/// Principale : dernier `Report` de chaque pilotée.
static REPORTS: Mutex<Option<HashMap<PeerId, UpdateReport>>> = Mutex::new(None);

/// Pilotée : dernier `Prepare` terminé.
static ANSWERED: AtomicU64 = AtomicU64::new(0);

fn run_state() -> std::sync::MutexGuard<'static, Run> {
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
        (Role::Secondary, UpdateMessage::Prepare { order, version }) => prepare_here(order, version),
        (Role::Secondary, UpdateMessage::Install) => {
            log::info!("mise à jour lancée depuis la machine principale");
            if let Err(e) = update::install(None) {
                log::warn!("{e}");
            }
        }
        (_, msg) => log::debug!("message de mise à jour ignoré : {msg:?}"),
    });
    if role == Role::Secondary {
        let _ = std::thread::Builder::new().name("baskul-update-report".into()).spawn(report_changes);
    }
}

// ---------------------------------------------------------------------------
// Pilotée
// ---------------------------------------------------------------------------

fn prepare_here(order: u64, version: String) {
    let _ = std::thread::Builder::new().name("baskul-update-prepare".into()).spawn(move || {
        let is_ready = update::ready_version().is_some_and(|ready| !is_newer(&version, &ready));
        if is_newer(&version, crate::VERSION) && !is_ready {
            log::info!("la machine principale demande la version {version}");
            update::prepare_latest();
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
        let current = Some((primary, report.clone()));
        if sent != current {
            link.send_input(primary, Message::Update(UpdateMessage::Report(report)));
            sent = current;
        }
    }
}

// ---------------------------------------------------------------------------
// Principale
// ---------------------------------------------------------------------------

/// Pilotées connectées dont la version est plus ancienne que celle-ci.
fn outdated() -> Vec<String> {
    let peers = services::link().map(|l| l.peers()).unwrap_or_default();
    peers
        .into_iter()
        .filter(|p| report_of(p.id).is_some_and(|r| is_newer(crate::VERSION, &r.version)))
        .map(|p| p.name)
        .collect()
}

/// Une mise à jour de toutes les machines aurait un effet.
pub fn is_available() -> bool {
    let is_primary = services::switch_handler().as_ref().is_some_and(|(role, _)| *role == Role::Primary);
    let has_peers = services::link().is_some_and(|l| !l.peers().is_empty());
    is_primary && has_peers && !is_running() && (update::ready_version().is_some() || !outdated().is_empty())
}

pub fn is_running() -> bool {
    matches!(run_state().phase, Phase::Preparing | Phase::Installing)
}

/// État pour la fenêtre de réglages.
pub fn info() -> Value {
    let (available, outdated) = (is_available(), outdated());
    let run = run_state();
    json!({
        "available": available,
        "outdated": outdated,
        "phase": run.phase,
        "version": run.version,
        "error": run.error,
        "machines": run.machines,
    })
}

/// Lance la mise à jour de toutes les machines connectées, celle-ci comprise.
pub fn launch() -> Result<(), String> {
    let link = services::link().ok_or_else(|| i18n::t("update.primaryOnly"))?;
    if !services::switch_handler().as_ref().is_some_and(|(role, _)| *role == Role::Primary) {
        return Err(i18n::t("update.primaryOnly"));
    }
    {
        let mut run = run_state();
        if matches!(run.phase, Phase::Preparing | Phase::Installing) {
            return Err(i18n::t("update.alreadyRunning"));
        }
        let waiting = Step::Preparing { done: 0, total: 0 };
        let machines = link.peers().into_iter().map(|p| Machine { name: p.name, step: waiting.clone() }).collect();
        *run = Run { phase: Phase::Preparing, version: None, error: None, machines };
    }
    std::thread::Builder::new()
        .name("baskul-update-all".into())
        .spawn(move || {
            log::info!("mise à jour de toutes les machines");
            if let Err(e) = update_all(&link) {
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

fn update_all(link: &LinkHandle) -> Result<(), String> {
    update::prepare_latest();
    let version = target_version(update::progress())?;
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

/// Version à installer partout, une fois cette machine préparée.
fn target_version(here: UpdateProgress) -> Result<String, String> {
    match here {
        UpdateProgress::Ready { version } => Ok(version),
        UpdateProgress::Idle => Ok(crate::VERSION.into()),
        UpdateProgress::Failed { reason } => Err(reason),
        UpdateProgress::Manual => Err(i18n::t("update.manualHere")),
        UpdateProgress::Downloading { .. } | UpdateProgress::Installing => Err(i18n::t("update.alreadyRunning")),
    }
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
        assert_eq!(target_version(ready(TARGET)).as_deref(), Ok(TARGET));
        assert_eq!(target_version(UpdateProgress::Idle).as_deref(), Ok(crate::VERSION));
        assert_eq!(target_version(failed("réseau")), Err("réseau".into()));
        assert!(target_version(UpdateProgress::Manual).is_err());
    }

    #[test]
    fn machines_are_flat_in_json() {
        let m = machine("Atelier", Step::Preparing { done: 1, total: 4 });
        assert_eq!(json!(m), json!({ "name": "Atelier", "step": "preparing", "done": 1, "total": 4 }));
    }
}
