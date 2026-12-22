//! Logique de la machine pilotée, indépendante du système : position du
//! curseur, détection de la sortie par le bord, remappage des touches.
//! L'injection réelle des événements est faite par l'`Emulator` de la
//! plateforme.

use crate::arrival::{Departure, Lookup, Pending};
use crate::geometry::{Layout, Point, Rect, Step};
use crate::protocol::{Edge, Message, MouseButton, Spot};
use crate::status;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Injection des événements dans le système local.
pub trait Emulator {
    fn layout(&mut self) -> Layout;
    /// Écran désigné par un identifiant propre au système (voir `Spot`).
    fn find_display(&mut self, _id: &str) -> Option<Rect> {
        None
    }
    /// Identifiant de l'écran où se trouve `p`, accepté par `find_display`.
    fn display_id(&mut self, _p: Point) -> Option<String> {
        None
    }
    /// Déplace le curseur en `p` (`dx`, `dy` : déplacement correspondant).
    fn move_to(&mut self, p: Point, dx: i32, dy: i32);
    fn button(&mut self, button: MouseButton, down: bool);
    /// Molette en unités Windows (120 = un cran), `dy > 0` vers le haut,
    /// `dx > 0` vers la droite.
    fn wheel(&mut self, dx: i32, dy: i32);
    /// Touche physique (code HID).
    fn key(&mut self, code: u32, down: bool, repeat: bool);
    fn release_all(&mut self);
    /// Le clavier et la souris partent : le curseur est masqué, jusqu'à
    /// `show_cursor` ou jusqu'à ce que la souris de cette machine bouge (voir
    /// `HiddenCursor`).
    fn hide_cursor(&mut self) {}
    fn show_cursor(&mut self) {}
    /// Le curseur arrive sur cette machine (réveil de l'écran…).
    fn entered(&mut self) {}
    /// Le curseur est placé à son point d'arrivée (bulle d'arrivée).
    fn arrived(&mut self) {}
    /// Position réelle du curseur, si disponible.
    fn cursor(&mut self) -> Option<Point> {
        None
    }
    /// L'utilisateur est actif sur la machine principale : repousse la veille
    /// de l'écran, l'économiseur et le statut "absent" des messageries.
    fn keep_active(&mut self) {}
    /// Comme `keep_active`, après une absence : fait aussi quitter
    /// l'économiseur d'écran, qu'un déplacement nul ne ferme pas.
    fn wake(&mut self) {
        self.keep_active();
    }
}

/// Dernier événement injecté par Baskul sur cette machine : ce qui suit
/// vient de son propre clavier ou trackpad.
static INJECTED_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn note_injected() {
    *INJECTED_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
}

pub fn injected_at() -> Option<Instant> {
    *INJECTED_AT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Déplacement du curseur, en pixels, qui réveille l'écran (activité partagée).
pub const WAKE_NUDGE: i32 = 3;

/// Aller-retour du curseur, par petits pas, comme une main qui bouge la
/// souris : l'économiseur de macOS ne se fermerait qu'au-delà de 200 pixels
/// (seuil observé, non documenté). Il va vers le milieu de l'écran, loin des
/// coins actifs.
pub fn wake_path(from: Point, display: Rect) -> Vec<Point> {
    const STEPS: i32 = 12;
    const STEP: i32 = 20;
    let step = if from.x < display.center().x { STEP } else { -STEP };
    (1..=STEPS).chain((0..STEPS).rev()).map(|i| Point::new(from.x + i * step, from.y)).collect()
}

/// Curseur masqué quand le clavier et la souris quittent cette machine. La
/// couche système relève sa position à intervalles réguliers (`POLL`) : le
/// déplacement nul de l'activité partagée ne la change pas, et celui du
/// réveil reste dans la tolérance (sauf sur macOS, qui l'ignore à part).
#[derive(Debug, Default)]
pub struct HiddenCursor {
    hidden: bool,
    rest: Option<Point>,
}

impl HiddenCursor {
    pub const POLL: Duration = Duration::from_millis(50);

    pub const fn new() -> HiddenCursor {
        HiddenCursor { hidden: false, rest: None }
    }

    /// Renvoie `true` s'il était visible.
    pub fn hide(&mut self) -> bool {
        self.rest = None;
        !std::mem::replace(&mut self.hidden, true)
    }

    /// Renvoie `true` s'il était masqué.
    pub fn show(&mut self) -> bool {
        std::mem::replace(&mut self.hidden, false)
    }

    /// La souris de cette machine a-t-elle bougé ? Le premier relevé sert de
    /// référence : à l'appel de `hide`, le système n'a pas toujours appliqué
    /// le dernier déplacement reçu.
    pub fn has_moved(&mut self, now: Point) -> bool {
        let rest = *self.rest.get_or_insert(now);
        self.hidden && ((now.x - rest.x).abs() > WAKE_NUDGE || (now.y - rest.y).abs() > WAKE_NUDGE)
    }
}

/// Si le curseur a été déplacé localement (trackpad du Mac…) depuis notre
/// dernier déplacement, on repart de sa position réelle.
const RESYNC_DISTANCE: i32 = 8;
const RESYNC_DELAY: Duration = Duration::from_millis(250);

pub struct SecondaryCore {
    active: bool,
    /// Bords par lesquels le curseur peut repartir vers une machine voisine
    /// (vide : il ne repart que par raccourci ou commande).
    exits: Vec<Edge>,
    pos: Point,
    speed: f64,
    acc_x: f64,
    acc_y: f64,
    buttons: [bool; 5],
    remap: BTreeMap<u32, u32>,
    layout: Layout,
    layout_at: Option<Instant>,
    last_move: Option<Instant>,
    /// Une commande choisit où le curseur arrive (voir `arrival.rs`).
    has_arrival_command: bool,
    /// Sans bulle quand cette commande a placé le curseur.
    arrival_hides_bubble: bool,
    /// Machine quittée, annoncée juste avant un `Jump`.
    departure: Option<Departure>,
    /// La machine est déjà pilotée, mais son curseur, masqué, attend de savoir
    /// où se poser.
    arrival: Option<Pending>,
    lookup: Option<Lookup>,
    arrivals: u64,
}

impl SecondaryCore {
    pub fn new(speed: f64, remap: BTreeMap<u32, u32>) -> SecondaryCore {
        SecondaryCore {
            active: false,
            exits: Vec::new(),
            pos: Point::default(),
            speed,
            acc_x: 0.0,
            acc_y: 0.0,
            buttons: [false; 5],
            remap,
            layout: Layout::default(),
            layout_at: None,
            last_move: None,
            has_arrival_command: false,
            arrival_hides_bubble: false,
            departure: None,
            arrival: None,
            lookup: None,
            arrivals: 0,
        }
    }

    pub fn with_arrival_command(self, hides_bubble: bool) -> SecondaryCore {
        SecondaryCore { has_arrival_command: true, arrival_hides_bubble: hides_bubble, ..self }
    }

    /// Question à poser à la commande après un `handle` ; sa réponse revient
    /// par `located`.
    pub fn take_lookup(&mut self) -> Option<Lookup> {
        self.lookup.take()
    }

    fn resync<E: Emulator>(&mut self, emu: &mut E) {
        let idle = self.last_move.is_none_or(|t| t.elapsed() > RESYNC_DELAY);
        if !idle {
            return;
        }
        if let Some(real) = emu.cursor() {
            if (real.x - self.pos.x).abs() > RESYNC_DISTANCE || (real.y - self.pos.y).abs() > RESYNC_DISTANCE {
                if self.layout.display_at(real).is_some() {
                    log::debug!("curseur déplacé localement : {:?} → {:?}", self.pos, real);
                    self.pos = real;
                }
            }
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    fn refresh_layout<E: Emulator>(&mut self, emu: &mut E, force: bool) {
        let stale = self.layout_at.is_none_or(|t| t.elapsed() > Duration::from_secs(1));
        if force || stale {
            let l = emu.layout();
            if l != self.layout {
                log::info!("écrans : {:?}", l.displays);
            }
            self.layout = l;
            self.layout_at = Some(Instant::now());
        }
    }

    /// Traite un message de la machine principale. Renvoie éventuellement un
    /// message à lui renvoyer.
    pub fn handle<E: Emulator>(&mut self, emu: &mut E, msg: Message) -> Option<Message> {
        match msg {
            Message::Departure { machine, at } => {
                self.departure = Some(Departure { machine, at });
                None
            }
            Message::LeftAt { at } => {
                if let Some(arrival) = &self.arrival {
                    arrival.set_position(at);
                }
                None
            }
            Message::Enter { edge, ratio, exits } => {
                self.departure = None;
                self.refresh_layout(emu, true);
                let p = self.layout.point_on_edge(edge, ratio, 0);
                log::debug!("le curseur arrive par {edge:?} en {p:?}");
                self.activate(emu, p, exits, true);
                None
            }
            Message::Exits { exits } => {
                self.exits = exits;
                None
            }
            Message::Jump { exits, landing } => {
                self.refresh_layout(emu, true);
                let departure = self.departure.take().filter(|_| self.has_arrival_command);
                let p = match (&landing.at, departure) {
                    (Some(spot), _) => self.layout.locate(spot, |id| emu.find_display(id)),
                    (None, Some(departure)) => {
                        self.wait_for_landing(emu, exits, departure, landing.bubble);
                        return None;
                    }
                    (None, None) => self.resume_point(emu),
                };
                log::debug!("le curseur arrive par raccourci ou commande en {p:?}");
                self.activate(emu, p, exits, landing.bubble);
                None
            }
            Message::Motion { dx, dy } => {
                if !self.active {
                    return None;
                }
                if let Some(arrival) = &mut self.arrival {
                    arrival.add_motion(dx as f64 * self.speed, dy as f64 * self.speed);
                    return None;
                }
                self.refresh_layout(emu, false);
                self.resync(emu);
                let fx = dx as f64 * self.speed + self.acc_x;
                let fy = dy as f64 * self.speed + self.acc_y;
                let ix = fx.trunc();
                let iy = fy.trunc();
                self.acc_x = fx - ix;
                self.acc_y = fy - iy;
                let (ix, iy) = (ix as i32, iy as i32);
                if ix == 0 && iy == 0 {
                    return None;
                }
                // Pas de sortie pendant un glisser (bouton enfoncé), ni quand un programme de
                // `pause_edges_for` est au premier plan.
                let exits: &[Edge] =
                    if self.buttons.iter().any(|b| *b) || status::edges_paused() { &[] } else { &self.exits };
                match self.layout.step(self.pos, ix, iy, exits) {
                    Step::Move(p) => {
                        let (mdx, mdy) = (p.x - self.pos.x, p.y - self.pos.y);
                        self.pos = p;
                        self.last_move = Some(Instant::now());
                        // Même immobile contre un bord, on transmet le
                        // déplacement demandé (utile pour le Dock, les jeux…).
                        emu.move_to(p, if mdx == 0 { ix } else { mdx }, if mdy == 0 { iy } else { mdy });
                        None
                    }
                    Step::Exit(edge, ratio) => {
                        self.active = false;
                        log::debug!("le curseur repart par {edge:?} (ratio {ratio:.3})");
                        emu.hide_cursor();
                        status::set_remote_active(false);
                        Some(Message::Leave { edge, ratio })
                    }
                }
            }
            Message::Button { button, down } => {
                self.land(emu, None);
                self.buttons[button.index()] = down;
                emu.button(button, down);
                None
            }
            Message::Wheel { dx, dy } => {
                self.land(emu, None);
                emu.wheel(dx, dy);
                None
            }
            Message::Key { code, down, repeat } => {
                let code = self.remap.get(&code).copied().unwrap_or(code);
                emu.key(code, down, repeat);
                None
            }
            // La machine principale reprend la main (raccourci, menu,
            // verrouillage de session…) : tout est relâché ici.
            Message::ReleaseAll => {
                let at = self.position(emu);
                self.arrival = None;
                self.buttons = [false; 5];
                emu.release_all();
                if self.active {
                    self.active = false;
                    emu.hide_cursor();
                    status::set_remote_active(false);
                }
                Some(Message::LeftAt { at })
            }
            _ => None,
        }
    }

    /// Position réelle du curseur, ou la dernière connue.
    fn resume_point<E: Emulator>(&self, emu: &mut E) -> Point {
        let p = emu.cursor().unwrap_or(self.pos);
        if self.layout.display_at(p).is_some() { p } else { self.layout.nearest_display(p).center() }
    }

    /// Position du curseur, pour la machine où il part.
    fn position<E: Emulator>(&mut self, emu: &mut E) -> Option<Spot> {
        self.refresh_layout(emu, false);
        self.resync(emu);
        self.layout.spot_at(self.pos, |p| emu.display_id(p))
    }

    fn activate<E: Emulator>(&mut self, emu: &mut E, p: Point, exits: Vec<Edge>, bubble: bool) {
        self.take_control(emu, exits);
        self.place(emu, p, bubble);
    }

    fn take_control<E: Emulator>(&mut self, emu: &mut E, exits: Vec<Edge>) {
        self.exits = exits;
        self.acc_x = 0.0;
        self.acc_y = 0.0;
        self.active = true;
        self.arrival = None;
        emu.entered();
        status::set_remote_active(true);
    }

    fn place<E: Emulator>(&mut self, emu: &mut E, p: Point, bubble: bool) {
        self.pos = p;
        self.last_move = Some(Instant::now());
        emu.show_cursor();
        emu.move_to(p, 0, 0);
        if bubble {
            emu.arrived();
        }
    }

    /// Le clavier agit déjà ici ; le curseur attend la réponse de la commande.
    fn wait_for_landing<E: Emulator>(&mut self, emu: &mut E, exits: Vec<Edge>, departure: Departure, bubble: bool) {
        self.take_control(emu, exits);
        self.pos = self.resume_point(emu);
        emu.hide_cursor();
        self.arrivals += 1;
        let (pending, lookup) = Pending::new(self.arrivals, departure.machine, bubble);
        if departure.at.is_some() {
            pending.set_position(departure.at);
        }
        self.arrival = Some(pending);
        self.lookup = Some(lookup);
    }

    /// Réponse de la commande à la question `ticket` (`None` : aucune).
    pub fn located<E: Emulator>(&mut self, emu: &mut E, ticket: u64, at: Option<Spot>) {
        if self.arrival.as_ref().is_some_and(|a| a.is_for(ticket)) {
            self.land(emu, at);
        }
    }

    /// Fin de l'attente : le curseur se pose en `at`, ou à sa dernière position.
    fn land<E: Emulator>(&mut self, emu: &mut E, at: Option<Spot>) {
        let Some(arrival) = self.arrival.take() else { return };
        let answer = at.and_then(|spot| self.layout.locate_exactly(&spot, |id| emu.find_display(id)));
        log::debug!("le curseur se pose en {answer:?} (sans réponse : {:?})", self.pos);
        let p = self.layout.moved(answer.unwrap_or(self.pos), arrival.moved);
        self.place(emu, p, arrival.bubble && !(answer.is_some() && self.arrival_hides_bubble));
    }

    pub fn disconnected<E: Emulator>(&mut self, emu: &mut E) {
        self.arrival = None;
        self.departure = None;
        self.active = false;
        self.buttons = [false; 5];
        emu.release_all();
        emu.show_cursor();
        status::set_remote_active(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Landing;

    #[derive(Default)]
    struct FakeEmu {
        cursor: Option<Point>,
        moves: Vec<(Point, i32, i32)>,
        keys: Vec<(u32, bool, bool)>,
        buttons: Vec<(MouseButton, bool)>,
        released: usize,
        arrivals: usize,
        hidden: bool,
    }

    const LEFT_DISPLAY: Rect = Rect::new(-1000, 0, 0, 800);

    /// Une machine avec une commande d'arrivée, dont le curseur est en (800, 200),
    /// rejointe par raccourci depuis "Bureau".
    fn arriving(at: Option<Spot>) -> (SecondaryCore, FakeEmu) {
        let mut emu = FakeEmu { cursor: Some(Point::new(800, 200)), ..Default::default() };
        let mut core = SecondaryCore::new(1.0, BTreeMap::new()).with_arrival_command(false);
        core.handle(&mut emu, Message::Departure { machine: "Bureau".into(), at });
        core.handle(&mut emu, jump(vec![Edge::Left]));
        (core, emu)
    }

    fn spot(x: f32, y: f32, display: Option<&str>) -> Spot {
        Spot { x, y, display: display.map(str::to_string) }
    }

    fn last_position(emu: &FakeEmu) -> Option<Point> {
        emu.moves.last().map(|(p, _, _)| *p)
    }

    fn jump(exits: Vec<Edge>) -> Message {
        Message::Jump { exits, landing: Landing::default() }
    }

    impl Emulator for FakeEmu {
        fn layout(&mut self) -> Layout {
            Layout::new(vec![Rect::new(0, 0, 1440, 900)])
        }
        fn find_display(&mut self, id: &str) -> Option<Rect> {
            (id == "gauche").then_some(LEFT_DISPLAY)
        }
        fn display_id(&mut self, _p: Point) -> Option<String> {
            Some("principal".into())
        }
        fn move_to(&mut self, p: Point, dx: i32, dy: i32) {
            self.moves.push((p, dx, dy));
        }
        fn button(&mut self, button: MouseButton, down: bool) {
            self.buttons.push((button, down));
        }
        fn wheel(&mut self, _dx: i32, _dy: i32) {}
        fn key(&mut self, code: u32, down: bool, repeat: bool) {
            self.keys.push((code, down, repeat));
        }
        fn release_all(&mut self) {
            self.released += 1;
        }
        fn hide_cursor(&mut self) {
            self.hidden = true;
        }
        fn show_cursor(&mut self) {
            self.hidden = false;
        }
        fn arrived(&mut self) {
            self.arrivals += 1;
        }
        fn cursor(&mut self) -> Option<Point> {
            self.cursor
        }
    }

    #[test]
    fn enter_move_and_leave() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        assert_eq!(
            core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] }),
            None
        );
        assert_eq!(emu.moves.last().unwrap().0, Point::new(0, 450));
        core.handle(&mut emu, Message::Motion { dx: 10, dy: 0 });
        assert_eq!(emu.moves.last().unwrap().0, Point::new(10, 450));
        // Retour vers la gauche : sortie.
        let r = core.handle(&mut emu, Message::Motion { dx: -20, dy: 0 });
        assert!(matches!(r, Some(Message::Leave { .. })));
        assert!(!core.is_active());
        // Les déplacements suivants sont ignorés jusqu'au prochain Enter.
        let n = emu.moves.len();
        core.handle(&mut emu, Message::Motion { dx: 5, dy: 5 });
        assert_eq!(emu.moves.len(), n);
    }

    #[test]
    fn jump_resumes_at_cursor_position() {
        let mut emu = FakeEmu { cursor: Some(Point::new(800, 200)), ..Default::default() };
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, jump(vec![Edge::Left]));
        assert!(core.is_active());
        assert_eq!(emu.moves.last().unwrap().0, Point::new(800, 200));
        core.handle(&mut emu, Message::Motion { dx: -10, dy: 5 });
        assert_eq!(emu.moves.last().unwrap().0, Point::new(790, 205));
        // Sortie par la gauche, comme après un passage par le bord.
        assert!(matches!(core.handle(&mut emu, Message::Motion { dx: -900, dy: 0 }), Some(Message::Leave { .. })));
    }

    #[test]
    fn jump_without_exit_never_leaves() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] });
        core.handle(&mut emu, Message::Motion { dx: 100, dy: 0 });
        // Position réelle inconnue : dernière position connue.
        core.handle(&mut emu, jump(vec![]));
        assert_eq!(emu.moves.last().unwrap().0, Point::new(100, 450));
        for _ in 0..3 {
            assert_eq!(core.handle(&mut emu, Message::Motion { dx: -1000, dy: 0 }), None);
        }
        assert!(core.is_active());
        assert_eq!(emu.moves.last().unwrap().0, Point::new(0, 450));
    }

    #[test]
    fn jump_lands_on_the_requested_spot() {
        let mut emu = FakeEmu { cursor: Some(Point::new(800, 200)), ..Default::default() };
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        let spot = Spot { x: 0.25, y: 0.5, display: None };
        core.handle(&mut emu, Message::Jump { exits: vec![], landing: Landing { at: Some(spot), bubble: false } });
        assert!(core.is_active());
        assert_eq!(emu.moves.last().unwrap().0, Point::new(360, 450));
        assert_eq!(emu.arrivals, 0);
        core.handle(&mut emu, jump(vec![]));
        assert_eq!(emu.arrivals, 1);
    }

    #[test]
    fn cursor_is_hidden_once_the_machine_is_left() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        // Pas encore pilotée : son curseur lui appartient.
        core.handle(&mut emu, Message::ReleaseAll);
        assert!(!emu.hidden);
        core.handle(&mut emu, jump(vec![Edge::Left]));
        core.handle(&mut emu, Message::ReleaseAll);
        assert!(emu.hidden);
        core.handle(&mut emu, jump(vec![Edge::Left]));
        assert!(!emu.hidden);
        core.handle(&mut emu, Message::Motion { dx: -2000, dy: 0 });
        assert!(emu.hidden);
        core.disconnected(&mut emu);
        assert!(!emu.hidden);
    }

    #[test]
    fn wake_path_returns_to_its_start() {
        let display = Rect::new(-1000, 0, 0, 800);
        for from in [Point::new(-1000, 0), Point::new(-1, 799), Point::new(-500, 400)] {
            let path = wake_path(from, display);
            assert_eq!(path.last(), Some(&from));
            assert!(path.iter().all(|p| display.contains(*p)));
            assert!(path.iter().any(|p| (p.x - from.x).abs() > 200));
            let previous = std::iter::once(&from).chain(&path);
            assert!(previous.zip(&path).all(|(a, b)| (a.x - b.x).abs() == 20 && a.y == b.y));
        }
    }

    #[test]
    fn hidden_cursor_comes_back_when_the_local_mouse_moves() {
        let mut cursor = HiddenCursor::new();
        assert!(!cursor.show());
        assert!(cursor.hide());
        assert!(!cursor.hide());
        let rest = Point::new(500, 300);
        assert!(!cursor.has_moved(rest));
        assert!(!cursor.has_moved(rest));
        assert!(!cursor.has_moved(Point::new(rest.x - WAKE_NUDGE, rest.y)));
        assert!(cursor.has_moved(Point::new(500, 305)));
        assert!(cursor.show());
        assert!(!cursor.has_moved(Point::new(900, 900)));
        // Masqué de nouveau, ailleurs : nouvelle référence.
        assert!(cursor.hide());
        assert!(!cursor.has_moved(Point::new(20, 20)));
    }

    #[test]
    fn no_leave_while_dragging() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] });
        core.handle(&mut emu, Message::Button { button: MouseButton::Left, down: true });
        assert_eq!(core.handle(&mut emu, Message::Motion { dx: -50, dy: 0 }), None);
        assert_eq!(emu.moves.last().unwrap().0, Point::new(0, 450));
        core.handle(&mut emu, Message::Button { button: MouseButton::Left, down: false });
        assert!(core.handle(&mut emu, Message::Motion { dx: -5, dy: 0 }).is_some());
    }

    #[test]
    fn speed_accumulates_fractions() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(0.5, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] });
        for _ in 0..10 {
            core.handle(&mut emu, Message::Motion { dx: 1, dy: 0 });
        }
        assert_eq!(emu.moves.last().unwrap().0, Point::new(5, 450));
    }

    #[test]
    fn remap_applies() {
        let mut emu = FakeEmu::default();
        let mut remap = BTreeMap::new();
        remap.insert(0x070039, 0x0700e0);
        let mut core = SecondaryCore::new(1.0, remap);
        core.handle(&mut emu, Message::Key { code: 0x070039, down: true, repeat: false });
        core.handle(&mut emu, Message::Key { code: 0x070004, down: true, repeat: false });
        assert_eq!(emu.keys, vec![(0x0700e0, true, false), (0x070004, true, false)]);
    }

    #[test]
    fn release_all_ends_remote_control() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, jump(vec![]));
        assert!(core.is_active());
        core.handle(&mut emu, Message::ReleaseAll);
        assert!(!core.is_active());
        // Les déplacements arrivés trop tard sont ignorés.
        let n = emu.moves.len();
        core.handle(&mut emu, Message::Motion { dx: 5, dy: 5 });
        assert_eq!(emu.moves.len(), n);
    }

    #[test]
    fn cursor_lands_where_the_command_answers() {
        let (mut core, mut emu) = arriving(Some(spot(0.5, 0.5, None)));
        // Déjà pilotée : le clavier n'attend pas. Le curseur, lui, reste masqué.
        assert!(core.is_active() && emu.hidden && emu.moves.is_empty());
        core.handle(&mut emu, Message::Key { code: 0x070004, down: true, repeat: false });
        assert_eq!(emu.keys.len(), 1);
        // Les déplacements reçus entre-temps s'ajoutent au point répondu.
        core.handle(&mut emu, Message::Motion { dx: 6, dy: 0 });
        core.handle(&mut emu, Message::Motion { dx: 4, dy: -5 });
        assert!(emu.moves.is_empty());
        let ticket = core.take_lookup().unwrap().ticket;
        core.located(&mut emu, ticket, Some(spot(0.5, 0.5, None)));
        assert_eq!(last_position(&emu), Some(Point::new(730, 445)));
        assert!(!emu.hidden);
        assert_eq!(emu.arrivals, 1);
        core.handle(&mut emu, Message::Motion { dx: 1, dy: 0 });
        assert_eq!(last_position(&emu), Some(Point::new(731, 445)));
        // Une seconde réponse ne le déplace plus.
        core.located(&mut emu, ticket, Some(spot(0.0, 0.0, None)));
        assert_eq!(last_position(&emu), Some(Point::new(731, 445)));
    }

    #[test]
    fn answer_may_name_a_display() {
        for (display, expected) in [("gauche", Point::new(-500, 400)), ("débranché", Point::new(800, 200))] {
            let (mut core, mut emu) = arriving(None);
            let ticket = core.take_lookup().unwrap().ticket;
            core.layout = Layout::new(vec![Rect::new(0, 0, 1440, 900), LEFT_DISPLAY]);
            core.located(&mut emu, ticket, Some(spot(0.5, 0.5, Some(display))));
            assert_eq!(last_position(&emu), Some(expected), "{display}");
        }
    }

    #[test]
    fn without_an_answer_the_cursor_resumes() {
        let (mut core, mut emu) = arriving(None);
        let ticket = core.take_lookup().unwrap().ticket;
        core.located(&mut emu, ticket, None);
        assert_eq!(last_position(&emu), Some(Point::new(800, 200)));
        assert!(!emu.hidden);
    }

    #[test]
    fn bubble_may_be_hidden_when_the_command_answers() {
        let answers = [(Some(spot(0.5, 0.5, None)), 0), (None, 1), (Some(spot(0.5, 0.5, Some("débranché"))), 1)];
        for (at, bubbles) in answers {
            let (mut core, mut emu) = arriving(None);
            core.arrival_hides_bubble = true;
            let ticket = core.take_lookup().unwrap().ticket;
            core.located(&mut emu, ticket, at);
            assert_eq!((emu.moves.len(), emu.arrivals), (1, bubbles));
        }
        // Un clic met fin à l'attente : le curseur est à sa dernière position.
        let (mut core, mut emu) = arriving(None);
        core.arrival_hides_bubble = true;
        core.handle(&mut emu, Message::Button { button: MouseButton::Left, down: true });
        assert_eq!(emu.arrivals, 1);
    }

    #[test]
    fn click_or_wheel_ends_the_wait() {
        let click = Message::Button { button: MouseButton::Left, down: true };
        for msg in [click, Message::Wheel { dx: 0, dy: 120 }] {
            let (mut core, mut emu) = arriving(None);
            let ticket = core.take_lookup().unwrap().ticket;
            core.handle(&mut emu, Message::Motion { dx: 10, dy: 0 });
            core.handle(&mut emu, msg);
            assert_eq!(last_position(&emu), Some(Point::new(810, 200)));
            core.located(&mut emu, ticket, Some(spot(0.0, 0.0, None)));
            assert_eq!(last_position(&emu), Some(Point::new(810, 200)));
        }
    }

    #[test]
    fn leaving_during_the_wait_forgets_the_answer() {
        let (mut core, mut emu) = arriving(None);
        let ticket = core.take_lookup().unwrap().ticket;
        core.handle(&mut emu, Message::ReleaseAll);
        core.located(&mut emu, ticket, Some(spot(0.0, 0.0, None)));
        assert!(emu.moves.is_empty() && emu.hidden && !core.is_active());
        // Revenue aussitôt : la première réponse ne vaut pas pour la seconde.
        core.handle(&mut emu, Message::Departure { machine: "Bureau".into(), at: None });
        core.handle(&mut emu, jump(vec![]));
        core.located(&mut emu, ticket, Some(spot(0.0, 0.0, None)));
        assert!(emu.moves.is_empty());
        core.disconnected(&mut emu);
        assert!(!emu.hidden);
    }

    #[test]
    fn command_only_runs_on_a_free_arrival() {
        let departure = || Message::Departure { machine: "Bureau".into(), at: None };
        let at = Landing { at: Some(spot(0.5, 0.5, None)), bubble: true };
        let enter = Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![] };
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new()).with_arrival_command(false);
        // Par un bord, à un point demandé, ou à la reconnexion (sans `Departure`).
        core.handle(&mut emu, departure());
        core.handle(&mut emu, enter);
        core.handle(&mut emu, jump(vec![]));
        core.handle(&mut emu, departure());
        core.handle(&mut emu, Message::Jump { exits: vec![], landing: at });
        assert!(core.take_lookup().is_none());
        assert_eq!(emu.moves.len(), 3);
        // Sans commande réglée.
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, departure());
        core.handle(&mut emu, jump(vec![]));
        assert!(core.take_lookup().is_none());
        assert_eq!(emu.moves.len(), 4);
    }

    #[test]
    fn left_position_is_sent_back() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![] });
        core.handle(&mut emu, Message::Motion { dx: 720, dy: 0 });
        let at = Some(spot(720.5 / 1440.0, 450.5 / 900.0, Some("principal")));
        assert_eq!(core.handle(&mut emu, Message::ReleaseAll), Some(Message::LeftAt { at }));
    }

    #[test]
    fn disconnect_releases() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] });
        core.disconnected(&mut emu);
        assert_eq!(emu.released, 1);
        assert!(!core.is_active());
    }
}
