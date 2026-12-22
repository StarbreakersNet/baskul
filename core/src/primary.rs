//! Logique de la machine principale (celle qui a le clavier et la souris),
//! indépendante du système.
//!
//! Le module de capture de la plateforme appelle ces fonctions depuis ses
//! hooks d'entrée ; chaque fonction indique si l'événement doit être laissé
//! passer au système local (`Pass`) ou supprimé (`Swallow`, quand il est
//! envoyé à une pilotée).
//!
//! Les machines sont placées sur une grille : la principale en (0, 0), les
//! pilotées autour. Le curseur passe d'une machine à sa voisine connectée
//! par leur bord commun, ou directement par raccourci ou commande.

use crate::arrival::{Lookup, Pending};
use crate::capture;
use crate::config::{MachineCfg, MediaKeys, Placement};
use crate::geometry::{Layout, Point, Rect};
use crate::hotkey::Hotkey;
use crate::keymap;
use crate::net::PeerId;
use crate::protocol::{Edge, Landing, Message, MouseButton, Spot};
use crate::status;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Laisser l'événement au système local.
    Pass,
    /// Supprimer l'événement localement.
    Swallow,
}

/// Où va une touche ou un bouton enfoncé (mémorisé pour que le relâchement
/// aille au même endroit que l'appui, même si le curseur a changé de machine).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    Local,
    /// Pilotée, par son nom.
    Remote(String),
    /// Touche utilisée par un raccourci de Baskul : supprimée partout.
    Consumed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Mode {
    Local,
    /// Le clavier et la souris agissent sur cette pilotée (par son nom : elle
    /// garde sa place si elle se reconnecte).
    Remote(String),
}

/// Événements venant des pilotées (et commandes).
#[derive(Debug, Clone, PartialEq)]
pub enum PeerEvent {
    Connected {
        id: PeerId,
        name: String,
    },
    Disconnected {
        id: PeerId,
    },
    Leave {
        id: PeerId,
        edge: Edge,
        ratio: f32,
    },
    /// Position du curseur sur la pilotée quittée (réponse à `ReleaseAll`).
    LeftAt {
        id: PeerId,
        at: Option<Spot>,
    },
    /// Réponse de la commande d'arrivée à la question `ticket`.
    Located {
        ticket: u64,
        at: Option<Spot>,
    },
    /// Fin d'un délai de grâce (voir `RECONNECT_GRACE`) : on vérifie si la
    /// pilotée en cours est revenue.
    GraceOver,
    /// Commande `baskul switch`, lancée ici ou sur une pilotée.
    Switch {
        to: Destination,
        landing: Landing,
    },
    /// L'utilisateur est actif sur une pilotée (son propre clavier ou
    /// trackpad).
    UserActive {
        from: PeerId,
    },
    /// Un programme de `[activity] programs` est au premier plan ici.
    ProgramActive,
}

/// Machine où envoyer le clavier et la souris.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    Primary,
    /// Pilotée, par son nom.
    Client(String),
    /// Dernière pilotée utilisée (à défaut, la première connectée).
    LastClient,
    /// Machine suivante : la principale, puis les pilotées dans l'ordre.
    Next,
}

/// Coupure pendant que l'on pilote une machine : on attend ce délai avant de
/// ramener le curseur ici. Une reconnexion entre-temps (redémarrage de Baskul
/// sur la pilotée, après un changement de réglages…) reprend le pilotage là
/// où il en était.
pub const RECONNECT_GRACE: Duration = Duration::from_secs(4);

/// Intervalle minimal entre deux signaux d'activité (message aux pilotées, ou
/// maintien en activité de cette machine).
pub const ACTIVITY_INTERVAL: Duration = Duration::from_secs(10);

/// Sans activité depuis ce délai, l'économiseur d'écran a pu démarrer (une
/// minute au moins sous Windows et macOS) : le signal d'activité doit
/// réveiller la machine, pas seulement la garder active.
pub const WAKE_AFTER: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct PrimaryOptions {
    /// Nom de cette machine.
    pub name: String,
    /// Bascule en poussant la souris contre le bord de l'écran.
    pub edge_switching: bool,
    /// Côté de la principale où se place une nouvelle pilotée.
    pub new_client_side: Edge,
    pub corner: i32,
    /// Pilotées placées sur la grille.
    pub layout: Vec<Placement>,
    /// Aller sur la dernière pilotée utilisée.
    pub switch_hotkey: Option<Hotkey>,
    pub return_hotkey: Option<Hotkey>,
    /// Machine suivante (la principale, puis les pilotées).
    pub next_hotkey: Option<Hotkey>,
    pub lock_hotkey: Option<Hotkey>,
    /// Machine où agissent les touches multimédia.
    pub media_keys: MediaKeys,
    /// Activité partagée : cette machine reste active tant que l'utilisateur
    /// l'est sur une pilotée.
    pub mirror_activity: bool,
    /// Une commande choisit où le curseur arrive ici (voir `arrival.rs`).
    pub has_arrival_command: bool,
    /// Sans bulle quand cette commande a placé le curseur.
    pub arrival_hides_bubble: bool,
}

/// Services fournis par la plateforme.
pub trait Host {
    /// Écrans locaux (mis en cache par la plateforme).
    fn layout(&self) -> &Layout;
    fn cursor(&self) -> Point;
    /// Écran désigné par un identifiant propre au système (voir `Spot`).
    fn find_display(&self, id: &str) -> Option<Rect>;
    /// Identifiant de l'écran où se trouve `p`, accepté par `find_display`.
    fn display_id(&self, p: Point) -> Option<String>;
    /// Pose la question à la commande d'arrivée ; la réponse revient par
    /// `PeerEvent::Located`.
    fn locate(&mut self, lookup: Lookup);
    /// Le curseur part sur une pilotée. `at` : position actuelle du curseur.
    /// La plateforme cache le curseur et peut le recentrer, puis appeler
    /// `PrimaryCore::on_warped`.
    fn hide_cursor(&mut self, at: Point);
    /// Le curseur revient : le placer en `pos` et le réafficher.
    fn show_cursor(&mut self, pos: Point);
    /// Place en `pos` le curseur, déjà sur cette machine.
    fn move_cursor(&mut self, pos: Point);
    fn send(&mut self, to: PeerId, msg: Message);
    /// L'utilisateur est actif sans que ce système le voie (clavier et souris
    /// envoyés à une pilotée, ou utilisés directement sur celle-ci) :
    /// repousse la veille de l'écran, l'économiseur et le statut "absent".
    fn keep_active(&mut self) {}
    /// Comme `keep_active`, après une absence : fait aussi quitter
    /// l'économiseur d'écran, qu'un déplacement nul ne ferme pas.
    fn wake(&mut self) {
        self.keep_active();
    }
    /// La grille a changé (pilotée placée d'elle-même) : l'enregistrer.
    fn save_layout(&mut self, _machines: Vec<MachineCfg>) {}
    /// Le clavier et la souris reviennent sur cette machine, le curseur en
    /// `pos` (bulle d'arrivée).
    fn arrived(&mut self, _pos: Point) {}
}

/// Une machine de la grille.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Machine {
    Primary,
    Client(String),
}

pub struct PrimaryCore {
    opts: PrimaryOptions,
    /// Pilotées connectées : identifiant de connexion et nom.
    clients: Vec<(PeerId, String)>,
    mode: Mode,
    locked: bool,
    /// Dernière pilotée utilisée (raccourci "aller sur la pilotée").
    last_client: Option<String>,
    /// Position réelle du curseur pendant que l'on pilote une machine.
    anchor: Point,
    /// Point où le curseur a été recentré : permet de filtrer les
    /// déplacements aberrants.
    warped_to: Option<Point>,
    /// Curseur déplacé par une autre application : déjà noté dans le journal
    /// (une fois par passage sur une pilotée).
    moved_logged: bool,
    /// Position où le curseur a quitté l'écran local.
    exit_point: Point,
    key_targets: HashMap<u32, Target>,
    button_targets: [Option<Target>; 5],
    /// Touches physiquement enfoncées (pour les raccourcis).
    pressed: HashSet<u32>,
    /// Fin du délai de grâce de la pilotée en cours, déconnectée.
    grace_until: Option<Instant>,
    /// Dernier signal d'activité envoyé aux pilotées.
    peer_active_at: Option<Instant>,
    /// Dernière activité de cette machine : entrée locale, ou signal donné.
    local_active_at: Option<Instant>,
    /// Pilotée quittée, dont la position du curseur est attendue.
    leaving: Option<PeerId>,
    /// Le curseur est revenu à sa dernière position, en attendant la réponse
    /// de la commande d'arrivée.
    arrival: Option<Pending>,
    arrivals: u64,
}

impl PrimaryCore {
    pub fn new(opts: PrimaryOptions) -> PrimaryCore {
        PrimaryCore {
            opts,
            clients: Vec::new(),
            mode: Mode::Local,
            locked: false,
            last_client: None,
            anchor: Point::default(),
            warped_to: None,
            moved_logged: false,
            exit_point: Point::default(),
            key_targets: HashMap::new(),
            button_targets: Default::default(),
            pressed: HashSet::new(),
            grace_until: None,
            peer_active_at: None,
            local_active_at: None,
            leaving: None,
            arrival: None,
            arrivals: 0,
        }
    }

    pub fn is_remote(&self) -> bool {
        self.mode != Mode::Local
    }

    pub fn is_connected(&self) -> bool {
        !self.clients.is_empty()
    }

    /// Pilotée où agissent le clavier et la souris.
    pub fn active_client(&self) -> Option<&str> {
        match &self.mode {
            Mode::Remote(name) => Some(name),
            Mode::Local => None,
        }
    }

    fn id_of(&self, name: &str) -> Option<PeerId> {
        self.clients.iter().find(|(_, n)| n == name).map(|(id, _)| *id)
    }

    fn name_of(&self, id: PeerId) -> Option<String> {
        self.clients.iter().find(|(i, _)| *i == id).map(|(_, n)| n.clone())
    }

    fn send_to<H: Host>(&self, host: &mut H, name: &str, msg: Message) {
        if let Some(id) = self.id_of(name) {
            host.send(id, msg);
        }
    }

    fn input_target(&self) -> Target {
        match &self.mode {
            Mode::Remote(name) if self.id_of(name).is_some() => Target::Remote(name.clone()),
            // Coupure pendant le pilotage (délai de grâce) : rien ne part ni
            // n'arrive aux applications d'ici.
            Mode::Remote(_) => Target::Consumed,
            Mode::Local => Target::Local,
        }
    }

    fn local_buttons_down(&self) -> bool {
        self.button_targets.contains(&Some(Target::Local))
    }

    // ------------------------------------------------------------------
    // Grille
    // ------------------------------------------------------------------

    fn cell_of(&self, m: &Machine) -> Option<(i32, i32)> {
        match m {
            Machine::Primary => Some((0, 0)),
            Machine::Client(name) => self.opts.layout.iter().find(|p| &p.name == name).map(|p| p.cell),
        }
    }

    /// Machine connectée dans la case voisine de `from`, du côté `edge`.
    fn neighbor(&self, from: &Machine, edge: Edge) -> Option<Machine> {
        let (x, y) = self.cell_of(from)?;
        let cell = match edge {
            Edge::Left => (x - 1, y),
            Edge::Right => (x + 1, y),
            Edge::Top => (x, y - 1),
            Edge::Bottom => (x, y + 1),
        };
        if cell == (0, 0) {
            return Some(Machine::Primary);
        }
        let p = self.opts.layout.iter().find(|p| p.cell == cell)?;
        self.id_of(&p.name).map(|_| Machine::Client(p.name.clone()))
    }

    /// Bords de `m` par lesquels on rejoint une machine voisine connectée.
    fn exits(&self, m: &Machine) -> Vec<Edge> {
        if !self.opts.edge_switching {
            return Vec::new();
        }
        [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom]
            .into_iter()
            .filter(|e| self.neighbor(m, *e).is_some())
            .collect()
    }

    fn client_exits(&self, name: &str) -> Vec<Edge> {
        self.exits(&Machine::Client(name.to_string()))
    }

    /// Pilotées connectées, dans l'ordre de lecture de la grille (lignes de
    /// haut en bas, puis de gauche à droite).
    fn connected_in_order(&self) -> Vec<String> {
        let mut names: Vec<(Option<(i32, i32)>, String)> = self
            .clients
            .iter()
            .map(|(_, n)| (self.cell_of(&Machine::Client(n.clone())).map(|(x, y)| (y, x)), n.clone()))
            .collect();
        names.sort();
        names.into_iter().map(|(_, n)| n).collect()
    }

    /// Une pilotée inconnue se connecte : elle prend la première case libre
    /// à côté de la principale, et la grille est enregistrée.
    fn place<H: Host>(&mut self, host: &mut H, name: &str) {
        if self.opts.layout.iter().any(|p| p.name == name) {
            return;
        }
        let machines: Vec<MachineCfg> = self
            .opts
            .layout
            .iter()
            .map(|p| MachineCfg {
                name: p.name.clone(),
                x: p.cell.0,
                y: p.cell.1,
                hotkey: p.hotkey.as_ref().map(ToString::to_string).unwrap_or_default(),
            })
            .collect();
        let cell = crate::config::free_cell(&machines, self.opts.new_client_side);
        log::info!("{name:?} placée sur la grille en {cell:?}");
        self.opts.layout.push(Placement { name: name.to_string(), cell, hotkey: None });
        let mut machines = machines;
        machines.push(MachineCfg { name: name.to_string(), x: cell.0, y: cell.1, hotkey: String::new() });
        host.save_layout(machines);
    }

    /// La pilotée en cours apprend ses nouveaux bords de sortie.
    fn refresh_exits<H: Host>(&self, host: &mut H) {
        if let Mode::Remote(name) = &self.mode {
            self.send_to(host, name, Message::Exits { exits: self.client_exits(name) });
        }
    }

    // ------------------------------------------------------------------
    // Activité partagée
    // ------------------------------------------------------------------

    /// Entrée réelle de l'utilisateur : les machines qui ne la reçoivent pas
    /// sont tenues pour actives, elles aussi. Quand l'utilisateur s'arrête, les
    /// signaux cessent et chaque machine compte son inactivité normalement.
    fn user_input<H: Host>(&mut self, host: &mut H) {
        let active = self.active_client().and_then(|n| self.id_of(n));
        if self.is_remote() {
            // Clavier et souris agissent là-bas : ce système ne voit rien.
            self.keep_active(host);
        } else {
            self.local_active_at = Some(Instant::now());
        }
        self.notify_clients(host, active);
    }

    /// Manette utilisée ici : toutes les pilotées sont tenues pour actives.
    /// Pas cette machine : le jeu qui utilise la manette l'empêche lui-même
    /// de se mettre en veille.
    pub fn gamepad_input<H: Host>(&mut self, host: &mut H) {
        self.notify_clients(host, None);
    }

    /// Contrairement à une manette, rien ne dit que ce programme garde lui-même
    /// cette machine éveillée : elle est tenue pour active, elle aussi.
    fn program_active<H: Host>(&mut self, host: &mut H) {
        self.keep_active(host);
        self.notify_clients(host, None);
    }

    /// Signal d'activité aux pilotées (sauf `except`) ; chacune décide selon
    /// son propre réglage.
    fn notify_clients<H: Host>(&mut self, host: &mut H, except: Option<PeerId>) {
        if !due(self.peer_active_at) {
            return;
        }
        let targets: Vec<PeerId> = self.clients.iter().map(|(id, _)| *id).filter(|id| Some(*id) != except).collect();
        if targets.is_empty() {
            return;
        }
        self.peer_active_at = Some(Instant::now());
        for id in targets {
            host.send(id, Message::UserActive);
        }
    }

    fn keep_active<H: Host>(&mut self, host: &mut H) {
        if self.opts.mirror_activity && due(self.local_active_at) {
            let away = self.local_active_at.is_none_or(|t| t.elapsed() >= WAKE_AFTER);
            self.local_active_at = Some(Instant::now());
            if away {
                host.wake();
            } else {
                host.keep_active();
            }
        }
    }

    // ------------------------------------------------------------------
    // Souris
    // ------------------------------------------------------------------

    /// Déplacement en mode local : `cur` = position réelle du curseur,
    /// `next` = position demandée (éventuellement hors écran).
    pub fn local_motion<H: Host>(&mut self, host: &mut H, cur: Point, next: Point) -> Decision {
        // Un déplacement nul n'est pas une activité (c'est celui de
        // `Host::keep_active`).
        if cur != next {
            self.user_input(host);
        }
        if let Some(arrival) = &mut self.arrival {
            arrival.add_motion(f64::from(next.x - cur.x), f64::from(next.y - cur.y));
        }
        if self.is_remote()
            || !self.opts.edge_switching
            || self.locked
            || self.local_buttons_down()
            || status::edges_paused()
        {
            return Decision::Pass;
        }
        for edge in self.exits(&Machine::Primary) {
            let layout = host.layout();
            if !layout.pushes_against(cur, next, edge, self.opts.corner) {
                continue;
            }
            let Some(Machine::Client(name)) = self.neighbor(&Machine::Primary, edge) else { continue };
            let ratio = layout.ratio_on_edge(layout.clamp(next), edge);
            log::debug!("bascule vers {name:?} (ratio {ratio:.3})");
            let exits = self.client_exits(&name);
            self.go_remote(host, &name, cur, Message::Enter { edge: edge.opposite(), ratio, exits });
            return Decision::Swallow;
        }
        Decision::Pass
    }

    /// Le curseur quitte cette machine depuis `cur` ; `msg` le fait entrer sur
    /// la pilotée `name`.
    fn go_remote<H: Host>(&mut self, host: &mut H, name: &str, cur: Point, msg: Message) {
        self.mode = Mode::Remote(name.to_string());
        self.last_client = Some(name.to_string());
        self.exit_point = cur;
        self.anchor = cur;
        self.warped_to = None;
        self.moved_logged = false;
        self.leaving = None;
        self.arrival = None;
        self.send_to(host, name, msg);
        host.hide_cursor(cur);
        status::set_active_peer(Some(name));
    }

    /// Passe d'une pilotée à une autre ; `msg` fait entrer le curseur sur la
    /// nouvelle.
    fn hand_over<H: Host>(&mut self, host: &mut H, name: &str, msg: Message) {
        self.mode = Mode::Remote(name.to_string());
        self.last_client = Some(name.to_string());
        self.grace_until = None;
        self.leaving = None;
        self.send_to(host, name, msg);
        status::set_active_peer(Some(name));
    }

    /// La plateforme a recentré le curseur (mode distant).
    pub fn on_warped(&mut self, anchor: Point) {
        if self.is_remote() {
            self.anchor = anchor;
            self.warped_to = Some(anchor);
        }
    }

    /// Dernière position réelle du curseur connue en mode distant : celle
    /// du départ, du recentrage, ou vue par le dernier déplacement.
    pub fn cursor_seen(&self) -> Point {
        self.anchor
    }

    /// Déplacement absolu en mode distant (Windows : le curseur réel reste
    /// immobile, la position demandée moins la position réelle donne le
    /// déplacement). `cur` : position réelle du curseur au moment de
    /// l'événement, si elle est connue. Ce n'est pas forcément le point de
    /// recentrage : un jeu qui confine le curseur (`ClipCursor`) ou le
    /// replace lui-même le laisse ailleurs, et mesurer depuis le point de
    /// recentrage ajouterait cet écart à chaque déplacement.
    pub fn remote_abs_motion<H: Host>(&mut self, host: &mut H, cur: Option<Point>, pt: Point) {
        if let Some(cur) = cur {
            if cur != self.anchor && !self.moved_logged {
                self.moved_logged = true;
                log::debug!(
                    "curseur déplacé par une autre application ({:?} → {cur:?}) : déplacements mesurés depuis sa position réelle",
                    self.anchor
                );
            }
            self.anchor = cur;
        }
        let dx = pt.x - self.anchor.x;
        let dy = pt.y - self.anchor.y;
        if dx == 0 && dy == 0 {
            return;
        }
        if self.is_bogus(host, dx, dy) {
            log::debug!("déplacement aberrant ignoré ({dx}, {dy})");
            return;
        }
        self.remote_motion(host, dx, dy);
    }

    /// Déplacement relatif en mode distant.
    pub fn remote_motion<H: Host>(&mut self, host: &mut H, dx: i32, dy: i32) {
        if dx == 0 && dy == 0 {
            return;
        }
        self.user_input(host);
        if let Target::Remote(name) = self.input_target() {
            self.send_to(host, &name, Message::Motion { dx, dy });
        }
    }

    /// Juste après le recentrage, un événement émis avant celui-ci peut donner
    /// un déplacement d'environ la distance centre → bord : on l'ignore. La
    /// mesure se fait depuis le point de recentrage, où que soit le curseur :
    /// un curseur retenu près d'un bord par une autre application ne bloque
    /// donc aucun déplacement normal.
    fn is_bogus<H: Host>(&self, host: &H, dx: i32, dy: i32) -> bool {
        const ZONE: i32 = 10;
        let Some(a) = self.warped_to else { return false };
        let d = host.layout().nearest_display(a);
        -dx + ZONE > a.x - d.left || dx + ZONE > d.right - a.x || -dy + ZONE > a.y - d.top || dy + ZONE > d.bottom - a.y
    }

    pub fn button<H: Host>(&mut self, host: &mut H, button: MouseButton, down: bool) -> Decision {
        self.user_input(host);
        self.land(host, None);
        let i = button.index();
        let target = if down {
            let t = self.button_targets[i].clone().unwrap_or_else(|| self.input_target());
            self.button_targets[i] = Some(t.clone());
            t
        } else {
            self.button_targets[i].take().unwrap_or_else(|| self.input_target())
        };
        match target {
            Target::Local => Decision::Pass,
            Target::Remote(name) => {
                self.send_to(host, &name, Message::Button { button, down });
                Decision::Swallow
            }
            Target::Consumed => Decision::Swallow,
        }
    }

    pub fn wheel<H: Host>(&mut self, host: &mut H, dx: i32, dy: i32) -> Decision {
        self.user_input(host);
        self.land(host, None);
        match self.input_target() {
            Target::Remote(name) => {
                self.send_to(host, &name, Message::Wheel { dx, dy });
                Decision::Swallow
            }
            Target::Consumed => Decision::Swallow,
            Target::Local => Decision::Pass,
        }
    }

    // ------------------------------------------------------------------
    // Clavier
    // ------------------------------------------------------------------

    pub fn key<H: Host>(&mut self, host: &mut H, code: u32, down: bool) -> Decision {
        self.user_input(host);
        let decision = if down {
            self.pressed.insert(code);
            let (target, repeat) = match self.key_targets.get(&code) {
                Some(t) => (t.clone(), true),
                None => {
                    let t = if !keymap::is_modifier(code) && capture::is_waiting() {
                        // Saisie d'un raccourci par la fenêtre de réglages.
                        capture::finish(Hotkey::from_pressed(code, &self.pressed).to_string());
                        Target::Consumed
                    } else {
                        self.new_key_target(host, code)
                    };
                    self.key_targets.insert(code, t.clone());
                    (t, false)
                }
            };
            self.dispatch_key(host, target, code, true, repeat)
        } else {
            let target = self.key_targets.remove(&code).unwrap_or_else(|| self.key_input_target(code));
            self.dispatch_key(host, target, code, false, false)
        };
        if !down {
            self.pressed.remove(&code);
        }
        decision
    }

    fn key_input_target(&self, code: u32) -> Target {
        if keymap::is_media(code) {
            match self.opts.media_keys {
                MediaKeys::Primary => return Target::Local,
                MediaKeys::Secondary => {
                    // La pilotée en cours, sinon la dernière utilisée.
                    let name = self.active_client().map(str::to_string).or_else(|| self.default_client());
                    if let Some(name) = name.filter(|n| self.id_of(n).is_some()) {
                        return Target::Remote(name);
                    }
                }
                _ => {}
            }
        }
        self.input_target()
    }

    fn new_key_target<H: Host>(&mut self, host: &mut H, code: u32) -> Target {
        let matches = |hk: &Option<Hotkey>| hk.as_ref().is_some_and(|hk| hk.matches(code, &self.pressed));
        if self.is_remote() && matches(&self.opts.return_hotkey) {
            log::info!("raccourci : retour sur la machine principale");
            self.return_home(host);
            return Target::Consumed;
        }
        if !self.is_remote() && matches(&self.opts.switch_hotkey) && self.is_connected() {
            log::info!("raccourci : passage sur une pilotée");
            self.switch_to(host, Destination::LastClient, Landing::default());
            return Target::Consumed;
        }
        if matches(&self.opts.next_hotkey) && self.is_connected() {
            log::info!("raccourci : machine suivante");
            self.switch_to(host, Destination::Next, Landing::default());
            return Target::Consumed;
        }
        let direct = self
            .opts
            .layout
            .iter()
            .find(|p| matches(&p.hotkey) && self.id_of(&p.name).is_some())
            .map(|p| p.name.clone());
        if let Some(name) = direct {
            log::info!("raccourci : passage sur {name:?}");
            self.switch_to(host, Destination::Client(name), Landing::default());
            return Target::Consumed;
        }
        if matches(&self.opts.lock_hotkey) {
            let locked = self.toggle_lock();
            log::info!("curseur {}", if locked { "verrouillé" } else { "déverrouillé" });
            return Target::Consumed;
        }
        self.key_input_target(code)
    }

    fn dispatch_key<H: Host>(&mut self, host: &mut H, target: Target, code: u32, down: bool, repeat: bool) -> Decision {
        match target {
            Target::Local => Decision::Pass,
            Target::Remote(name) => {
                self.send_to(host, &name, Message::Key { code, down, repeat });
                Decision::Swallow
            }
            Target::Consumed => Decision::Swallow,
        }
    }

    // ------------------------------------------------------------------
    // Événements des pilotées
    // ------------------------------------------------------------------

    pub fn peer_event<H: Host>(&mut self, host: &mut H, ev: PeerEvent) {
        match ev {
            PeerEvent::Connected { id, name } => {
                // Reconnexion : la nouvelle connexion remplace l'ancienne.
                self.clients.retain(|(_, n)| n != &name);
                self.clients.push((id, name.clone()));
                self.place(host, &name);
                if self.active_client() == Some(name.as_str()) {
                    // Reconnexion pendant le pilotage : la pilotée (peut-être
                    // redémarrée) reprend le curseur là où il est.
                    log::info!("reconnexion : reprise du pilotage de {name:?}");
                    self.grace_until = None;
                    host.send(id, Message::Jump { exits: self.client_exits(&name), landing: Landing::default() });
                } else {
                    self.refresh_exits(host);
                }
            }
            PeerEvent::Disconnected { id } => {
                // Connexion déjà remplacée par une plus récente : rien à faire.
                let Some(name) = self.name_of(id) else { return };
                self.clients.retain(|(i, _)| *i != id);
                // Les relâchements des touches envoyées là-bas n'ont plus de
                // destination : on les supprime (le système local n'a jamais vu
                // l'appui correspondant).
                let lost = Target::Remote(name.clone());
                for t in self.key_targets.values_mut().chain(self.button_targets.iter_mut().flatten()) {
                    if *t == lost {
                        *t = Target::Consumed;
                    }
                }
                if self.active_client() == Some(name.as_str()) {
                    log::info!("connexion perdue avec {name:?} pendant le pilotage : attente d'une reconnexion");
                    self.grace_until = Some(Instant::now() + RECONNECT_GRACE);
                } else {
                    self.refresh_exits(host);
                }
            }
            PeerEvent::GraceOver => {
                let expired = self.grace_until.is_some_and(|t| Instant::now() >= t);
                if let (true, Some(name)) = (expired, self.active_client().map(str::to_string)) {
                    if self.id_of(&name).is_none() {
                        log::info!("{name:?} ne revient pas : retour du curseur sur la machine principale");
                        let p = self.exit_point;
                        self.force_local(host, p);
                    }
                }
            }
            PeerEvent::Switch { to, landing } => self.switch_to(host, to, landing),
            PeerEvent::LeftAt { id, at } => self.left_at(host, id, at),
            PeerEvent::Located { ticket, at } => {
                if self.arrival.as_ref().is_some_and(|a| a.is_for(ticket)) {
                    self.land(host, at);
                }
            }
            PeerEvent::UserActive { from } => {
                self.keep_active(host);
                self.notify_clients(host, Some(from));
            }
            PeerEvent::ProgramActive => self.program_active(host),
            PeerEvent::Leave { id, edge, ratio } => {
                let Some(name) = self.name_of(id).filter(|n| self.active_client() == Some(n.as_str())) else { return };
                let from = Machine::Client(name.clone());
                match self.neighbor(&from, edge).filter(|_| !self.locked) {
                    Some(Machine::Primary) => {
                        let pos = host.layout().point_on_edge(edge.opposite(), ratio, 1);
                        log::debug!("retour sur la machine principale en {pos:?}");
                        self.force_local(host, pos);
                    }
                    Some(Machine::Client(next)) => {
                        log::debug!("passage de {name:?} à {next:?}");
                        let exits = self.client_exits(&next);
                        self.hand_over(host, &next, Message::Enter { edge: edge.opposite(), ratio, exits });
                    }
                    // Verrouillé, ou voisine partie entre-temps : le curseur
                    // revient sur la pilotée.
                    None => {
                        let exits = self.client_exits(&name);
                        host.send(id, Message::Enter { edge, ratio, exits });
                    }
                }
            }
        }
    }

    /// Remise à zéro complète (verrouillage de session, mise en veille…) :
    /// tout est relâché de l'autre côté et le curseur revient ici.
    pub fn reset<H: Host>(&mut self, host: &mut H) {
        if let Some(name) = self.active_client().map(str::to_string) {
            self.send_to(host, &name, Message::ReleaseAll);
        }
        self.key_targets.clear();
        self.button_targets = Default::default();
        self.pressed.clear();
        self.arrival = None;
        if self.is_remote() {
            let p = self.exit_point;
            self.go_local(host, p);
        }
    }

    /// Pilotée visée par "aller sur la pilotée" : la dernière utilisée si
    /// elle est connectée, sinon la première de la grille.
    fn default_client(&self) -> Option<String> {
        self.last_client
            .clone()
            .filter(|n| self.id_of(n).is_some())
            .or_else(|| self.connected_in_order().into_iter().next())
    }

    /// Raccourci ou commande `baskul switch` : le clavier et la souris passent
    /// sur la machine demandée.
    pub fn switch_to<H: Host>(&mut self, host: &mut H, to: Destination, landing: Landing) {
        let target = match to {
            Destination::Primary => Machine::Primary,
            Destination::Client(name) => Machine::Client(name),
            Destination::LastClient => match self.default_client() {
                Some(n) => Machine::Client(n),
                None => return log::warn!("aucune pilotée connectée"),
            },
            Destination::Next => {
                let mut order = vec![Machine::Primary];
                order.extend(self.connected_in_order().into_iter().map(Machine::Client));
                let current = match self.active_client() {
                    Some(n) => Machine::Client(n.to_string()),
                    None => Machine::Primary,
                };
                let i = order.iter().position(|m| *m == current).map_or(0, |i| i + 1);
                order[i % order.len()].clone()
            }
        };
        match target {
            Machine::Primary => self.switch_to_primary(host, &landing),
            Machine::Client(name) => self.switch_to_client(host, &name, landing),
        }
    }

    fn switch_to_primary<H: Host>(&mut self, host: &mut H, landing: &Landing) {
        let at = landing.at.as_ref().map(|spot| host.layout().locate(spot, |id| host.find_display(id)));
        if self.is_remote() {
            log::info!("retour sur la machine principale");
            self.come_back(host, at, landing.bubble);
        } else if let Some(p) = at {
            self.arrival = None;
            host.move_cursor(p);
        }
    }

    fn switch_to_client<H: Host>(&mut self, host: &mut H, name: &str, landing: Landing) {
        if self.id_of(name).is_none() {
            log::warn!("{name:?} n'est pas connectée");
            return;
        }
        let exits = self.client_exits(name);
        match self.active_client().map(str::to_string) {
            Some(active) if active == name => {
                if landing.at.is_some() {
                    let landing = Landing { bubble: false, ..landing };
                    self.send_to(host, name, Message::Jump { exits, landing });
                }
            }
            Some(previous) => {
                log::info!("passage sur {name:?}");
                // L'ancienne pilotée relâche tout et sait qu'elle n'est
                // plus pilotée.
                self.send_to(host, &previous, Message::ReleaseAll);
                let leaving = self.id_of(&previous);
                self.send_to(host, name, Message::Departure { machine: previous, at: None });
                self.hand_over(host, name, Message::Jump { exits, landing });
                self.leaving = leaving;
            }
            None => {
                log::info!("passage sur {name:?}");
                // Relevée avant `hide_cursor`, qui peut recentrer le curseur.
                let cur = host.cursor();
                let at = host.layout().spot_at(cur, |p| host.display_id(p));
                self.send_to(host, name, Message::Departure { machine: self.opts.name.clone(), at });
                self.go_remote(host, name, cur, Message::Jump { exits, landing });
            }
        }
    }

    /// Ramène le curseur là où il a quitté la machine principale.
    pub fn return_home<H: Host>(&mut self, host: &mut H) {
        if self.is_remote() {
            self.come_back(host, None, true);
        }
    }

    /// Retour décidé ici (raccourci, menu, commande) : la pilotée relâche tout
    /// et sait qu'elle n'est plus pilotée (son icône change).
    fn come_back<H: Host>(&mut self, host: &mut H, at: Option<Point>, bubble: bool) {
        let left = self.active_client().map(str::to_string);
        if let Some(name) = &left {
            self.send_to(host, name, Message::ReleaseAll);
        }
        let p = at.unwrap_or(self.exit_point);
        self.go_local(host, p);
        match left.filter(|_| at.is_none() && self.opts.has_arrival_command) {
            Some(name) => self.ask_where_to_land(host, name, bubble),
            None if bubble => host.arrived(p),
            None => {}
        }
    }

    /// Le clavier et la souris agissent déjà ici : seul le curseur bougera, si
    /// la commande répond.
    fn ask_where_to_land<H: Host>(&mut self, host: &mut H, left: String, bubble: bool) {
        self.leaving = self.id_of(&left);
        self.arrivals += 1;
        let (pending, lookup) = Pending::new(self.arrivals, left, bubble);
        if self.leaving.is_none() {
            pending.set_position(None);
        }
        self.arrival = Some(pending);
        host.locate(lookup);
    }

    /// La pilotée quittée donne la position de son curseur : elle sert à la
    /// commande de la machine d'arrivée, ici ou sur une autre pilotée.
    fn left_at<H: Host>(&mut self, host: &mut H, id: PeerId, at: Option<Spot>) {
        if self.leaving != Some(id) {
            return;
        }
        self.leaving = None;
        if let Some(name) = self.active_client().map(str::to_string) {
            self.send_to(host, &name, Message::LeftAt { at });
        } else if let Some(arrival) = &self.arrival {
            arrival.set_position(at);
        }
    }

    /// Fin de l'attente : le curseur va en `at`, ou reste où il est.
    fn land<H: Host>(&mut self, host: &mut H, at: Option<Spot>) {
        let Some(arrival) = self.arrival.take() else { return };
        let answer = at.and_then(|spot| host.layout().locate_exactly(&spot, |id| host.find_display(id)));
        let p = answer.map(|p| host.layout().moved(p, arrival.moved));
        log::debug!("point choisi par la commande d'arrivée : {p:?}");
        if let Some(p) = p {
            host.move_cursor(p);
        }
        if arrival.bubble && !(p.is_some() && self.opts.arrival_hides_bubble) {
            host.arrived(p.unwrap_or_else(|| host.cursor()));
        }
    }

    pub fn toggle_lock(&mut self) -> bool {
        self.locked = !self.locked;
        status::set_locked(self.locked);
        self.locked
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Retour sur cette machine (signalé par la bulle d'arrivée).
    fn force_local<H: Host>(&mut self, host: &mut H, pos: Point) {
        self.go_local(host, pos);
        host.arrived(pos);
    }

    fn go_local<H: Host>(&mut self, host: &mut H, pos: Point) {
        self.mode = Mode::Local;
        self.warped_to = None;
        self.grace_until = None;
        host.show_cursor(pos);
        status::set_active_peer(None);
    }
}

/// Surveillance des hooks pendant le pilotage (Windows). Tant qu'ils
/// reçoivent les événements, la souris ne déplace pas le curseur réel (les
/// événements sont supprimés) ; s'il s'éloigne tout seul, c'est qu'ils ne les
/// reçoivent plus. Une autre application peut toutefois le déplacer (un jeu
/// qui le replace en perdant la main) : il s'arrête alors à un endroit fixe,
/// et le hook l'y voit au déplacement suivant.
#[derive(Debug, Default)]
pub struct HookWatch {
    /// Dernière position suspecte : loin, sans que le hook l'y ait vu.
    last: Option<Point>,
    /// Nombre de fois où elle a changé.
    moves: u8,
}

impl HookWatch {
    /// Distance (|dx| + |dy|) au-delà de laquelle le curseur est "loin".
    const FAR: i32 = 200;
    /// Changements de position suspecte qui valent une panne des hooks.
    const MOVES: u8 = 2;

    pub const fn new() -> HookWatch {
        HookWatch { last: None, moves: 0 }
    }

    /// Vérification périodique. `left_at` : où le curseur a été laissé au
    /// départ ; `pos` : sa position réelle ; `seen` : la dernière position
    /// connue du hook (`PrimaryCore::cursor_seen`). Renvoie `true` si les
    /// hooks ne reçoivent plus les événements.
    pub fn hooks_lost(&mut self, left_at: Point, pos: Point, seen: Point) -> bool {
        let far = (pos.x - left_at.x).abs() + (pos.y - left_at.y).abs() > Self::FAR;
        if !far || pos == seen {
            *self = HookWatch::new();
            return false;
        }
        if self.last.replace(pos).is_some_and(|prev| prev != pos) {
            self.moves += 1;
        }
        self.moves >= Self::MOVES
    }
}

/// Le dernier signal d'activité date d'au moins `ACTIVITY_INTERVAL`.
fn due(last: Option<Instant>) -> bool {
    last.is_none_or(|t| t.elapsed() >= ACTIVITY_INTERVAL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::*;
    use crate::protocol::Spot;

    const ATELIER: PeerId = 1;
    const SALON: PeerId = 2;
    const RIGHT_DISPLAY: Rect = Rect::new(1920, 0, 4480, 1440);

    struct FakeHost {
        layout: Layout,
        cursor: Point,
        sent: Vec<(PeerId, Message)>,
        hidden_at: Option<Point>,
        shown_at: Option<Point>,
        /// Curseur déplacé sans changer de machine.
        moved_to: Option<Point>,
        /// Signaux d'activité envoyés aux pilotées, et donnés à cette machine.
        user_active_sent: Vec<PeerId>,
        kept_active: usize,
        woken: usize,
        saved: Option<Vec<MachineCfg>>,
        /// Retours signalés (bulle d'arrivée).
        arrivals: usize,
        departures: Vec<(PeerId, String, Option<Spot>)>,
        lookup: Option<Lookup>,
    }

    impl FakeHost {
        fn to(&self, id: PeerId) -> Vec<Message> {
            self.sent.iter().filter(|(i, _)| *i == id).map(|(_, m)| m.clone()).collect()
        }
        fn last(&self) -> Option<&Message> {
            self.sent.last().map(|(_, m)| m)
        }
    }

    impl Host for FakeHost {
        fn layout(&self) -> &Layout {
            &self.layout
        }
        fn cursor(&self) -> Point {
            self.cursor
        }
        fn find_display(&self, id: &str) -> Option<Rect> {
            (id == "droite").then_some(RIGHT_DISPLAY)
        }
        fn display_id(&self, _p: Point) -> Option<String> {
            Some("principal".into())
        }
        fn locate(&mut self, lookup: Lookup) {
            self.lookup = Some(lookup);
        }
        fn move_cursor(&mut self, pos: Point) {
            self.moved_to = Some(pos);
        }
        fn hide_cursor(&mut self, at: Point) {
            self.hidden_at = Some(at);
        }
        fn show_cursor(&mut self, pos: Point) {
            self.shown_at = Some(pos);
        }
        fn send(&mut self, to: PeerId, msg: Message) {
            match msg {
                Message::UserActive => self.user_active_sent.push(to),
                Message::Departure { machine, at } => self.departures.push((to, machine, at)),
                m => self.sent.push((to, m)),
            }
        }
        fn keep_active(&mut self) {
            self.kept_active += 1;
        }
        fn wake(&mut self) {
            self.woken += 1;
        }
        fn save_layout(&mut self, machines: Vec<MachineCfg>) {
            self.saved = Some(machines);
        }
        fn arrived(&mut self, _pos: Point) {
            self.arrivals += 1;
        }
    }

    fn jump(exits: Vec<Edge>) -> Message {
        Message::Jump { exits, landing: Landing::default() }
    }

    fn landing(x: f32, y: f32, display: Option<&str>, bubble: bool) -> Landing {
        Landing { at: Some(Spot { x, y, display: display.map(str::to_string) }), bubble }
    }

    fn placement(name: &str, x: i32, y: i32) -> Placement {
        Placement { name: name.into(), cell: (x, y), hotkey: None }
    }

    /// Une pilotée, "Atelier", à droite de la principale.
    fn setup() -> (PrimaryCore, FakeHost) {
        let mut core = PrimaryCore::new(PrimaryOptions {
            name: "Bureau".into(),
            edge_switching: true,
            new_client_side: Edge::Right,
            corner: 0,
            layout: vec![placement("Atelier", 1, 0)],
            switch_hotkey: Hotkey::parse("Shift+F12").unwrap(),
            return_hotkey: Hotkey::parse("Ctrl+Alt+Shift+B").unwrap(),
            next_hotkey: None,
            lock_hotkey: Hotkey::parse("ScrollLock").unwrap(),
            media_keys: MediaKeys::Cursor,
            mirror_activity: true,
            has_arrival_command: false,
            arrival_hides_bubble: false,
        });
        let mut host = FakeHost {
            layout: Layout::new(vec![Rect::new(0, 0, 1920, 1080)]),
            cursor: Point::new(700, 300),
            sent: vec![],
            hidden_at: None,
            shown_at: None,
            moved_to: None,
            user_active_sent: vec![],
            kept_active: 0,
            woken: 0,
            saved: None,
            arrivals: 0,
            departures: vec![],
            lookup: None,
        };
        core.peer_event(&mut host, PeerEvent::Connected { id: ATELIER, name: "Atelier".into() });
        host.sent.clear();
        (core, host)
    }

    /// Deux pilotées côte à côte : "Atelier" puis "Salon", à droite.
    fn setup_two() -> (PrimaryCore, FakeHost) {
        let (mut core, mut host) = setup();
        core.opts.layout.push(placement("Salon", 2, 0));
        core.peer_event(&mut host, PeerEvent::Connected { id: SALON, name: "Salon".into() });
        host.sent.clear();
        (core, host)
    }

    fn go_remote(core: &mut PrimaryCore, host: &mut FakeHost) {
        let d = core.local_motion(host, Point::new(1919, 540), Point::new(1925, 540));
        assert_eq!(d, Decision::Swallow);
        assert!(core.is_remote());
        core.on_warped(Point::new(960, 540));
    }

    fn expire_grace(core: &mut PrimaryCore) {
        core.grace_until = Some(Instant::now() - Duration::from_millis(1));
    }

    fn press(core: &mut PrimaryCore, host: &mut FakeHost, keys: &[u32]) -> Vec<Decision> {
        let mut d: Vec<Decision> = keys.iter().map(|k| core.key(host, *k, true)).collect();
        d.extend(keys.iter().rev().map(|k| core.key(host, *k, false)));
        d
    }

    const KEY_A: u32 = 0x070004;

    #[test]
    fn switch_and_return() {
        let (mut core, mut host) = setup();
        assert_eq!(core.local_motion(&mut host, Point::new(100, 100), Point::new(105, 100)), Decision::Pass);
        go_remote(&mut core, &mut host);
        assert!(
            matches!(&host.to(ATELIER)[0], Message::Enter { edge: Edge::Left, exits, .. } if *exits == [Edge::Left])
        );
        assert_eq!(host.hidden_at, Some(Point::new(1919, 540)));
        assert_eq!(core.active_client(), Some("Atelier"));

        let center = Some(Point::new(960, 540));
        core.remote_abs_motion(&mut host, center, Point::new(965, 538));
        assert_eq!(host.last(), Some(&Message::Motion { dx: 5, dy: -2 }));
        // Position réelle inconnue : mesuré depuis la dernière connue.
        core.remote_abs_motion(&mut host, None, Point::new(957, 541));
        assert_eq!(host.last(), Some(&Message::Motion { dx: -3, dy: 1 }));
        // Artefact du recentrage : ignoré.
        let n = host.sent.len();
        core.remote_abs_motion(&mut host, center, Point::new(1925, 540));
        assert_eq!(host.sent.len(), n);

        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.5 });
        assert!(!core.is_remote());
        let p = host.shown_at.unwrap();
        assert_eq!(p.x, 1918);
        assert!((p.y - 540).abs() <= 1);
    }

    /// Déplacements envoyés à "Atelier".
    fn motions(host: &FakeHost) -> Vec<(i32, i32)> {
        host.to(ATELIER)
            .iter()
            .filter_map(|m| if let Message::Motion { dx, dy } = m { Some((*dx, *dy)) } else { None })
            .collect()
    }

    /// Suite de déplacements de souris, toujours la même (petits pas, comme
    /// ceux d'une souris, dans toutes les directions).
    fn mouse_steps(n: usize) -> Vec<(i32, i32)> {
        let mut seed: u32 = 0x2545_f491;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 16) % 13) as i32 - 6
        };
        (0..n).map(|_| (next(), next())).filter(|d| *d != (0, 0)).collect()
    }

    /// Le système vu par le hook Windows : le curseur réel reste immobile
    /// (événements supprimés), la position demandée est `réelle + pas`.
    fn hook_event(core: &mut PrimaryCore, host: &mut FakeHost, real: Point, step: (i32, i32)) {
        core.remote_abs_motion(host, Some(real), Point::new(real.x + step.0, real.y + step.1));
    }

    /// Sans autre application qui touche au curseur, rien ne change : le
    /// déplacement reste "position demandée moins point de recentrage".
    #[test]
    fn remote_motion_is_unchanged_when_nothing_moves_the_cursor() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        let center = Point::new(960, 540);
        let steps = mouse_steps(500);
        for step in &steps {
            hook_event(&mut core, &mut host, center, *step);
        }
        assert_eq!(motions(&host), steps);
    }

    /// Un jeu qui confine le curseur l'empêche d'arriver au point de
    /// recentrage : le déplacement se mesure depuis sa position réelle, sans
    /// dérive (l'écart ne s'ajoute pas à chaque événement).
    #[test]
    fn no_drift_when_cursor_is_not_where_it_was_warped() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        // Recentrage demandé en (960, 540), curseur resté un pixel plus haut.
        let real = Point::new(960, 539);
        let steps = mouse_steps(500);
        for step in &steps {
            hook_event(&mut core, &mut host, real, *step);
        }
        assert_eq!(motions(&host), steps);
    }

    /// Un jeu qui replace le curseur à chaque image, à des endroits
    /// différents : chaque déplacement reste exact.
    #[test]
    fn no_drift_when_another_application_keeps_moving_the_cursor() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        let spots = [Point::new(960, 539), Point::new(959, 540), Point::new(700, 300), Point::new(960, 540)];
        let steps = mouse_steps(500);
        for (i, step) in steps.iter().enumerate() {
            hook_event(&mut core, &mut host, spots[(i / 7) % spots.len()], *step);
        }
        assert_eq!(motions(&host), steps);
    }

    /// Un événement qui échappe au hook déplace vraiment le curseur : il est
    /// perdu, mais les suivants restent exacts (pas d'écart qui s'installe).
    #[test]
    fn a_missed_event_does_not_shift_the_following_ones() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        let mut real = Point::new(960, 540);
        hook_event(&mut core, &mut host, real, (4, 0));
        // Événement non vu : le curseur réel bouge de (3, -5).
        real = Point::new(963, 535);
        hook_event(&mut core, &mut host, real, (2, 1));
        hook_event(&mut core, &mut host, real, (-1, 0));
        assert_eq!(motions(&host), [(4, 0), (2, 1), (-1, 0)]);
    }

    /// Curseur retenu tout près d'un bord par une autre application : les
    /// déplacements vers ce bord ne sont pas pris pour des artefacts.
    #[test]
    fn cursor_held_near_an_edge_still_moves_everywhere() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        let real = Point::new(3, 2);
        let steps = [(-5, 0), (0, -5), (-6, -6), (5, 5)];
        for step in steps {
            hook_event(&mut core, &mut host, real, step);
        }
        assert_eq!(motions(&host), steps);
    }

    /// L'artefact du recentrage reste filtré après le recentrage, et
    /// seulement après.
    #[test]
    fn warp_artifact_is_filtered_only_after_the_warp() {
        let (mut core, mut host) = setup();
        let d = core.local_motion(&mut host, Point::new(1919, 540), Point::new(1925, 540));
        assert_eq!(d, Decision::Swallow);
        host.sent.clear();
        // Avant le recentrage : le curseur est encore au bord.
        hook_event(&mut core, &mut host, Point::new(1919, 540), (7, 0));
        assert_eq!(motions(&host), [(7, 0)]);
        core.on_warped(Point::new(960, 540));
        // Événement émis au bord, traité après le recentrage : ignoré.
        core.remote_abs_motion(&mut host, Some(Point::new(960, 540)), Point::new(1926, 541));
        assert_eq!(motions(&host), [(7, 0)]);
        // De retour sur la principale puis sur la pilotée : filtre réarmé.
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.5 });
        go_remote(&mut core, &mut host);
        host.sent.clear();
        core.remote_abs_motion(&mut host, Some(Point::new(960, 540)), Point::new(1926, 541));
        assert_eq!(motions(&host), []);
    }

    /// Hooks en panne : la souris déplace le curseur réel, loin et sans que
    /// le hook le voie. Détecté dès que cela se répète.
    #[test]
    fn hook_watch_detects_a_cursor_that_keeps_moving_unseen() {
        let center = Point::new(960, 540);
        let mut w = HookWatch::default();
        assert!(!w.hooks_lost(center, Point::new(1300, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1400, 500), center));
        assert!(w.hooks_lost(center, Point::new(1500, 480), center));

        // Même avec des pauses entre les mouvements.
        let mut w = HookWatch::default();
        assert!(!w.hooks_lost(center, Point::new(1300, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1300, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1400, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1400, 540), center));
        assert!(w.hooks_lost(center, Point::new(1500, 540), center));
    }

    /// Un jeu replace le curseur loin du centre en perdant la main : ce
    /// n'est pas une panne des hooks, on reste sur la pilotée.
    #[test]
    fn hook_watch_accepts_a_cursor_moved_once_by_another_application() {
        let center = Point::new(1920, 540);
        let spot = Point::new(1922, 250);
        let mut w = HookWatch::default();
        // Souris immobile : le curseur reste là où le jeu l'a mis.
        for _ in 0..100 {
            assert!(!w.hooks_lost(center, spot, center));
        }
        // La souris bouge : le hook voit le curseur à cet endroit.
        for _ in 0..100 {
            assert!(!w.hooks_lost(center, spot, spot));
        }
        // Le jeu le replace encore une fois ailleurs : toujours toléré.
        assert!(!w.hooks_lost(center, Point::new(1920, 200), spot));
        assert!(!w.hooks_lost(center, Point::new(1920, 200), spot));
    }

    /// Près de l'endroit où il a été laissé, le curseur n'est jamais suspect
    /// et un passage par là remet la surveillance à zéro.
    #[test]
    fn hook_watch_ignores_a_cursor_that_stays_close() {
        let center = Point::new(960, 540);
        let mut w = HookWatch::default();
        for i in 0..50 {
            assert!(!w.hooks_lost(center, Point::new(960 + i, 540 - i), center));
        }
        assert!(!w.hooks_lost(center, Point::new(1300, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1400, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1000, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1300, 540), center));
        assert!(!w.hooks_lost(center, Point::new(1400, 540), center));
    }

    #[test]
    fn only_edges_with_a_connected_neighbor_switch() {
        let (mut core, mut host) = setup();
        // Rien à gauche de la principale.
        assert_eq!(core.local_motion(&mut host, Point::new(0, 540), Point::new(-5, 540)), Decision::Pass);
        // Pilotée déconnectée : le bord droit ne mène plus nulle part.
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        assert_eq!(core.local_motion(&mut host, Point::new(1919, 540), Point::new(1925, 540)), Decision::Pass);
        assert!(!core.is_connected());
    }

    #[test]
    fn no_switch_while_dragging() {
        let (mut core, mut host) = setup();
        assert_eq!(core.button(&mut host, MouseButton::Left, true), Decision::Pass);
        assert_eq!(core.local_motion(&mut host, Point::new(1919, 540), Point::new(1925, 540)), Decision::Pass);
        assert_eq!(core.button(&mut host, MouseButton::Left, false), Decision::Pass);
        go_remote(&mut core, &mut host);
    }

    #[test]
    fn key_release_follows_press() {
        let (mut core, mut host) = setup();
        let a = hid_from_name("A").unwrap();
        // Shift appuyé en local, puis passage sur la pilotée.
        assert_eq!(core.key(&mut host, HID_SHIFT_LEFT, true), Decision::Pass);
        go_remote(&mut core, &mut host);
        assert_eq!(core.key(&mut host, a, true), Decision::Swallow);
        assert_eq!(host.last(), Some(&Message::Key { code: a, down: true, repeat: false }));
        // Répétition automatique.
        assert_eq!(core.key(&mut host, a, true), Decision::Swallow);
        assert_eq!(host.last(), Some(&Message::Key { code: a, down: true, repeat: true }));
        // Le relâchement de Shift reste local.
        assert_eq!(core.key(&mut host, HID_SHIFT_LEFT, false), Decision::Pass);
        // Retour local alors que A est encore enfoncé : son relâchement va là-bas.
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.5 });
        assert_eq!(core.key(&mut host, a, false), Decision::Swallow);
        assert_eq!(host.last(), Some(&Message::Key { code: a, down: false, repeat: false }));
    }

    #[test]
    fn reset_brings_cursor_back_without_bubble() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        core.reset(&mut host);
        assert!(!core.is_remote());
        assert!(host.shown_at.is_some());
        assert_eq!(host.arrivals, 0);
    }

    #[test]
    fn return_hotkey() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        let b = hid_from_name("B").unwrap();
        for k in [HID_CONTROL_LEFT, HID_ALT_LEFT, HID_SHIFT_LEFT] {
            assert_eq!(core.key(&mut host, k, true), Decision::Swallow);
        }
        let n = host.sent.len();
        assert_eq!(core.key(&mut host, b, true), Decision::Swallow);
        assert!(!core.is_remote());
        // La touche du raccourci n'est pas transmise ; la pilotée est prévenue
        // qu'elle n'est plus pilotée.
        assert_eq!(host.sent[n..], [(ATELIER, Message::ReleaseAll)]);
        assert_eq!(host.shown_at, Some(Point::new(1919, 540)));
        assert_eq!(host.arrivals, 1);
        // Relâchements : B est consommée, les modificateurs vont là-bas.
        assert_eq!(core.key(&mut host, b, false), Decision::Swallow);
        assert_eq!(host.sent.len(), n + 1);
        assert_eq!(core.key(&mut host, HID_CONTROL_LEFT, false), Decision::Swallow);
        assert_eq!(host.last(), Some(&Message::Key { code: HID_CONTROL_LEFT, down: false, repeat: false }));
    }

    #[test]
    fn disconnect_returns_cursor_and_swallows_pending_releases() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        let a = hid_from_name("A").unwrap();
        core.key(&mut host, a, true);
        core.button(&mut host, MouseButton::Right, true);
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        // Délai pas encore écoulé : rien ne change.
        core.peer_event(&mut host, PeerEvent::GraceOver);
        assert!(core.is_remote());
        expire_grace(&mut core);
        core.peer_event(&mut host, PeerEvent::GraceOver);
        assert!(!core.is_remote());
        assert_eq!(core.key(&mut host, a, false), Decision::Swallow);
        assert_eq!(core.button(&mut host, MouseButton::Right, false), Decision::Swallow);
        // Ensuite tout redevient local.
        assert_eq!(core.key(&mut host, a, true), Decision::Pass);
    }

    #[test]
    fn short_disconnect_resumes_remote_control() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        // Pendant la coupure : le curseur reste là-bas, rien n'arrive ici.
        assert!(core.is_remote());
        let a = hid_from_name("A").unwrap();
        assert_eq!(core.key(&mut host, a, true), Decision::Swallow);
        assert_eq!(core.key(&mut host, a, false), Decision::Swallow);
        assert_eq!(core.button(&mut host, MouseButton::Left, true), Decision::Swallow);
        assert_eq!(core.button(&mut host, MouseButton::Left, false), Decision::Swallow);
        assert_eq!(core.wheel(&mut host, 0, 120), Decision::Swallow);
        assert!(host.sent.is_empty());
        // Reconnexion (nouvelle connexion) : la pilotée reprend le curseur.
        core.peer_event(&mut host, PeerEvent::Connected { id: 7, name: "Atelier".into() });
        assert!(core.is_remote());
        assert_eq!(host.sent, [(7, jump(vec![Edge::Left]))]);
        // Le délai de la coupure passée n'a plus d'effet.
        expire_grace(&mut core);
        core.grace_until = None;
        core.peer_event(&mut host, PeerEvent::GraceOver);
        assert!(core.is_remote());
        assert_eq!(core.key(&mut host, a, true), Decision::Swallow);
        assert_eq!(host.sent.last(), Some(&(7, Message::Key { code: a, down: true, repeat: false })));
    }

    #[test]
    fn replaced_connection_closing_late_is_ignored() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        // La pilotée se reconnecte avant que l'ancienne connexion soit fermée.
        core.peer_event(&mut host, PeerEvent::Connected { id: 7, name: "Atelier".into() });
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        assert!(core.is_connected() && core.is_remote());
        assert_eq!(core.key(&mut host, KEY_A, true), Decision::Swallow);
        assert_eq!(host.sent.last(), Some(&(7, Message::Key { code: KEY_A, down: true, repeat: false })));
    }

    #[test]
    fn return_hotkey_during_disconnect() {
        let (mut core, mut host) = setup();
        go_remote(&mut core, &mut host);
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        let b = hid_from_name("B").unwrap();
        press(&mut core, &mut host, &[HID_CONTROL_LEFT, HID_ALT_LEFT, HID_SHIFT_LEFT, b]);
        assert!(!core.is_remote());
        assert_eq!(host.shown_at, Some(Point::new(1919, 540)));
    }

    #[test]
    fn lock_prevents_switching() {
        let (mut core, mut host) = setup();
        assert_eq!(core.key(&mut host, HID_SCROLL_LOCK, true), Decision::Swallow);
        assert_eq!(core.key(&mut host, HID_SCROLL_LOCK, false), Decision::Swallow);
        assert_eq!(core.local_motion(&mut host, Point::new(1919, 540), Point::new(1925, 540)), Decision::Pass);
        core.key(&mut host, HID_SCROLL_LOCK, true);
        core.key(&mut host, HID_SCROLL_LOCK, false);
        go_remote(&mut core, &mut host);
        // Verrouillé pendant le pilotage : un "Leave" renvoie le curseur là-bas.
        core.key(&mut host, HID_SCROLL_LOCK, true);
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.3 });
        assert!(core.is_remote());
        assert_eq!(host.last(), Some(&Message::Enter { edge: Edge::Left, ratio: 0.3, exits: vec![Edge::Left] }));
    }

    #[test]
    fn switch_hotkey_jumps_and_returns_in_place() {
        let (mut core, mut host) = setup();
        let f12 = hid_from_name("F12").unwrap();
        let d = press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        // Maj reste locale (appui et relâchement), F12 est consommée.
        assert_eq!(d, [Decision::Pass, Decision::Swallow, Decision::Swallow, Decision::Pass]);
        assert!(core.is_remote());
        assert_eq!(host.to(ATELIER), [jump(vec![Edge::Left])]);
        assert_eq!(host.hidden_at, Some(Point::new(700, 300)));
        core.on_warped(Point::new(960, 540));

        // Retour : le curseur réapparaît là où il était.
        let b = hid_from_name("B").unwrap();
        press(&mut core, &mut host, &[HID_CONTROL_LEFT, HID_ALT_LEFT, HID_SHIFT_LEFT, b]);
        assert!(!core.is_remote());
        assert_eq!(host.shown_at, Some(Point::new(700, 300)));
    }

    #[test]
    fn hotkey_capture_for_settings() {
        let (mut core, mut host) = setup();
        capture::set_supported(true);
        assert!(capture::start());
        // Shift+F12 est relevée au lieu de faire basculer, et n'arrive pas
        // aux applications.
        let f12 = hid_from_name("F12").unwrap();
        let d = press(&mut core, &mut host, &[HID_SHIFT_RIGHT, f12]);
        assert_eq!(d, [Decision::Pass, Decision::Swallow, Decision::Swallow, Decision::Pass]);
        assert!(!core.is_remote());
        assert_eq!(capture::poll(), capture::State::Done("Shift+F12".into()));
        // Ensuite, le raccourci fonctionne de nouveau.
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert!(core.is_remote());
    }

    #[test]
    fn same_hotkey_toggles() {
        let (mut core, mut host) = setup();
        core.opts.return_hotkey = core.opts.switch_hotkey.clone();
        let f12 = hid_from_name("F12").unwrap();
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert!(core.is_remote());
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert!(!core.is_remote());
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert!(core.is_remote());
    }

    #[test]
    fn switch_hotkey_passes_through_when_disconnected() {
        let (mut core, mut host) = setup();
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        let f12 = hid_from_name("F12").unwrap();
        let d = press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert_eq!(d, [Decision::Pass; 4]);
        assert!(!core.is_remote());
        assert!(host.sent.is_empty());
    }

    #[test]
    fn edge_switching_disabled() {
        let (mut core, mut host) = setup();
        core.opts.edge_switching = false;
        assert_eq!(core.local_motion(&mut host, Point::new(1919, 540), Point::new(1925, 540)), Decision::Pass);
        assert!(!core.is_remote());
        // Le raccourci fonctionne, sans bord de sortie pour la pilotée.
        let f12 = hid_from_name("F12").unwrap();
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, f12]);
        assert!(core.is_remote());
        assert_eq!(host.to(ATELIER), [jump(vec![])]);
    }

    #[test]
    fn media_keys_on_secondary_even_when_local() {
        let (mut core, mut host) = setup();
        core.opts.media_keys = MediaKeys::Secondary;
        assert!(!core.is_remote());
        assert_eq!(core.key(&mut host, HID_VOLUME_UP, true), Decision::Swallow);
        assert_eq!(host.sent.last(), Some(&(ATELIER, Message::Key { code: HID_VOLUME_UP, down: true, repeat: false })));
        assert_eq!(core.key(&mut host, HID_VOLUME_UP, false), Decision::Swallow);
        // Les autres touches restent locales.
        assert_eq!(core.key(&mut host, hid_from_name("A").unwrap(), true), Decision::Pass);
        // Sans connexion, elles agissent ici.
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        assert_eq!(core.key(&mut host, HID_VOLUME_DOWN, true), Decision::Pass);
    }

    #[test]
    fn media_keys_local_option() {
        let (mut core, mut host) = setup();
        core.opts.media_keys = MediaKeys::Primary;
        go_remote(&mut core, &mut host);
        assert_eq!(core.key(&mut host, HID_VOLUME_UP, true), Decision::Pass);
        assert_eq!(core.key(&mut host, HID_VOLUME_UP, false), Decision::Pass);
        assert_eq!(core.wheel(&mut host, 0, 120), Decision::Swallow);
        assert_eq!(host.last(), Some(&Message::Wheel { dx: 0, dy: 120 }));
    }

    #[test]
    fn switch_command_both_ways() {
        let (mut core, mut host) = setup();
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        assert!(core.is_remote());
        assert_eq!(host.to(ATELIER), vec![jump(vec![Edge::Left])]);
        assert_eq!(host.hidden_at, Some(Point::new(700, 300)));
        // Déjà là-bas : rien de plus.
        core.switch_to(&mut host, Destination::Client("Atelier".into()), Landing::default());
        assert_eq!(host.sent.len(), 1);
        // Retour : la pilotée relâche tout, le curseur revient où il était.
        core.switch_to(&mut host, Destination::Primary, Landing::default());
        assert!(!core.is_remote());
        assert_eq!(host.to(ATELIER)[1], Message::ReleaseAll);
        assert_eq!(host.shown_at, Some(Point::new(700, 300)));
    }

    #[test]
    fn switch_command_needs_a_connected_machine() {
        let (mut core, mut host) = setup();
        core.switch_to(&mut host, Destination::Client("Inconnue".into()), Landing::default());
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        assert!(!core.is_remote());
        assert!(host.sent.is_empty());
    }

    #[test]
    fn new_machines_are_placed_and_saved() {
        let (mut core, mut host) = setup();
        core.peer_event(&mut host, PeerEvent::Connected { id: SALON, name: "Salon".into() });
        // À droite c'est pris : de l'autre côté.
        assert_eq!(core.cell_of(&Machine::Client("Salon".into())), Some((-1, 0)));
        let saved = host.saved.clone().unwrap();
        assert_eq!(
            saved.iter().map(|m| (m.name.as_str(), m.x, m.y)).collect::<Vec<_>>(),
            [("Atelier", 1, 0), ("Salon", -1, 0)]
        );
        // On y va par le bord gauche.
        assert_eq!(core.local_motion(&mut host, Point::new(0, 540), Point::new(-5, 540)), Decision::Swallow);
        assert_eq!(core.active_client(), Some("Salon"));
        // Déjà placée : rien n'est réenregistré.
        host.saved = None;
        core.peer_event(&mut host, PeerEvent::Connected { id: 9, name: "Salon".into() });
        assert!(host.saved.is_none());
    }

    #[test]
    fn edges_lead_from_one_piloted_machine_to_the_next() {
        let (mut core, mut host) = setup_two();
        go_remote(&mut core, &mut host);
        // Atelier a une voisine de chaque côté.
        assert!(matches!(&host.to(ATELIER)[0], Message::Enter { exits, .. } if *exits == [Edge::Left, Edge::Right]));
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Right, ratio: 0.4 });
        assert_eq!(core.active_client(), Some("Salon"));
        assert_eq!(host.to(SALON), [Message::Enter { edge: Edge::Left, ratio: 0.4, exits: vec![Edge::Left] }]);
        // Le clavier suit.
        core.key(&mut host, KEY_A, true);
        assert_eq!(host.sent.last(), Some(&(SALON, Message::Key { code: KEY_A, down: true, repeat: false })));
        // Retour vers Atelier, puis vers la principale.
        core.peer_event(&mut host, PeerEvent::Leave { id: SALON, edge: Edge::Left, ratio: 0.6 });
        assert_eq!(core.active_client(), Some("Atelier"));
        assert!(matches!(host.to(ATELIER).last(), Some(Message::Enter { edge: Edge::Right, .. })));
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.5 });
        assert!(!core.is_remote());
        // Un "Leave" d'une pilotée qui n'est pas en cours est ignoré.
        core.peer_event(&mut host, PeerEvent::Leave { id: SALON, edge: Edge::Left, ratio: 0.5 });
        assert!(!core.is_remote());
    }

    #[test]
    fn exits_follow_connections() {
        let (mut core, mut host) = setup_two();
        go_remote(&mut core, &mut host);
        host.sent.clear();
        core.peer_event(&mut host, PeerEvent::Disconnected { id: SALON });
        assert_eq!(host.to(ATELIER), [Message::Exits { exits: vec![Edge::Left] }]);
        core.peer_event(&mut host, PeerEvent::Connected { id: 8, name: "Salon".into() });
        assert_eq!(host.to(ATELIER)[1], Message::Exits { exits: vec![Edge::Left, Edge::Right] });
    }

    #[test]
    fn next_machine_cycles_through_connected_ones() {
        let (mut core, mut host) = setup_two();
        let next = |core: &mut PrimaryCore, host: &mut FakeHost| {
            core.switch_to(host, Destination::Next, Landing::default());
            core.active_client().map(str::to_string)
        };
        assert_eq!(next(&mut core, &mut host).as_deref(), Some("Atelier"));
        assert_eq!(next(&mut core, &mut host).as_deref(), Some("Salon"));
        // En passant d'une pilotée à l'autre, la précédente relâche tout.
        assert!(host.to(ATELIER).contains(&Message::ReleaseAll));
        assert_eq!(host.to(SALON), [jump(vec![Edge::Left])]);
        assert_eq!(next(&mut core, &mut host), None);
        assert_eq!(host.shown_at, Some(Point::new(700, 300)));
    }

    #[test]
    fn hotkeys_for_one_machine_and_for_the_next() {
        let (mut core, mut host) = setup_two();
        core.opts.layout[1].hotkey = Hotkey::parse("Ctrl+Alt+2").unwrap();
        core.opts.next_hotkey = Hotkey::parse("Ctrl+Alt+N").unwrap();
        let two = hid_from_name("2").unwrap();
        press(&mut core, &mut host, &[HID_CONTROL_LEFT, HID_ALT_LEFT, two]);
        assert_eq!(core.active_client(), Some("Salon"));
        let n = hid_from_name("N").unwrap();
        press(&mut core, &mut host, &[HID_CONTROL_LEFT, HID_ALT_LEFT, n]);
        assert_eq!(core.active_client(), None);
        // "Aller sur la pilotée" : la dernière utilisée.
        press(&mut core, &mut host, &[HID_SHIFT_LEFT, hid_from_name("F12").unwrap()]);
        assert_eq!(core.active_client(), Some("Salon"));
    }

    /// De retour d'Atelier par raccourci, la commande d'arrivée réglée ici.
    fn returning() -> (PrimaryCore, FakeHost, u64) {
        let (mut core, mut host) = setup();
        core.opts.has_arrival_command = true;
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.return_home(&mut host);
        let ticket = host.lookup.as_ref().unwrap().ticket;
        (core, host, ticket)
    }

    fn spot(x: f32, y: f32, display: Option<&str>) -> Option<Spot> {
        landing(x, y, display, true).at
    }

    #[test]
    fn left_position_is_announced_before_the_cursor_is_centered() {
        let (mut core, mut host) = setup_two();
        core.switch_to(&mut host, Destination::Client("Atelier".into()), Landing::default());
        let at = spot(700.5 / 1920.0, 300.5 / 1080.0, Some("principal"));
        assert_eq!(host.departures, [(ATELIER, "Bureau".to_string(), at)]);
        // D'une pilotée à l'autre, la position suit quand la première la donne.
        core.switch_to(&mut host, Destination::Client("Salon".into()), Landing::default());
        assert_eq!(host.departures[1], (SALON, "Atelier".to_string(), None));
        let at = spot(0.1, 0.2, None);
        core.peer_event(&mut host, PeerEvent::LeftAt { id: ATELIER, at: at.clone() });
        assert_eq!(host.to(SALON), [jump(vec![Edge::Left]), Message::LeftAt { at: at.clone() }]);
        core.peer_event(&mut host, PeerEvent::LeftAt { id: ATELIER, at });
        assert_eq!(host.to(SALON).len(), 2);
    }

    #[test]
    fn crossing_an_edge_announces_nothing() {
        let (mut core, mut host) = setup_two();
        core.opts.has_arrival_command = true;
        go_remote(&mut core, &mut host);
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Right, ratio: 0.4 });
        core.peer_event(&mut host, PeerEvent::Leave { id: SALON, edge: Edge::Left, ratio: 0.4 });
        core.peer_event(&mut host, PeerEvent::Leave { id: ATELIER, edge: Edge::Left, ratio: 0.4 });
        assert!(!core.is_remote());
        assert!(host.departures.is_empty() && host.lookup.is_none());
    }

    #[test]
    fn command_moves_the_cursor_after_the_return() {
        let (mut core, mut host, ticket) = returning();
        // Aussitôt de retour, à la dernière position ; la bulle attend.
        assert!(!core.is_remote());
        assert_eq!((host.shown_at, host.moved_to, host.arrivals), (Some(Point::new(700, 300)), None, 0));
        assert_eq!(core.key(&mut host, KEY_A, true), Decision::Pass);
        core.local_motion(&mut host, Point::new(700, 300), Point::new(710, 295));
        core.peer_event(&mut host, PeerEvent::Located { ticket, at: spot(0.5, 0.5, None) });
        assert_eq!((host.moved_to, host.arrivals), (Some(Point::new(970, 535)), 1));
        host.moved_to = None;
        core.peer_event(&mut host, PeerEvent::Located { ticket, at: spot(0.0, 0.0, None) });
        assert_eq!((host.moved_to, host.arrivals), (None, 1));
    }

    #[test]
    fn return_keeps_the_last_position_without_an_answer() {
        for at in [None, spot(0.5, 0.5, Some("débranché"))] {
            let (mut core, mut host, ticket) = returning();
            core.peer_event(&mut host, PeerEvent::Located { ticket, at });
            assert_eq!((host.moved_to, host.arrivals), (None, 1));
        }
    }

    #[test]
    fn bubble_may_be_hidden_when_the_command_answers() {
        let answers = [(spot(0.5, 0.5, None), 0), (None, 1), (spot(0.5, 0.5, Some("débranché")), 1)];
        for (at, bubbles) in answers {
            let (mut core, mut host, ticket) = returning();
            core.opts.arrival_hides_bubble = true;
            core.peer_event(&mut host, PeerEvent::Located { ticket, at });
            assert_eq!(host.arrivals, bubbles);
        }
        // Un clic met fin à l'attente : le curseur est à sa dernière position.
        let (mut core, mut host, _) = returning();
        core.opts.arrival_hides_bubble = true;
        core.button(&mut host, MouseButton::Left, true);
        assert_eq!(host.arrivals, 1);
    }

    #[test]
    fn click_or_new_switch_forgets_the_answer() {
        let actions: [fn(&mut PrimaryCore, &mut FakeHost); 4] = [
            |core, host| assert_eq!(core.button(host, MouseButton::Left, true), Decision::Pass),
            |core, host| assert_eq!(core.wheel(host, 0, 120), Decision::Pass),
            |core, host| core.switch_to(host, Destination::LastClient, Landing::default()),
            |core, host| core.reset(host),
        ];
        for action in actions {
            let (mut core, mut host, ticket) = returning();
            action(&mut core, &mut host);
            core.peer_event(&mut host, PeerEvent::Located { ticket, at: spot(0.5, 0.5, None) });
            assert_eq!(host.moved_to, None);
        }
    }

    #[test]
    fn command_only_runs_on_a_free_return() {
        let (mut core, mut host) = setup();
        core.opts.has_arrival_command = true;
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.switch_to(&mut host, Destination::Primary, landing(0.5, 0.5, None, true));
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.reset(&mut host);
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.peer_event(&mut host, PeerEvent::Disconnected { id: ATELIER });
        expire_grace(&mut core);
        core.peer_event(&mut host, PeerEvent::GraceOver);
        assert!(!core.is_remote());
        assert!(host.lookup.is_none());
    }

    #[test]
    fn switch_lands_on_a_spot_of_the_primary() {
        let (mut core, mut host) = setup();
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.switch_to(&mut host, Destination::Primary, landing(0.5, 0.25, Some("droite"), false));
        assert_eq!(host.shown_at, Some(Point::new(3200, 360)));
        assert_eq!(host.arrivals, 0);
        // Écran inconnu : l'écran principal.
        core.switch_to(&mut host, Destination::LastClient, Landing::default());
        core.switch_to(&mut host, Destination::Primary, landing(1.0, 0.0, Some("débranché"), true));
        assert_eq!(host.shown_at, Some(Point::new(1919, 0)));
        assert_eq!(host.arrivals, 1);
    }

    #[test]
    fn spot_of_the_active_machine_only_moves_the_cursor() {
        let (mut core, mut host) = setup();
        core.switch_to(&mut host, Destination::Primary, landing(0.5, 0.5, None, true));
        assert_eq!(host.moved_to, Some(Point::new(960, 540)));
        assert_eq!((host.shown_at, host.arrivals), (None, 0));

        core.switch_to(&mut host, Destination::Client("Atelier".into()), Landing::default());
        core.switch_to(&mut host, Destination::Client("Atelier".into()), landing(0.1, 0.2, None, true));
        assert_eq!(
            host.to(ATELIER),
            [
                jump(vec![Edge::Left]),
                Message::Jump { exits: vec![Edge::Left], landing: landing(0.1, 0.2, None, false) }
            ]
        );
    }

    #[test]
    fn activity_is_mirrored_on_machines_without_input() {
        let (mut core, mut host) = setup_two();
        // Ici : les pilotées sont prévenues, une fois par intervalle.
        core.key(&mut host, KEY_A, true);
        core.key(&mut host, KEY_A, false);
        core.local_motion(&mut host, Point::new(100, 100), Point::new(101, 100));
        assert_eq!((host.user_active_sent.clone(), host.kept_active), (vec![ATELIER, SALON], 0));
        // Sur Atelier : cette machine et Salon ne voient plus rien passer.
        go_remote(&mut core, &mut host);
        core.peer_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.local_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.remote_motion(&mut host, 3, 0);
        core.button(&mut host, MouseButton::Left, true);
        assert_eq!((&host.user_active_sent[2..], host.kept_active), (&[SALON][..], 1));
        // Le déplacement nul de `keep_active` ne compte pas.
        core.local_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.remote_motion(&mut host, 0, 0);
        assert_eq!(host.kept_active, 1);
        // Activité sur Salon (son propre clavier) : cette machine et Atelier.
        core.peer_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.peer_event(&mut host, PeerEvent::UserActive { from: SALON });
        assert_eq!((host.user_active_sent.last(), host.kept_active), (Some(&ATELIER), 2));
    }

    #[test]
    fn activity_after_an_absence_wakes_this_machine() {
        let (mut core, mut host) = setup();
        // Entrée locale juste avant : la machine est éveillée.
        core.key(&mut host, KEY_A, true);
        core.key(&mut host, KEY_A, false);
        core.peer_event(&mut host, PeerEvent::UserActive { from: ATELIER });
        assert_eq!((host.kept_active, host.woken), (0, 0));
        core.local_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.peer_event(&mut host, PeerEvent::UserActive { from: ATELIER });
        assert_eq!((host.kept_active, host.woken), (1, 0));
        // Longue absence : l'économiseur d'écran a pu démarrer.
        core.local_active_at = Some(Instant::now() - WAKE_AFTER);
        core.peer_event(&mut host, PeerEvent::UserActive { from: ATELIER });
        assert_eq!((host.kept_active, host.woken), (1, 1));
        go_remote(&mut core, &mut host);
        core.local_active_at = Some(Instant::now() - WAKE_AFTER);
        core.remote_motion(&mut host, 3, 0);
        assert_eq!((host.kept_active, host.woken), (1, 2));
    }

    #[test]
    fn gamepad_counts_as_activity_for_every_client() {
        let (mut core, mut host) = setup_two();
        go_remote(&mut core, &mut host);
        core.peer_active_at = None;
        host.user_active_sent.clear();
        core.gamepad_input(&mut host);
        assert_eq!(host.user_active_sent, [ATELIER, SALON]);
        assert_eq!((host.kept_active, host.woken), (0, 0));
        // Une fois par intervalle, comme le clavier et la souris.
        core.gamepad_input(&mut host);
        assert_eq!(host.user_active_sent.len(), 2);
    }

    #[test]
    fn a_program_counts_as_activity_for_every_machine() {
        let (mut core, mut host) = setup_two();
        core.local_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.peer_event(&mut host, PeerEvent::ProgramActive);
        assert_eq!(host.user_active_sent, [ATELIER, SALON]);
        assert_eq!((host.kept_active, host.woken), (1, 0));
        core.peer_event(&mut host, PeerEvent::ProgramActive);
        assert_eq!((host.user_active_sent.len(), host.kept_active), (2, 1));
        // Sans activité partagée ici, les pilotées sont quand même prévenues.
        core.opts.mirror_activity = false;
        core.local_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.peer_active_at = Some(Instant::now() - ACTIVITY_INTERVAL);
        core.peer_event(&mut host, PeerEvent::ProgramActive);
        assert_eq!((host.user_active_sent.len(), host.kept_active), (4, 1));
    }

    #[test]
    fn activity_mirroring_can_be_turned_off() {
        let (mut core, mut host) = setup();
        core.opts.mirror_activity = false;
        go_remote(&mut core, &mut host);
        core.remote_motion(&mut host, 3, 0);
        core.peer_event(&mut host, PeerEvent::UserActive { from: ATELIER });
        assert_eq!(host.kept_active, 0);
        // Les pilotées décident pour elles-mêmes : elles sont toujours prévenues.
        core.switch_to(&mut host, Destination::Primary, Landing::default());
        core.peer_active_at = None;
        host.user_active_sent.clear();
        core.key(&mut host, KEY_A, true);
        assert_eq!(host.user_active_sent, [ATELIER]);
    }
}
