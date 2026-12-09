//! Pure-Rust backend on crossterm: a small curses emulation.
//!
//! Drawing goes into a back buffer. `getch()` flushes the frame by sending
//! only the cells that differ from what the terminal already shows, like
//! ncurses' `refresh()`, then reads a key without waiting.

use std::cell::RefCell;
use std::ffi::CStr;
use std::io::{self, BufWriter, Write};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetForegroundColor};
use crossterm::{cursor, queue, terminal};

use super::{A_BOLD, Chtype, ERR, SIGINT, SIGQUIT, SIGTSTP, SIGWINCH, set_signal_status};

pub const BACKEND: &str = "crossterm";

/// The color-pair bits of a `Chtype`.
const A_COLOR: Chtype = 0xff00;

/// The terminal's default foreground, in `Screen::pairs`.
const DEFAULT_FG: i16 = -1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fg {
    Default,
    Ansi(u8),
    Rgb(u8, u8, u8),
}

impl Fg {
    fn color(self) -> Color {
        match self {
            Fg::Default => Color::Reset,
            Fg::Ansi(n) => Color::AnsiValue(n),
            Fg::Rgb(r, g, b) => Color::Rgb { r, g, b },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    ch: char,
    fg: Fg,
    bold: bool,
}

const BLANK: Cell = Cell { ch: ' ', fg: Fg::Default, bold: false };

struct Screen {
    started: bool,
    lines: i32,
    cols: i32,
    /// What the program has drawn.
    back: Vec<Cell>,
    /// What the terminal shows.
    front: Vec<Cell>,
    y: i32,
    x: i32,
    attrs: Chtype,
    /// Foreground color of each color pair.
    pairs: [i16; 256],
    /// A 24-bit color that overrides the color pair while set.
    rgb: Option<(u8, u8, u8)>,
    /// Size from the latest resize event, applied by `resize()`.
    pending_size: Option<(u16, u16)>,
}

impl Screen {
    fn reset_buffers(&mut self, lines: i32, cols: i32) {
        self.lines = lines;
        self.cols = cols;
        let cells = (lines.max(0) * cols.max(0)) as usize;
        self.back = vec![BLANK; cells];
        self.front = vec![BLANK; cells];
        self.y = 0;
        self.x = 0;
    }

    /// Write one character at the cursor with the current attributes, then
    /// advance, wrapping at the right edge like a curses window.
    fn put(&mut self, ch: char) {
        if self.y < 0 || self.y >= self.lines || self.x < 0 || self.x >= self.cols {
            return;
        }
        let fg = match self.rgb {
            Some((r, g, b)) => Fg::Rgb(r, g, b),
            None => match self.pairs[((self.attrs & A_COLOR) >> 8) as usize] {
                n if n < 0 => Fg::Default,
                n => Fg::Ansi(n as u8),
            },
        };
        let cell = Cell { ch, fg, bold: self.attrs & A_BOLD != 0 };
        self.back[(self.y * self.cols + self.x) as usize] = cell;
        self.x += 1;
        if self.x >= self.cols {
            self.x = 0;
            self.y += 1;
        }
    }

    /// Send the cells that changed since the last refresh.
    fn refresh(&mut self) -> io::Result<()> {
        let mut out = BufWriter::with_capacity(1 << 16, io::stdout().lock());
        let cols = self.cols.max(1) as usize;
        // Where the terminal's cursor is, and its colors, when known.
        let mut cursor_at: Option<usize> = None;
        let mut style: Option<(Fg, bool)> = None;

        for i in 0..self.back.len() {
            let cell = self.back[i];
            if self.front[i] == cell {
                continue;
            }
            if cursor_at != Some(i) {
                queue!(out, cursor::MoveTo((i % cols) as u16, (i / cols) as u16))?;
            }
            if style.map(|(_, bold)| bold) != Some(cell.bold) {
                let bold = if cell.bold { Attribute::Bold } else { Attribute::NormalIntensity };
                queue!(out, SetAttribute(bold))?;
            }
            if style.map(|(fg, _)| fg) != Some(cell.fg) {
                queue!(out, SetForegroundColor(cell.fg.color()))?;
            }
            style = Some((cell.fg, cell.bold));
            queue!(out, Print(cell.ch))?;
            self.front[i] = cell;
            // A non-ASCII glyph may be two columns wide, so don't guess where
            // the cursor went; the next change moves it explicitly. At the
            // right edge the terminal may be in its pending-wrap state.
            cursor_at = (cell.ch.is_ascii() && (i + 1) % cols != 0).then_some(i + 1);
        }
        out.flush()
    }
}

thread_local! {
    static SCREEN: RefCell<Screen> = const {
        RefCell::new(Screen {
            started: false,
            lines: 0,
            cols: 0,
            back: Vec::new(),
            front: Vec::new(),
            y: 0,
            x: 0,
            attrs: 0,
            pairs: [DEFAULT_FG; 256],
            rgb: None,
            pending_size: None,
        })
    };
}

fn with<R>(f: impl FnOnce(&mut Screen) -> R) -> R {
    SCREEN.with(|s| f(&mut s.borrow_mut()))
}

pub fn pre_init() {}

pub fn start() {
    let (cols, lines) = terminal::size().unwrap_or_else(|e| {
        eprintln!("rsmatrix: needs a terminal ({e})");
        std::process::exit(1);
    });
    let setup = terminal::enable_raw_mode().and_then(|()| {
        let mut out = io::stdout();
        queue!(
            out,
            terminal::EnterAlternateScreen,
            cursor::Hide,
            terminal::Clear(terminal::ClearType::All)
        )?;
        out.flush()
    });
    if let Err(e) = setup {
        let _ = terminal::disable_raw_mode();
        eprintln!("rsmatrix: could not set up the terminal ({e})");
        std::process::exit(1);
    }
    with(|s| {
        s.started = true;
        s.reset_buffers(lines as i32, cols as i32);
    });

    // Put the terminal back if we panic.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        end();
        previous(info);
    }));

    // Raw mode turns Ctrl-C and friends into keys, which `getch()` maps to
    // these signals. Catch them from `kill` as well, so the terminal is
    // restored either way. Resizes arrive as crossterm events.
    #[cfg(unix)]
    super::unix::catch(&[SIGINT, SIGQUIT, SIGTSTP]);
}

/// Restore the terminal. Does nothing before `start()`.
pub fn end() {
    let started = SCREEN
        .try_with(|s| s.try_borrow_mut().map(|mut s| std::mem::take(&mut s.started)).unwrap_or(true))
        .unwrap_or(true);
    if !started {
        return;
    }
    let mut out = io::stdout();
    let _ = queue!(
        out,
        SetAttribute(Attribute::Reset),
        cursor::Show,
        terminal::LeaveAlternateScreen
    );
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
}

pub fn has_colors() -> bool {
    true
}
pub fn start_color() {}
pub fn use_default_colors() -> i32 {
    0
}
pub fn init_pair(pair: i16, fg: i16, _bg: i16) {
    with(|s| {
        if let Some(slot) = s.pairs.get_mut(pair as usize) {
            *slot = fg;
        }
    });
}
pub fn colors() -> i32 {
    if cfg!(windows) {
        return 256;
    }
    let term = std::env::var("TERM").unwrap_or_default();
    let colorterm = std::env::var("COLORTERM").unwrap_or_default();
    let rich = colorterm.contains("truecolor")
        || colorterm.contains("24bit")
        || term.contains("256color")
        || term.contains("direct");
    if rich { 256 } else { 8 }
}
pub fn color_pairs() -> i32 {
    256
}
/// Whether the terminal says it takes 24-bit color.
pub fn truecolor() -> bool {
    let colorterm = std::env::var("COLORTERM").unwrap_or_default();
    cfg!(windows) || colorterm.contains("truecolor") || colorterm.contains("24bit")
}
/// Draw in this 24-bit color, over the color pair, until set back to `None`.
pub fn set_rgb(rgb: Option<(u8, u8, u8)>) {
    with(|s| s.rgb = rgb);
}

pub fn lines() -> i32 {
    with(|s| s.lines)
}
pub fn cols() -> i32 {
    with(|s| s.cols)
}

/// Like `wmove`: an out-of-range position leaves the cursor where it was.
pub fn mv(y: i32, x: i32) {
    with(|s| {
        if (0..s.lines).contains(&y) && (0..s.cols).contains(&x) {
            s.y = y;
            s.x = x;
        }
    });
}

/// Like `waddch`: control characters show as `^X` in two cells.
pub fn addch(ch: Chtype) {
    with(|s| {
        if ch < 0x20 || ch == 0x7f {
            s.put('^');
            s.put(char::from((ch ^ 0x40) as u8));
        } else {
            s.put(char::from_u32(ch).unwrap_or('?'));
        }
    });
}

pub fn addstr(text: &CStr) {
    with(|s| text.to_string_lossy().chars().for_each(|c| s.put(c)));
}

pub fn add_wide(ch: i32) {
    with(|s| s.put(char::from_u32(ch as u32).unwrap_or('?')));
}

/// Like `wattr_on`: turning on a color pair replaces the current one.
pub fn attron(attrs: Chtype) {
    with(|s| {
        if attrs & A_COLOR != 0 {
            s.attrs = (s.attrs & !A_COLOR) | attrs;
        } else {
            s.attrs |= attrs;
        }
    });
}

/// Like `wattr_off`: turning off a color pair clears the color.
pub fn attroff(attrs: Chtype) {
    with(|s| {
        if attrs & A_COLOR != 0 {
            s.attrs &= !(attrs | A_COLOR);
        } else {
            s.attrs &= !attrs;
        }
    });
}

/// Flush the frame, then return the next key without waiting, or `ERR`.
pub fn getch() -> i32 {
    if with(|s| s.refresh()).is_err() {
        // The terminal went away.
        set_signal_status(SIGINT);
    }
    loop {
        if !matches!(event::poll(Duration::ZERO), Ok(true)) {
            return ERR;
        }
        match event::read() {
            Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => {
                if let Some(code) = key_code(key) {
                    return code;
                }
            }
            Ok(Event::Resize(cols, lines)) => {
                with(|s| s.pending_size = Some((cols, lines)));
                set_signal_status(SIGWINCH);
            }
            Ok(_) => {}
            Err(_) => return ERR,
        }
    }
}

/// The byte ncurses would have returned for this key. The signal keys raise
/// their signal instead, as they would outside raw mode.
fn key_code(key: KeyEvent) -> Option<i32> {
    if key.modifiers.contains(KeyModifiers::CONTROL)
        && let KeyCode::Char(c) = key.code
    {
        match c.to_ascii_lowercase() {
            'c' => set_signal_status(SIGINT),
            // crossterm reports Ctrl-\ (0x1c) as Ctrl-4.
            '\\' | '4' => set_signal_status(SIGQUIT),
            'z' => set_signal_status(SIGTSTP),
            c if c.is_ascii_alphabetic() => return Some(c as i32 & 0x1f),
            _ => return Some(0),
        }
        return None;
    }
    Some(match key.code {
        KeyCode::Char(c) => c as i32,
        KeyCode::Enter => b'\r' as i32,
        KeyCode::Tab => b'\t' as i32,
        KeyCode::Backspace => 0x7f,
        // Without keypad mode ncurses hands over arrow and function keys as
        // escape sequences, so their first byte is ESC.
        _ => 0x1b,
    })
}

pub fn napms(ms: i32) {
    std::thread::sleep(Duration::from_millis(ms.max(0) as u64));
}

/// Apply the latest terminal size. Returns false if it cannot be read.
pub fn resize() -> bool {
    let size = with(|s| s.pending_size.take()).or_else(|| terminal::size().ok());
    let Some((cols, lines)) = size else { return false };
    with(|s| s.reset_buffers((lines as i32).max(10), (cols as i32).max(10)));
    true
}

/// Clear the screen now, like `wclear` followed by `wrefresh`.
pub fn clear_refresh() {
    with(|s| s.back.fill(BLANK));
    let mut out = io::stdout();
    let _ = queue!(out, terminal::Clear(terminal::ClearType::All));
    let _ = out.flush();
    with(|s| s.front.fill(BLANK));
}
