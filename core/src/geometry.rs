//! Géométrie des écrans : détection des bords, conversion des positions d'une
//! machine à l'autre.
//!
//! Les coordonnées suivent la convention des deux systèmes : origine en haut à
//! gauche de l'écran principal, y vers le bas. Windows travaille en pixels
//! physiques (processus "per-monitor DPI aware"), macOS en points.

use crate::protocol::{Edge, Spot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }
}

/// Rectangle, bornes droite et basse exclusives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect { left, top, right, bottom }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }

    pub fn is_empty(&self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }

    pub fn clamp(&self, p: Point) -> Point {
        Point { x: p.x.clamp(self.left, self.right - 1), y: p.y.clamp(self.top, self.bottom - 1) }
    }

    pub fn center(&self) -> Point {
        Point { x: self.left + self.width() / 2, y: self.top + self.height() / 2 }
    }

    /// Point à la fraction (`x`, `y`) du rectangle, ramené dedans.
    fn at_fraction(&self, x: f32, y: f32) -> Point {
        let along =
            |start: i32, size: i32, ratio: f32| start + (f64::from(size) * f64::from(ratio.clamp(0.0, 1.0))) as i32;
        self.clamp(Point::new(along(self.left, self.width(), x), along(self.top, self.height(), y)))
    }

    /// Distance (carrée) entre un point et le rectangle.
    fn distance2(&self, p: Point) -> i64 {
        let c = self.clamp(p);
        let dx = (p.x - c.x) as i64;
        let dy = (p.y - c.y) as i64;
        dx * dx + dy * dy
    }

    fn union(&self, o: &Rect) -> Rect {
        Rect {
            left: self.left.min(o.left),
            top: self.top.min(o.top),
            right: self.right.max(o.right),
            bottom: self.bottom.max(o.bottom),
        }
    }
}

/// Ensemble des écrans d'une machine.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    pub displays: Vec<Rect>,
}

/// Résultat d'un déplacement sur la machine secondaire.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Nouvelle position (déjà ramenée sur un écran).
    Move(Point),
    /// Le curseur sort par ce bord, à cette position relative.
    Exit(Edge, f32),
}

impl Layout {
    pub fn new(displays: Vec<Rect>) -> Layout {
        let displays: Vec<Rect> = displays.into_iter().filter(|r| !r.is_empty()).collect();
        Layout { displays }
    }

    pub fn is_empty(&self) -> bool {
        self.displays.is_empty()
    }

    pub fn bounds(&self) -> Rect {
        let mut it = self.displays.iter();
        match it.next() {
            None => Rect::new(0, 0, 1, 1),
            Some(first) => it.fold(*first, |acc, r| acc.union(r)),
        }
    }

    pub fn display_at(&self, p: Point) -> Option<&Rect> {
        self.displays.iter().find(|r| r.contains(p))
    }

    pub fn nearest_display(&self, p: Point) -> Rect {
        self.displays.iter().min_by_key(|r| r.distance2(p)).copied().unwrap_or_else(|| self.bounds())
    }

    /// Écran principal : celui de l'origine, sous Windows comme sur macOS.
    fn main_display(&self) -> Rect {
        self.nearest_display(Point::default())
    }

    /// Point visé par `spot`. `find_display` cherche un écran par son
    /// identifiant ; s'il est inconnu, l'écran principal le remplace.
    pub fn locate(&self, spot: &Spot, find_display: impl FnOnce(&str) -> Option<Rect>) -> Point {
        self.locate_exactly(spot, find_display).unwrap_or_else(|| {
            log::warn!("écran {:?} introuvable : écran principal à la place", spot.display);
            self.main_display().at_fraction(spot.x, spot.y)
        })
    }

    /// Comme `locate`, mais `None` si l'écran est inconnu.
    pub fn locate_exactly(&self, spot: &Spot, find_display: impl FnOnce(&str) -> Option<Rect>) -> Option<Point> {
        let display = match spot.display.as_deref() {
            Some(id) => find_display(id).filter(|r| !r.is_empty())?,
            None => self.main_display(),
        };
        Some(display.at_fraction(spot.x, spot.y))
    }

    /// Inverse de `locate` : `p` en fractions de son écran, au centre du
    /// pixel. `display_id` donne l'identifiant de l'écran où se trouve un point.
    pub fn spot_at(&self, p: Point, display_id: impl FnOnce(Point) -> Option<String>) -> Option<Spot> {
        if self.is_empty() {
            return None;
        }
        let p = self.clamp(p);
        let display = self.nearest_display(p);
        let along = |at: i32, start: i32, size: i32| ((f64::from(at - start) + 0.5) / f64::from(size)) as f32;
        Some(Spot {
            x: along(p.x, display.left, display.width()),
            y: along(p.y, display.top, display.height()),
            display: display_id(p),
        })
    }

    /// `p` déplacé de (`dx`, `dy`), ramené sur un écran.
    pub fn moved(&self, p: Point, (dx, dy): (f64, f64)) -> Point {
        self.clamp(Point::new(p.x.saturating_add(dx as i32), p.y.saturating_add(dy as i32)))
    }

    /// Ramène un point sur l'écran le plus proche.
    pub fn clamp(&self, p: Point) -> Point {
        if self.display_at(p).is_some() {
            return p;
        }
        self.nearest_display(p).clamp(p)
    }

    /// Le déplacement de `cur` (position réelle du curseur) vers `next`
    /// (position demandée, éventuellement hors écran) pousse-t-il contre le
    /// bord extérieur `edge` ?
    ///
    /// `corner` : taille des coins (en pixels) où la bascule est ignorée.
    pub fn pushes_against(&self, cur: Point, next: Point, edge: Edge, corner: i32) -> bool {
        if self.is_empty() {
            return false;
        }
        let d = match self.display_at(cur) {
            Some(d) => *d,
            None => self.nearest_display(cur),
        };
        // Position projetée sur l'écran courant, pour tester la présence d'un
        // écran voisin et les coins.
        let c = d.clamp(next);
        let corner = corner.max(0);
        // Si le système a déjà ramené la position demandée sur le bord
        // (next == cur, curseur collé au bord), on considère aussi que
        // l'utilisateur pousse contre ce bord.
        let stuck = next == cur;
        match edge {
            Edge::Right => {
                next.x >= d.right - 1
                    && (next.x > cur.x || (stuck && cur.x >= d.right - 1))
                    && self.display_at(Point::new(d.right, c.y)).is_none()
                    && c.y >= d.top + corner
                    && c.y < d.bottom - corner
            }
            Edge::Left => {
                next.x <= d.left
                    && (next.x < cur.x || (stuck && cur.x <= d.left))
                    && self.display_at(Point::new(d.left - 1, c.y)).is_none()
                    && c.y >= d.top + corner
                    && c.y < d.bottom - corner
            }
            Edge::Bottom => {
                next.y >= d.bottom - 1
                    && (next.y > cur.y || (stuck && cur.y >= d.bottom - 1))
                    && self.display_at(Point::new(c.x, d.bottom)).is_none()
                    && c.x >= d.left + corner
                    && c.x < d.right - corner
            }
            Edge::Top => {
                next.y <= d.top
                    && (next.y < cur.y || (stuck && cur.y <= d.top))
                    && self.display_at(Point::new(c.x, d.top - 1)).is_none()
                    && c.x >= d.left + corner
                    && c.x < d.right - corner
            }
        }
    }

    /// Position relative (0..=1) d'un point le long d'un bord, mesurée sur le
    /// rectangle englobant.
    pub fn ratio_on_edge(&self, p: Point, edge: Edge) -> f32 {
        let b = self.bounds();
        let r = if edge.is_horizontal_axis() {
            (p.y - b.top) as f64 / (b.height().max(1) - 1).max(1) as f64
        } else {
            (p.x - b.left) as f64 / (b.width().max(1) - 1).max(1) as f64
        };
        r.clamp(0.0, 1.0) as f32
    }

    /// Point situé sur le bord extérieur `edge`, à la position relative
    /// `ratio`, décalé de `inset` pixels vers l'intérieur.
    pub fn point_on_edge(&self, edge: Edge, ratio: f32, inset: i32) -> Point {
        let b = self.bounds();
        let ratio = (ratio as f64).clamp(0.0, 1.0);
        if self.is_empty() {
            return b.center();
        }
        if edge.is_horizontal_axis() {
            let y = b.top + ((b.height() - 1).max(0) as f64 * ratio).round() as i32;
            // Écrans qui couvrent cette ligne ; sinon le plus proche verticalement.
            let candidates: Vec<&Rect> = self.displays.iter().filter(|r| y >= r.top && y < r.bottom).collect();
            let d = if candidates.is_empty() {
                self.nearest_display(Point::new(if edge == Edge::Left { b.left } else { b.right - 1 }, y))
            } else if edge == Edge::Left {
                **candidates.iter().min_by_key(|r| r.left).unwrap()
            } else {
                **candidates.iter().max_by_key(|r| r.right).unwrap()
            };
            let x = if edge == Edge::Left { d.left + inset } else { d.right - 1 - inset };
            d.clamp(Point::new(x, y))
        } else {
            let x = b.left + ((b.width() - 1).max(0) as f64 * ratio).round() as i32;
            let candidates: Vec<&Rect> = self.displays.iter().filter(|r| x >= r.left && x < r.right).collect();
            let d = if candidates.is_empty() {
                self.nearest_display(Point::new(x, if edge == Edge::Top { b.top } else { b.bottom - 1 }))
            } else if edge == Edge::Top {
                **candidates.iter().min_by_key(|r| r.top).unwrap()
            } else {
                **candidates.iter().max_by_key(|r| r.bottom).unwrap()
            };
            let y = if edge == Edge::Top { d.top + inset } else { d.bottom - 1 - inset };
            d.clamp(Point::new(x, y))
        }
    }

    /// Applique un déplacement sur une machine pilotée. Si le curseur franchit
    /// l'un des bords `exits` là où aucun écran ne continue, renvoie
    /// `Step::Exit` ; sinon renvoie la nouvelle position ramenée sur un écran.
    pub fn step(&self, cur: Point, dx: i32, dy: i32, exits: &[Edge]) -> Step {
        let next = Point::new(cur.x.saturating_add(dx), cur.y.saturating_add(dy));
        if self.display_at(next).is_some() {
            return Step::Move(next);
        }
        if self.is_empty() {
            return Step::Move(cur);
        }
        let d = match self.display_at(cur) {
            Some(d) => *d,
            None => self.nearest_display(cur),
        };
        for &edge in exits {
            let crossed = match edge {
                Edge::Left => next.x < d.left,
                Edge::Right => next.x >= d.right,
                Edge::Top => next.y < d.top,
                Edge::Bottom => next.y >= d.bottom,
            };
            if crossed {
                // Aucun écran à cet endroit (sinon display_at(next) aurait réussi) :
                // vérifie aussi au droit du bord, pour les déplacements en diagonale.
                let c = d.clamp(next);
                let beyond = match edge {
                    Edge::Left => Point::new(d.left - 1, c.y),
                    Edge::Right => Point::new(d.right, c.y),
                    Edge::Top => Point::new(c.x, d.top - 1),
                    Edge::Bottom => Point::new(c.x, d.bottom),
                };
                if self.display_at(beyond).is_none() {
                    return Step::Exit(edge, self.ratio_on_edge(c, edge));
                }
            }
        }
        // Pas de sortie : on reste collé au bord. Si le point déborde vers un
        // écran voisin en diagonale, on prend l'écran le plus proche.
        Step::Move(self.clamp(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single() -> Layout {
        Layout::new(vec![Rect::new(0, 0, 1920, 1080)])
    }

    #[test]
    fn push_right_edge() {
        let l = single();
        assert!(l.pushes_against(Point::new(1919, 500), Point::new(1925, 500), Edge::Right, 0));
        assert!(l.pushes_against(Point::new(1910, 500), Point::new(1919, 500), Edge::Right, 0));
        assert!(!l.pushes_against(Point::new(1910, 500), Point::new(1915, 500), Edge::Right, 0));
        // Mouvement vers la gauche le long du bord : pas de bascule.
        assert!(!l.pushes_against(Point::new(1919, 500), Point::new(1919, 510), Edge::Right, 0));
        // Mauvais bord.
        assert!(!l.pushes_against(Point::new(1919, 500), Point::new(1925, 500), Edge::Left, 0));
        // Position déjà ramenée sur le bord par le système.
        assert!(l.pushes_against(Point::new(1919, 500), Point::new(1919, 500), Edge::Right, 0));
        assert!(!l.pushes_against(Point::new(1000, 500), Point::new(1000, 500), Edge::Right, 0));
    }

    #[test]
    fn corners_are_ignored() {
        let l = single();
        assert!(!l.pushes_against(Point::new(1919, 5), Point::new(1925, 5), Edge::Right, 20));
        assert!(l.pushes_against(Point::new(1919, 50), Point::new(1925, 50), Edge::Right, 20));
    }

    #[test]
    fn no_switch_between_two_monitors() {
        // Deux écrans côte à côte : le bord droit du premier n'est pas extérieur.
        let l = Layout::new(vec![Rect::new(0, 0, 1920, 1080), Rect::new(1920, 0, 3840, 1080)]);
        assert!(!l.pushes_against(Point::new(1919, 500), Point::new(1925, 500), Edge::Right, 0));
        assert!(l.pushes_against(Point::new(3839, 500), Point::new(3845, 500), Edge::Right, 0));
    }

    #[test]
    fn uneven_monitors() {
        // Écran secondaire plus petit à droite, aligné en haut.
        let l = Layout::new(vec![Rect::new(0, 0, 1920, 1080), Rect::new(1920, 0, 3200, 720)]);
        // À y = 900, il n'y a rien à droite du premier écran : bord extérieur.
        assert!(l.pushes_against(Point::new(1919, 900), Point::new(1925, 900), Edge::Right, 0));
        assert!(!l.pushes_against(Point::new(1919, 300), Point::new(1925, 300), Edge::Right, 0));
    }

    #[test]
    fn ratio_roundtrip() {
        let a = single();
        let b = Layout::new(vec![Rect::new(0, 0, 1440, 900)]);
        let r = a.ratio_on_edge(Point::new(1919, 540), Edge::Right);
        let p = b.point_on_edge(Edge::Left, r, 0);
        assert_eq!(p.x, 0);
        assert!((p.y - 450).abs() <= 1);
        assert_eq!(b.point_on_edge(Edge::Left, 0.0, 0), Point::new(0, 0));
        assert_eq!(b.point_on_edge(Edge::Left, 1.0, 0), Point::new(0, 899));
        assert_eq!(b.point_on_edge(Edge::Right, 1.0, 2), Point::new(1437, 899));
    }

    #[test]
    fn step_exit_left() {
        let l = Layout::new(vec![Rect::new(0, 0, 1440, 900)]);
        assert_eq!(l.step(Point::new(5, 100), -3, 0, &[Edge::Left]), Step::Move(Point::new(2, 100)));
        match l.step(Point::new(2, 450), -5, 0, &[Edge::Left]) {
            Step::Exit(Edge::Left, r) => assert!((r - 0.5).abs() < 0.01),
            s => panic!("{s:?}"),
        }
        // Le bord droit n'est pas une sortie : on reste collé.
        assert_eq!(l.step(Point::new(1438, 100), 10, 0, &[Edge::Left]), Step::Move(Point::new(1439, 100)));
        // Sans bord de sortie (bouton enfoncé), on reste collé à gauche.
        assert_eq!(l.step(Point::new(2, 450), -5, 0, &[]), Step::Move(Point::new(0, 450)));
        // Plusieurs sorties : celle qui est franchie.
        assert!(matches!(l.step(Point::new(700, 898), 0, 5, &[Edge::Left, Edge::Bottom]), Step::Exit(Edge::Bottom, _)));
    }

    #[test]
    fn step_across_monitors() {
        // Deux écrans Mac : l'externe à gauche du MacBook.
        let l = Layout::new(vec![Rect::new(0, 0, 1512, 982), Rect::new(-2560, -200, 0, 1240)]);
        assert_eq!(l.step(Point::new(3, 500), -10, 0, &[Edge::Left]), Step::Move(Point::new(-7, 500)));
        assert!(matches!(l.step(Point::new(-2558, 500), -10, 0, &[Edge::Left]), Step::Exit(Edge::Left, _)));
    }

    #[test]
    fn point_on_edge_picks_outer_display() {
        let l = Layout::new(vec![Rect::new(0, 0, 1512, 982), Rect::new(-2560, -200, 0, 1240)]);
        let p = l.point_on_edge(Edge::Left, 0.5, 0);
        assert_eq!(p.x, -2560);
    }

    #[test]
    fn locate_converts_fractions() {
        let main = Rect::new(0, 0, 1512, 982);
        let left = Rect::new(-2560, -200, 0, 1240);
        let l = Layout::new(vec![left, main]);
        let spot = |x, y, display: Option<&str>| Spot { x, y, display: display.map(str::to_string) };
        let find = |id: &str| (id == "gauche").then_some(left);
        assert_eq!(l.locate(&spot(0.5, 0.5, None), find), Point::new(756, 491));
        assert_eq!(l.locate(&spot(0.25, 0.5, Some("gauche")), find), Point::new(-1920, 520));
        assert_eq!(l.locate(&spot(0.5, 0.5, Some("inconnu")), find), Point::new(756, 491));
        // Bords et valeurs hors de l'écran : le point le plus proche.
        assert_eq!(l.locate(&spot(1.0, 1.0, None), find), Point::new(1511, 981));
        assert_eq!(l.locate(&spot(-3.0, 7.0, None), find), Point::new(0, 981));
        assert_eq!(l.locate(&spot(f32::NAN, 0.0, None), find), Point::new(0, 0));
        assert_eq!(l.locate_exactly(&spot(0.5, 0.5, None), find), Some(Point::new(756, 491)));
        assert_eq!(l.locate_exactly(&spot(0.5, 0.5, Some("inconnu")), find), None);
    }

    #[test]
    fn spot_at_is_the_inverse_of_locate() {
        let main = Rect::new(0, 0, 1512, 982);
        let left = Rect::new(-2560, -200, 0, 1240);
        let l = Layout::new(vec![left, main]);
        let id = |p: Point| Some(if left.contains(p) { "gauche" } else { "principal" }.to_string());
        let find = |id: &str| Some(if id == "gauche" { left } else { main });
        for p in [(0, 0), (1511, 981), (756, 491), (-2560, -200), (-1, 1239), (-1777, 333)] {
            let p = Point::new(p.0, p.1);
            assert_eq!(l.locate(&l.spot_at(p, id).unwrap(), find), p);
        }
        // Centre du pixel, et l'écran où il se trouve.
        let spot = l.spot_at(Point::new(0, 0), id).unwrap();
        assert_eq!((spot.x, spot.display.as_deref()), ((0.5_f64 / 1512.0) as f32, Some("principal")));
        assert_eq!(Layout::default().spot_at(Point::new(0, 0), id), None);
    }

    #[test]
    fn moved_stays_on_a_display() {
        let l = single();
        assert_eq!(l.moved(Point::new(100, 100), (10.6, -20.0)), Point::new(110, 80));
        assert_eq!(l.moved(Point::new(100, 100), (1e12, -1e12)), Point::new(1919, 0));
    }
}
