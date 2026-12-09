//! `-M` / `--movie`: rain that looks more like the film's.
//!
//! The characters stay where they are and a wave of light falls over them:
//! a cell lights up when a stream's head reaches it, then fades out. Heads
//! are near white, characters swap now and then, and each stream has its own
//! speed and length. This mode draws only from the extras' RNG.

use crate::term::{
    self, A_BOLD, COLOR_BLACK, COLOR_BLUE, COLOR_CYAN, COLOR_MAGENTA, COLOR_RED, COLOR_WHITE,
    COLOR_YELLOW, Chtype, addch, attroff, attron, color_pair, mv,
};
use crate::{Glyphs, Look, Rng, put_glyph};

/// Brightness steps a lit cell fades through; 0 is dark.
const LEVELS: usize = 24;
/// Color pairs for the fade in 256-color mode, after the gradient pairs.
const FIRST_PAIR: i32 = 48;
const HEAD_PAIR: i32 = FIRST_PAIR + LEVELS as i32;
pub const LAST_PAIR: i32 = HEAD_PAIR;

/// How colors reach the terminal.
#[derive(Clone, Copy)]
pub enum Paint {
    /// 24-bit color.
    Rgb,
    /// xterm-256 color pairs on this background.
    Pairs(i16),
    /// The 8 basic colors and bold.
    Basic,
}

struct Drop {
    col: usize,
    /// Row of the head; fractional, because streams are slower than a row
    /// per frame.
    y: f32,
    speed: f32,
    /// Light each cell loses per frame after the head passes.
    fade: f32,
}

pub struct Movie {
    rows: usize,
    cols: usize,
    glyph: Vec<i32>,
    light: Vec<f32>,
    fade: Vec<f32>,
    head: Vec<bool>,
    drops: Vec<Drop>,
    /// Frames until the next stream starts, per column.
    wait: Vec<u32>,
    /// Colors per level (index `level - 1`), then the head's.
    palette: [(u8, u8, u8); LEVELS + 1],
    /// The base color `palette` was made for.
    palette_for: Option<i32>,
}

impl Movie {
    pub fn new(rows: usize, cols: usize, glyphs: &Glyphs, rng: &mut Rng) -> Movie {
        let cells = rows * cols;
        Movie {
            rows,
            cols,
            glyph: (0..cells).map(|_| glyphs.pick(rng)).collect(),
            light: vec![0.0; cells],
            fade: vec![0.0; cells],
            head: vec![false; cells],
            drops: Vec::new(),
            wait: (0..cols).map(|_| rng.below(rows as u32 + 1)).collect(),
            palette: [(0, 0, 0); LEVELS + 1],
            palette_for: None,
        }
    }

    pub fn step(&mut self, glyphs: &Glyphs, rng: &mut Rng) {
        let Movie { rows, cols, glyph, light, fade, head, drops, wait, .. } = self;
        let (rows, cols) = (*rows, *cols);

        // Fade what is lit. Lit characters shimmer; dark ones change rarely,
        // so a passing stream doesn't always show the same text.
        for i in 0..light.len() {
            head[i] = false;
            if light[i] > 0.0 {
                light[i] = (light[i] - fade[i]).max(0.0);
                if rng.below(40) == 0 {
                    glyph[i] = glyphs.pick(rng);
                }
            } else if rng.below(500) == 0 {
                glyph[i] = glyphs.pick(rng);
            }
        }

        for col in (0..cols).step_by(2) {
            if wait[col] > 0 {
                wait[col] -= 1;
                continue;
            }
            let speed = 0.3 + 0.7 * rng.unit();
            let trail = (rows as f32 * (0.25 + 0.6 * rng.unit())).max(6.0);
            drops.push(Drop { col, y: -1.0, speed, fade: speed / trail });
            // Leave a gap after this stream's trail before the next one.
            let gap = trail * (1.0 + 2.0 * rng.unit()) / speed;
            wait[col] = gap as u32 + rng.below(rows as u32 + 1);
        }

        drops.retain_mut(|d| {
            let from = d.y.floor() as i64 + 1;
            d.y += d.speed;
            let to = d.y.floor() as i64;
            for row in from.max(0)..=to.min(rows as i64 - 1) {
                let i = row as usize * cols + d.col;
                light[i] = 1.0;
                fade[i] = d.fade;
                if rng.below(3) == 0 {
                    glyph[i] = glyphs.pick(rng);
                }
            }
            if (0..rows as i64).contains(&to) {
                let i = to as usize * cols + d.col;
                head[i] = true;
                // The leading character flickers.
                if rng.below(2) == 0 {
                    glyph[i] = glyphs.pick(rng);
                }
            }
            to < rows as i64
        });
    }

    pub fn draw(&mut self, mcolor: i32, paint: Paint) {
        if self.palette_for != Some(mcolor) {
            self.palette = palette(mcolor);
            self.palette_for = Some(mcolor);
            if let Paint::Pairs(bg) = paint {
                for (k, &rgb) in self.palette.iter().enumerate() {
                    term::init_pair((FIRST_PAIR + k as i32) as i16, xterm256(rgb), bg);
                }
            }
        }

        for col in (0..self.cols).step_by(2) {
            for row in 0..self.rows {
                let i = row * self.cols + col;
                mv(row as i32, col as i32);
                let level = (self.light[i] * LEVELS as f32).ceil() as usize;
                let shade = if self.head[i] { LEVELS + 1 } else { level };
                self.draw_glyph(self.glyph[i], shade, mcolor, paint);
            }
        }
    }

    /// Draw `val` at `shade`: 0 dark, `1..=LEVELS` fading, `LEVELS + 1` the head.
    fn draw_glyph(&self, val: i32, shade: usize, mcolor: i32, paint: Paint) {
        let head = shade == LEVELS + 1;
        let (rgb, attrs): (Option<(u8, u8, u8)>, Chtype) = match paint {
            _ if shade == 0 => (None, 0),
            Paint::Rgb => (Some(self.palette[shade - 1]), if head { A_BOLD } else { 0 }),
            Paint::Pairs(_) => {
                (None, color_pair(FIRST_PAIR + shade as i32 - 1) | if head { A_BOLD } else { 0 })
            }
            Paint::Basic if head => (None, color_pair(COLOR_WHITE) | A_BOLD),
            Paint::Basic if shade > LEVELS * 2 / 3 => (None, color_pair(mcolor) | A_BOLD),
            Paint::Basic if shade > LEVELS / 6 => (None, color_pair(mcolor)),
            Paint::Basic => (None, 0),
        };
        if rgb.is_none() && attrs == 0 {
            addch(b' ' as Chtype);
            return;
        }
        term::set_rgb(rgb);
        if attrs != 0 {
            attron(attrs);
        }
        put_glyph(val, Look { alt: false, wide: true });
        if attrs != 0 {
            attroff(attrs);
        }
        term::set_rgb(None);
    }
}

/// The fully lit color for each `-C` color; green is the film's.
fn base(mcolor: i32) -> [f32; 3] {
    match mcolor {
        COLOR_RED => [255.0, 45.0, 35.0],
        COLOR_YELLOW => [255.0, 225.0, 40.0],
        COLOR_BLUE => [50.0, 110.0, 255.0],
        COLOR_MAGENTA => [255.0, 60.0, 235.0],
        COLOR_CYAN => [40.0, 235.0, 255.0],
        COLOR_WHITE => [215.0, 215.0, 215.0],
        COLOR_BLACK => [70.0, 70.0, 70.0],
        _ => [0.0, 255.0, 70.0],
    }
}

/// Fade colors from dim to bright, washing toward white near the head, and
/// the head's own near-white color last.
fn palette(mcolor: i32) -> [(u8, u8, u8); LEVELS + 1] {
    let base = base(mcolor);
    let mix = |v: f32, pale: f32| {
        let c = |x: f32| {
            let x = x * v;
            (x + (255.0 - x) * pale).round() as u8
        };
        (c(base[0]), c(base[1]), c(base[2]))
    };
    let mut out = [(0, 0, 0); LEVELS + 1];
    for (k, slot) in out.iter_mut().take(LEVELS).enumerate() {
        let t = (k + 1) as f32 / LEVELS as f32;
        let pale = ((t - 0.8) / 0.2).max(0.0).powi(2) * 0.5;
        *slot = mix(0.05 + 0.95 * t.powf(1.3), pale);
    }
    out[LEVELS] = mix(1.0, 0.8);
    out
}

/// The nearest color in the xterm-256 6×6×6 cube.
fn xterm256((r, g, b): (u8, u8, u8)) -> i16 {
    const STEPS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let nearest = |x: u8| {
        (0..6).min_by_key(|&k| (STEPS[k] - x as i32).abs()).unwrap_or(0) as i16
    };
    16 + 36 * nearest(r) + 6 * nearest(g) + nearest(b)
}
