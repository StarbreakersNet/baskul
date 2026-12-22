//! Logique de la machine pilotée, indépendante du système : position du
//! curseur, détection de la sortie par le bord, remappage des touches.
//! L'injection réelle des événements est faite par l'`Emulator` de la
//! plateforme.

use crate::geometry::{Layout, Point, Rect, Step};
use crate::protocol::{Edge, Message, MouseButton};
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
/// (seuil observé, non documenté). Il longe le bas de l'écran, où seule la
/// pointe du curseur dépasse, loin des coins actifs.
pub fn wake_path(from: Point, layout: &Layout) -> Vec<Point> {
    const STEPS: i32 = 12;
    const STEP: i32 = 20;
    const CORNER: i32 = 50;
    let display = layout.nearest_display(from);
    let x = from.x.max(display.left + CORNER).min(display.right - CORNER);
    let step = if x < display.center().x { STEP } else { -STEP };
    let xs: Vec<i32> = (0..=STEPS).chain((0..STEPS).rev()).map(|i| x + i * step).collect();
    // Le curseur dépasserait sur un écran placé en dessous.
    let has_display_below = xs.iter().any(|x| layout.display_at(Point::new(*x, display.bottom)).is_some());
    let y = if has_display_below { from.y } else { display.bottom - 1 };
    xs.into_iter().map(|x| Point::new(x, y)).collect()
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
        }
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
            Message::Enter { edge, ratio, exits } => {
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
                let p = match &landing.at {
                    Some(spot) => self.layout.locate(spot, |id| emu.find_display(id)),
                    None => self.resume_point(emu),
                };
                log::debug!("le curseur arrive par raccourci ou commande en {p:?}");
                self.activate(emu, p, exits, landing.bubble);
                None
            }
            Message::Motion { dx, dy } => {
                if !self.active {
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
                self.buttons[button.index()] = down;
                emu.button(button, down);
                None
            }
            Message::Wheel { dx, dy } => {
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
                self.buttons = [false; 5];
                emu.release_all();
                if self.active {
                    self.active = false;
                    emu.hide_cursor();
                    status::set_remote_active(false);
                }
                None
            }
            _ => None,
        }
    }

    /// Position réelle du curseur, ou la dernière connue.
    fn resume_point<E: Emulator>(&self, emu: &mut E) -> Point {
        let p = emu.cursor().unwrap_or(self.pos);
        if self.layout.display_at(p).is_some() { p } else { self.layout.nearest_display(p).center() }
    }

    fn activate<E: Emulator>(&mut self, emu: &mut E, p: Point, exits: Vec<Edge>, bubble: bool) {
        self.exits = exits;
        self.pos = p;
        self.acc_x = 0.0;
        self.acc_y = 0.0;
        self.active = true;
        self.last_move = Some(Instant::now());
        emu.show_cursor();
        emu.entered();
        emu.move_to(p, 0, 0);
        if bubble {
            emu.arrived();
        }
        status::set_remote_active(true);
    }

    pub fn disconnected<E: Emulator>(&mut self, emu: &mut E) {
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
    use crate::protocol::{Landing, Spot};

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

    fn jump(exits: Vec<Edge>) -> Message {
        Message::Jump { exits, landing: Landing::default() }
    }

    impl Emulator for FakeEmu {
        fn layout(&mut self) -> Layout {
            Layout::new(vec![Rect::new(0, 0, 1440, 900)])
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
    fn wake_path_follows_the_bottom_of_the_screen() {
        let display = Rect::new(-1000, 0, 0, 800);
        let layout = Layout::new(vec![display, Rect::new(0, 0, 1000, 800)]);
        for from in [Point::new(-1000, 0), Point::new(-1, 799), Point::new(-500, 400)] {
            let path = wake_path(from, &layout);
            assert!(path.iter().all(|p| p.y == 799 && p.x >= -950 && p.x <= -50));
            assert!(path.iter().any(|p| (p.x - path[0].x).abs() > 200));
            assert_eq!(path.first(), path.last());
            assert!(path.windows(2).all(|w| (w[0].x - w[1].x).abs() == 20));
        }
    }

    #[test]
    fn wake_path_avoids_a_screen_below() {
        let layout = Layout::new(vec![Rect::new(0, 0, 1000, 800), Rect::new(0, 800, 1000, 1600)]);
        let path = wake_path(Point::new(300, 400), &layout);
        assert!(path.iter().all(|p| p.y == 400));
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
    fn disconnect_releases() {
        let mut emu = FakeEmu::default();
        let mut core = SecondaryCore::new(1.0, BTreeMap::new());
        core.handle(&mut emu, Message::Enter { edge: Edge::Left, ratio: 0.5, exits: vec![Edge::Left] });
        core.disconnected(&mut emu);
        assert_eq!(emu.released, 1);
        assert!(!core.is_active());
    }
}
