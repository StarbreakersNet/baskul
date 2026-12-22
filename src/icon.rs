//! Dessin de l'icône de la zone de notification (Windows) et de la barre des
//! menus (macOS), en pixels RGBA, sans fichier image.
//!
//! C'est la marque de Baskul pour les petites tailles (`MARK_SMALL` dans
//! `brand/tools/marks.py`), sur la même grille de 64 unités. L'écran plein est
//! celui qui a le clavier et la souris : à gauche, la machine principale ; à
//! droite, une pilotée. La couleur indique l'état de la connexion.
//!
//! En monochrome (une seule couleur, assortie aux icônes du système), l'état
//! se lit à la forme : en attente, l'écran de l'autre machine est estompé ;
//! en erreur, tout est estompé et barré.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Waiting,
    Connected,
    Error,
}

impl Tone {
    /// Couleur correspondant à l'état de la connexion.
    pub fn of(conn: &crate::status::Conn) -> Tone {
        use crate::status::Conn;
        match conn {
            Conn::Connected(_) => Tone::Connected,
            Conn::Error(_) => Tone::Error,
            Conn::Waiting(_) => Tone::Waiting,
        }
    }

    fn rgb(self) -> [u8; 3] {
        match self {
            Tone::Waiting => [150, 150, 150],
            Tone::Connected => [46, 160, 67],
            Tone::Error => [215, 58, 73],
        }
    }
}

/// Couleurs de l'icône.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    /// La couleur indique l'état de la connexion.
    Color,
    /// Une seule couleur (macOS : noir, l'image servant de modèle).
    Mono([u8; 3]),
}

/// Opacité des parties estompées (monochrome).
const DIM: f32 = 100.0 / 255.0;

const GRID: f32 = 64.0;
const SHARED_EDGE: f32 = 32.0;
const SAMPLES: u32 = 4;

struct RoundedRect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
}

const FRAME: RoundedRect = RoundedRect { left: 2.0, top: 8.0, right: 62.0, bottom: 56.0, radius: 10.0 };
const FRAME_INSIDE: RoundedRect = RoundedRect { left: 7.6, top: 13.6, right: 56.4, bottom: 50.4, radius: 4.4 };
const OUTLINE_END: f32 = 27.5;

const CURSOR: [(f32, f32); 10] = [
    (21.28, 20.35),
    (52.25, 32.43),
    (53.77, 34.77),
    (52.08, 36.98),
    (40.18, 41.18),
    (35.98, 53.08),
    (33.77, 54.77),
    (31.43, 53.25),
    (19.35, 22.28),
    (19.63, 20.63),
];

const STRIKE: ((f32, f32), (f32, f32)) = ((9.0, 4.0), (55.0, 60.0));
const STRIKE_HALF_WIDTH: f32 = 3.0;
const STRIKE_MARGIN: f32 = 4.0;

impl RoundedRect {
    fn contains(&self, x: f32, y: f32) -> bool {
        let dx = (self.left + self.radius - x).max(x - self.right + self.radius).max(0.0);
        let dy = (self.top + self.radius - y).max(y - self.bottom + self.radius).max(0.0);
        dx.hypot(dy) <= self.radius
    }
}

fn in_cursor(x: f32, y: f32) -> bool {
    let mut inside = false;
    let mut previous = CURSOR[CURSOR.len() - 1];
    for point in CURSOR {
        let crosses = (point.1 > y) != (previous.1 > y);
        if crosses && x < (previous.0 - point.0) * (y - point.1) / (previous.1 - point.1) + point.0 {
            inside = !inside;
        }
        previous = point;
    }
    inside
}

/// La marque telle qu'elle est dessinée dans le logo : écran de droite plein.
fn in_mark(x: f32, y: f32) -> bool {
    if x >= SHARED_EDGE {
        return FRAME.contains(x, y) && !in_cursor(x, y);
    }
    let in_outline = x < OUTLINE_END && FRAME.contains(x, y) && !FRAME_INSIDE.contains(x, y);
    in_outline || in_cursor(x, y)
}

fn distance_to_strike(x: f32, y: f32) -> f32 {
    let ((x0, y0), (x1, y1)) = STRIKE;
    let (dx, dy) = (x1 - x0, y1 - y0);
    let along = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - x0 - along * dx).hypot(y - y0 - along * dy)
}

/// Opacité en un point de la grille, entre 0 et 1.
fn opacity(x: f32, y: f32, tone: Tone, remote_active: bool, style: Style) -> f32 {
    let is_mono = matches!(style, Style::Mono(_));
    if is_mono && tone == Tone::Error {
        let distance = distance_to_strike(x, y);
        if distance <= STRIKE_HALF_WIDTH {
            return 1.0;
        }
        if distance <= STRIKE_HALF_WIDTH + STRIKE_MARGIN {
            return 0.0;
        }
    }
    let mark_x = if remote_active { x } else { GRID - x };
    if !in_mark(mark_x, y) {
        return 0.0;
    }
    match tone {
        Tone::Error if is_mono => DIM,
        Tone::Waiting if is_mono && x >= SHARED_EDGE => DIM,
        _ => 1.0,
    }
}

/// Rend une icône carrée `size`×`size` en RGBA (non prémultiplié).
pub fn render(size: u32, tone: Tone, remote_active: bool, style: Style) -> Vec<u8> {
    let size = size.max(8);
    let [r, g, b] = match style {
        Style::Color => tone.rgb(),
        Style::Mono(rgb) => rgb,
    };
    let step = GRID / (size * SAMPLES) as f32;
    let at = |pixel: u32, sample: u32| ((pixel * SAMPLES + sample) as f32 + 0.5) * step;
    let alpha = |px: u32, py: u32| {
        let total: f32 = (0..SAMPLES * SAMPLES)
            .map(|i| opacity(at(px, i % SAMPLES), at(py, i / SAMPLES), tone, remote_active, style))
            .sum();
        (total / (SAMPLES * SAMPLES) as f32 * 255.0).round() as u8
    };
    (0..size * size)
        .flat_map(|i| match alpha(i % size, i / size) {
            0 => [0; 4],
            a => [r, g, b, a],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_expected_size_and_content() {
        for size in [16, 20, 24, 32, 48] {
            let a = render(size, Tone::Connected, false, Style::Color);
            let b = render(size, Tone::Connected, true, Style::Color);
            assert_eq!(a.len(), (size * size * 4) as usize);
            assert_ne!(a, b);
            assert!(a.chunks(4).any(|p| p[3] == 255));
        }
    }

    #[test]
    fn mono_uses_one_color_and_shows_state_by_shape() {
        let black = Style::Mono([0, 0, 0]);
        let icons: Vec<Vec<u8>> =
            [Tone::Connected, Tone::Waiting, Tone::Error].iter().map(|t| render(32, *t, false, black)).collect();
        for icon in &icons {
            assert!(icon.chunks(4).all(|p| p[3] == 0 || p[..3] == [0, 0, 0]));
        }
        // Les trois états se distinguent.
        assert_ne!(icons[0], icons[1]);
        assert_ne!(icons[1], icons[2]);
        assert_ne!(icons[0], icons[2]);
    }

    #[test]
    fn solid_screen_follows_keyboard_and_mouse() {
        let half = |rgba: &[u8], is_right: bool| -> u32 {
            let alpha_of = |(i, p): (usize, &[u8])| if (i % 32 >= 16) == is_right { u32::from(p[3]) } else { 0 };
            rgba.chunks(4).enumerate().map(alpha_of).sum()
        };
        let here = render(32, Tone::Connected, false, Style::Color);
        let remote = render(32, Tone::Connected, true, Style::Color);
        assert!(half(&here, false) > half(&here, true));
        assert!(half(&remote, true) > half(&remote, false));
    }
}
