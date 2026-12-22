//! Commande facultative lancée quand le clavier et la souris arrivent sur
//! cette machine : elle reçoit la position que le curseur vient de quitter et
//! répond où le poser. La couche système la lance (`Locate`) ; ici, l'attente
//! de sa réponse, hors des threads qui traitent le clavier et la souris.

use crate::protocol::Spot;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, TryRecvError, bounded};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Attente totale, de la bascule à la réponse.
pub const TIMEOUT: Duration = Duration::from_millis(300);

/// Attente de la position d'une pilotée quittée, comprise dans `TIMEOUT` :
/// au-delà, la commande est lancée sans elle.
const POSITION_TIMEOUT: Duration = Duration::from_millis(100);

/// Machine que le curseur vient de quitter.
#[derive(Debug, Clone, PartialEq)]
pub struct Departure {
    pub machine: String,
    /// `None` : inconnue.
    pub at: Option<Spot>,
}

/// Lance la commande et renvoie sa réponse, ou `None`. La fonction reçue dit
/// s'il faut encore l'attendre ; sinon, la commande est arrêtée.
pub type Locate = dyn Fn(&Departure, &dyn Fn() -> bool) -> Option<Spot> + Send + Sync;

/// Arrivée en attente d'une réponse. L'abandonner (`drop`) arrête la commande.
#[derive(Debug)]
pub struct Pending {
    ticket: u64,
    position: Sender<Option<Spot>>,
    /// Déplacements reçus depuis l'arrivée, à ajouter au point répondu.
    pub moved: (f64, f64),
    pub bubble: bool,
}

/// Question à poser à la commande, pour le `Pending` créé avec elle.
#[derive(Debug)]
pub struct Lookup {
    pub ticket: u64,
    machine: String,
    position: Receiver<Option<Spot>>,
}

impl Pending {
    pub fn new(ticket: u64, machine: String, bubble: bool) -> (Pending, Lookup) {
        let (tx, rx) = bounded(1);
        (Pending { ticket, position: tx, moved: (0.0, 0.0), bubble }, Lookup { ticket, machine, position: rx })
    }

    pub fn is_for(&self, ticket: u64) -> bool {
        self.ticket == ticket
    }

    /// Position quittée, attendue par la commande.
    pub fn set_position(&self, at: Option<Spot>) {
        let _ = self.position.try_send(at);
    }

    pub fn add_motion(&mut self, dx: f64, dy: f64) {
        self.moved.0 += dx;
        self.moved.1 += dy;
    }
}

impl Lookup {
    /// `None` : arrivée abandonnée.
    fn departure(&self) -> Option<Departure> {
        let at = match self.position.recv_timeout(POSITION_TIMEOUT) {
            Ok(at) => at,
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return None,
        };
        Some(Departure { machine: self.machine.clone(), at })
    }

    fn is_abandoned(&self) -> bool {
        matches!(self.position.try_recv(), Err(TryRecvError::Disconnected))
    }
}

type Done = dyn Fn(u64, Option<Spot>) + Send + Sync;

/// Pose les questions à la commande, chacune dans ses propres threads.
#[derive(Clone)]
pub struct Runner {
    locate: Arc<Locate>,
    done: Arc<Done>,
}

impl Runner {
    /// `done` reçoit le numéro de la question et la réponse, `TIMEOUT` au plus
    /// après `start`.
    pub fn new(locate: Arc<Locate>, done: impl Fn(u64, Option<Spot>) + Send + Sync + 'static) -> Runner {
        Runner { locate, done: Arc::new(done) }
    }

    /// Peut appeler `done` aussitôt : sans verrou dont `done` a besoin.
    pub fn start(&self, lookup: Lookup) {
        let deadline = Instant::now() + TIMEOUT;
        let ticket = lookup.ticket;
        let (tx, rx) = bounded(1);
        let locate = self.locate.clone();
        // Dans un thread à part : le lancement lui-même peut durer (antivirus…).
        let _ = std::thread::Builder::new().name("baskul-arrival-cmd".into()).spawn(move || {
            let _ = tx.send(ask(&*locate, &lookup, deadline));
        });
        let done = self.done.clone();
        let waiting = std::thread::Builder::new()
            .name("baskul-arrival".into())
            .spawn(move || done(ticket, rx.recv_deadline(deadline).ok().flatten()));
        if waiting.is_err() {
            (self.done)(ticket, None);
        }
    }
}

fn ask(locate: &Locate, lookup: &Lookup, deadline: Instant) -> Option<Spot> {
    let departure = lookup.departure()?;
    locate(&departure, &|| Instant::now() < deadline && !lookup.is_abandoned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: f32, y: f32) -> Spot {
        Spot { x, y, display: None }
    }

    fn runner(locate: Arc<Locate>) -> (Runner, Receiver<(u64, Option<Spot>)>) {
        let (tx, rx) = bounded(4);
        let runner = Runner::new(locate, move |ticket, at| {
            let _ = tx.send((ticket, at));
        });
        (runner, rx)
    }

    #[test]
    fn command_gets_the_position_that_follows() {
        let (runner, done) = runner(Arc::new(|departure, _| {
            assert_eq!(departure.machine, "Atelier");
            departure.at.clone()
        }));
        let (pending, lookup) = Pending::new(7, "Atelier".into(), true);
        runner.start(lookup);
        pending.set_position(Some(spot(0.25, 0.5)));
        assert_eq!(done.recv_timeout(Duration::from_secs(5)), Ok((7, Some(spot(0.25, 0.5)))));
    }

    #[test]
    fn command_runs_without_a_position_that_never_comes() {
        let (runner, done) = runner(Arc::new(|departure, _| departure.at.is_none().then(|| spot(0.5, 0.5))));
        let (_pending, lookup) = Pending::new(1, "Atelier".into(), true);
        runner.start(lookup);
        assert_eq!(done.recv_timeout(Duration::from_secs(5)), Ok((1, Some(spot(0.5, 0.5)))));
    }

    #[test]
    fn late_answer_is_ignored() {
        let (runner, done) = runner(Arc::new(|_, _| {
            std::thread::sleep(TIMEOUT * 2);
            Some(spot(0.5, 0.5))
        }));
        let (pending, lookup) = Pending::new(1, "Atelier".into(), true);
        pending.set_position(None);
        runner.start(lookup);
        assert_eq!(done.recv_timeout(Duration::from_secs(5)), Ok((1, None)));
        assert!(done.recv_timeout(TIMEOUT * 2).is_err());
    }

    #[test]
    fn abandoned_arrival_stops_the_command() {
        let (stopped_tx, stopped) = bounded(1);
        let (runner, _done) = runner(Arc::new(move |_, keep_waiting| {
            let start = Instant::now();
            while keep_waiting() {
                std::thread::sleep(Duration::from_millis(1));
            }
            let _ = stopped_tx.send(start.elapsed());
            None
        }));
        let (pending, lookup) = Pending::new(1, "Atelier".into(), true);
        pending.set_position(None);
        runner.start(lookup);
        std::thread::sleep(Duration::from_millis(30));
        drop(pending);
        assert!(stopped.recv_timeout(Duration::from_secs(5)).unwrap() < TIMEOUT);
    }
}
