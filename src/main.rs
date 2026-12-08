//! cmatrix 2.0 in Rust.
//!
//! Reconstructed from the Ghidra decompilation in `ghidra/decompiled.c`. With
//! no extra flags it makes the same libc and ncurses calls in the same order
//! as the original, so with the same `srand` seed it writes the same bytes to
//! the terminal.
//!
//! The extras (`-k -S -g -G -t`) draw from their own RNG and never call
//! `rand()`, so the rain itself is unchanged when they are on.

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_short, c_uint, c_ulong};
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------- platform

const SIGINT: c_int = 2;
const SIGQUIT: c_int = 3;
const SIGWINCH: c_int = 28;
const O_RDWR: c_int = 2;

#[cfg(target_os = "macos")]
mod sys {
    use std::ffi::{c_int, c_ulong};
    pub const SIGTSTP: c_int = 18;
    pub const TIOCGWINSZ: c_ulong = 0x4008_7468;
    pub const TIOCSTI: c_ulong = 0x8001_7472;
    pub const LC_ALL: c_int = 0;
}

#[cfg(target_os = "linux")]
mod sys {
    use std::ffi::{c_int, c_ulong};
    pub const SIGTSTP: c_int = 20;
    pub const TIOCGWINSZ: c_ulong = 0x5413;
    pub const TIOCSTI: c_ulong = 0x5412;
    pub const LC_ALL: c_int = 6;
}

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

unsafe extern "C" {
    fn rand() -> c_int;
    fn srand(seed: c_uint);
    fn time(t: *mut c_long) -> c_long;
    fn atoi(s: *const c_char) -> c_int;
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn getopt(argc: c_int, argv: *const *mut c_char, optstring: *const c_char) -> c_int;
    static mut optarg: *mut c_char;
    static mut opterr: c_int;
    fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
    fn ttyname(fd: c_int) -> *mut c_char;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

// ------------------------------------------------------------------ ncurses

#[repr(C)]
struct Window {
    _opaque: [u8; 0],
}

type Chtype = c_uint;
/// `wchar_t` is 32 bits on both macOS and Linux.
type WChar = i32;

const ERR: c_int = -1;
const A_BOLD: Chtype = 0x20_0000;
const A_ALTCHARSET: Chtype = 0x40_0000;

const COLOR_BLACK: i32 = 0;
const COLOR_RED: i32 = 1;
const COLOR_GREEN: i32 = 2;
const COLOR_YELLOW: i32 = 3;
const COLOR_BLUE: i32 = 4;
const COLOR_MAGENTA: i32 = 5;
const COLOR_CYAN: i32 = 6;
const COLOR_WHITE: i32 = 7;

fn color_pair(n: i32) -> Chtype {
    (n as Chtype) << 8
}

// The macOS system ncurses exports its 6.0-ABI entry points under
// `$NCURSES60` names; these are the ones the original binary imports.
#[cfg_attr(target_os = "macos", link(name = "ncurses"))]
#[cfg_attr(not(target_os = "macos"), link(name = "ncursesw"))]
#[allow(non_upper_case_globals)]
unsafe extern "C" {
    static mut stdscr: *mut Window;
    static mut COLS: c_int;
    static mut LINES: c_int;
    static COLORS: c_int;
    static COLOR_PAIRS: c_int;

    #[cfg_attr(target_os = "macos", link_name = "initscr$NCURSES60")]
    fn initscr() -> *mut Window;
    #[cfg_attr(target_os = "macos", link_name = "endwin$NCURSES60")]
    fn endwin() -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "start_color$NCURSES60")]
    fn start_color() -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "use_default_colors$NCURSES60")]
    fn use_default_colors() -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "init_pair$NCURSES60")]
    fn init_pair(pair: c_short, fg: c_short, bg: c_short) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "resizeterm$NCURSES60")]
    fn resizeterm(lines: c_int, cols: c_int) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wresize$NCURSES60")]
    fn wresize(win: *mut Window, lines: c_int, cols: c_int) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "waddch$NCURSES60")]
    fn waddch(win: *mut Window, ch: Chtype) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "waddnstr$NCURSES60")]
    fn waddnstr(win: *mut Window, s: *const c_char, n: c_int) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "waddnwstr$NCURSES60")]
    fn waddnwstr(win: *mut Window, s: *const WChar, n: c_int) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wattr_on$NCURSES60")]
    fn wattr_on(win: *mut Window, attrs: Chtype, opts: *mut u8) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wattr_off$NCURSES60")]
    fn wattr_off(win: *mut Window, attrs: Chtype, opts: *mut u8) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wclear$NCURSES60")]
    fn wclear(win: *mut Window) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wrefresh$NCURSES60")]
    fn wrefresh(win: *mut Window) -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "wgetch$NCURSES60")]
    fn wgetch(win: *mut Window) -> c_int;

    fn savetty() -> c_int;
    fn resetty() -> c_int;
    fn nonl() -> c_int;
    fn cbreak() -> c_int;
    fn noecho() -> c_int;
    fn wtimeout(win: *mut Window, delay: c_int);
    fn leaveok(win: *mut Window, flag: bool) -> c_int;
    fn curs_set(visibility: c_int) -> c_int;
    fn has_colors() -> bool;
    fn wmove(win: *mut Window, y: c_int, x: c_int) -> c_int;
    fn napms(ms: c_int) -> c_int;
}

// Thin wrappers over stdscr. Sound because the program is single-threaded
// and ncurses tolerates a null stdscr (it returns ERR).
fn addch(ch: Chtype) {
    unsafe { waddch(stdscr, ch) };
}
fn addstr(s: &CStr) {
    unsafe { waddnstr(stdscr, s.as_ptr(), -1) };
}
fn add_wide(ch: i32) {
    let s: [WChar; 2] = [ch, 0];
    unsafe { waddnwstr(stdscr, s.as_ptr(), -1) };
}
fn attron(attrs: Chtype) {
    unsafe { wattr_on(stdscr, attrs, null_mut()) };
}
fn attroff(attrs: Chtype) {
    unsafe { wattr_off(stdscr, attrs, null_mut()) };
}
fn mv(y: i32, x: i32) {
    unsafe { wmove(stdscr, y, x) };
}
fn getch() -> i32 {
    unsafe { wgetch(stdscr) }
}
fn lines() -> i32 {
    unsafe { LINES }
}
fn cols() -> i32 {
    unsafe { COLS }
}

// ------------------------------------------------------------------ helpers

/// C `a % b` as the arm64 binary computes it: a zero divisor yields `a`
/// instead of trapping (`sdiv` returns 0, then `msub`).
fn rem(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { a.wrapping_rem(b) }
}

/// `rand() % n`
fn rnd(n: i32) -> i32 {
    rem(unsafe { rand() }, n)
}

/// xorshift64* for the extras, kept apart from libc `rand()` so turning an
/// extra on does not change the rain.
struct Rng(u64);

impl Rng {
    fn new() -> Rng {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        Rng(nanos as u64 | 1)
    }

    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32 % n.max(1)
    }
}

static SIGNAL_STATUS: AtomicI32 = AtomicI32::new(0);

extern "C" fn sighandler(sig: c_int) {
    SIGNAL_STATUS.store(sig, Ordering::Relaxed);
}

fn restore_terminal() {
    unsafe {
        curs_set(1);
        wclear(stdscr);
        wrefresh(stdscr);
        resetty();
        endwin();
    }
}

fn finish() -> ! {
    restore_terminal();
    exit(0);
}

/// Like the original, this exits with status 0.
fn c_die(msg: &str) -> ! {
    restore_terminal();
    eprint!("{msg}");
    exit(0);
}

fn usage() {
    println!(" Usage: cmatrix -[abBcfhlsmVx] [-u delay] [-C color]");
    println!(" -a: Asynchronous scroll");
    println!(" -b: Bold characters on");
    println!(" -B: All bold characters (overrides -b)");
    println!(
        " -c: Use Japanese characters as seen in the original matrix. Requires appropriate fonts"
    );
    println!(" -f: Force the linux $TERM type to be on");
    println!(" -l: Linux mode (uses matrix console font)");
    println!(" -L: Lock mode (can be closed from another terminal)");
    println!(" -o: Use old-style scrolling");
    println!(" -h: Print usage and exit");
    println!(" -n: No bold characters (overrides -b and -B, default)");
    println!(" -s: \"Screensaver\" mode, exits on first keystroke");
    println!(" -x: X window mode, use if your xterm is using mtx.pcf");
    println!(" -V: Print version information and exit");
    println!(" -u delay (0 - 10, default 4): Screen update delay");
    println!(" -C [color]: Use this color for matrix (default green)");
    println!(" -r: rainbow mode");
    println!(" -m: lambda mode");
    println!();
    println!(" Rust port extras:");
    println!(" -k: Half-width katakana and digits, like the film (key: k)");
    println!(" -S chars: Rain these characters instead, e.g. -S 01");
    println!(" -g: Gradient trails that fade out (256-color terminals, key: g)");
    println!(" -G: Glitch: characters in the trails keep changing (key: G)");
    println!(" -t secs: Exit by itself after this many seconds");
}

fn version() {
    println!(" CMatrix version 2.0 (Rust port)");
    println!("Email: abishekvashok@gmail.com");
    println!("Web: https://github.com/abishekvashok/cmatrix");
}

// ------------------------------------------------------------------ glyphs

/// The characters the rain is drawn from.
#[derive(Clone)]
enum Glyphs {
    /// `first .. first + count`, drawn with `waddch` as in the original.
    Range { first: i32, count: i32 },
    /// Unicode code points, drawn as wide characters.
    Set(Vec<i32>),
}

impl Glyphs {
    fn katakana() -> Glyphs {
        let kana = 0xFF66..=0xFF9D;
        let digits = '0' as i32..='9' as i32;
        Glyphs::Set(kana.chain(digits).collect())
    }

    /// Characters a user passed with `-S`, minus anything that would clash
    /// with the blank and marker values a cell can hold.
    fn from_user(text: &str) -> Option<Glyphs> {
        let set: Vec<i32> = text
            .chars()
            .filter(|c| !c.is_control() && !c.is_whitespace())
            .map(|c| c as i32)
            .collect();
        (!set.is_empty()).then_some(Glyphs::Set(set))
    }

    fn count(&self) -> i32 {
        match self {
            Glyphs::Range { count, .. } => *count,
            Glyphs::Set(set) => set.len() as i32,
        }
    }

    /// A random glyph from libc `rand()`. A set costs one `rand()` call just
    /// like a range does, so the rain keeps its shape.
    fn random(&self) -> i32 {
        match self {
            Glyphs::Range { first, count } => rnd(*count) + first,
            Glyphs::Set(set) => set[rnd(set.len() as i32) as usize],
        }
    }

    /// A random glyph from the extras' own RNG.
    fn pick(&self, rng: &mut Rng) -> i32 {
        match self {
            Glyphs::Range { first, count } => rng.below(*count as u32) as i32 + first,
            Glyphs::Set(set) => set[rng.below(set.len() as u32) as usize],
        }
    }

    fn wide(&self) -> bool {
        matches!(self, Glyphs::Set(_))
    }
}

// --------------------------------------------------------------- rain state

const BLANK: i32 = -1;
const SPACE: i32 = b' ' as i32;

fn is_blank(val: i32) -> bool {
    val == BLANK || val == SPACE
}

#[derive(Clone, Copy)]
struct Cell {
    /// A character code, `BLANK`, `SPACE`, or in old-style mode 0 (a stream
    /// head) and 1 (the cell right behind a head).
    val: i32,
    is_head: bool,
}

struct Rain {
    cols: usize,
    /// `LINES + 1` rows of `COLS` cells; only even columns are used.
    matrix: Vec<Cell>,
    /// Stream length per column.
    length: Vec<i32>,
    /// Blank rows left before the next stream starts, per column.
    spaces: Vec<i32>,
    /// Per-column speed class (1..=3) for asynchronous scroll.
    updates: Vec<i32>,
}

impl Rain {
    /// `var_init`: size everything to the current screen and seed each column.
    fn new() -> Rain {
        let lines = lines();
        let cols = cols().max(0) as usize;
        let rows = (lines + 1).max(2) as usize;
        let mut rain = Rain {
            cols,
            matrix: vec![Cell { val: BLANK, is_head: false }; rows * cols],
            length: vec![0; cols],
            spaces: vec![0; cols],
            updates: vec![0; cols],
        };
        for j in (0..cols).step_by(2) {
            rain.spaces[j] = rnd(lines) + 1;
            rain.length[j] = rnd(lines - 3) + 3;
            rain.at(1, j).val = SPACE;
            rain.updates[j] = rnd(3) + 1;
        }
        rain
    }

    fn at(&mut self, row: usize, col: usize) -> &mut Cell {
        &mut self.matrix[row * self.cols + col]
    }

    /// Advance column `j` by one step: streams grow at the head and are
    /// erased from the tail, so only two cells per stream change.
    fn step(&mut self, j: usize, glyphs: &Glyphs) {
        let lines = lines();
        let last = lines.max(1) as usize;

        if self.at(0, j).val == BLANK && self.at(1, j).val == SPACE {
            if self.spaces[j] > 0 {
                self.spaces[j] -= 1;
            } else {
                self.length[j] = rnd(lines - 3) + 3;
                self.at(0, j).val = glyphs.random();
                self.spaces[j] = rnd(lines) + 1;
            }
        }

        let mut i = 0;
        let mut first_col_done = false;
        while i <= last {
            while i <= last && is_blank(self.at(i, j).val) {
                i += 1;
            }
            if i > last {
                break;
            }

            // Walk from the tail of this stream to its head.
            let tail = i;
            let mut len = 0;
            while i <= last && !is_blank(self.at(i, j).val) {
                self.at(i, j).is_head = false;
                i += 1;
                len += 1;
            }
            if i > last {
                // The head ran off the bottom: just eat the tail.
                self.at(tail, j).val = SPACE;
                break;
            }

            self.at(i, j).val = glyphs.random();
            self.at(i, j).is_head = true;

            // Once a stream is full length (or is not the topmost one) its
            // tail moves down too.
            if len > self.length[j] || first_col_done {
                self.at(tail, j).val = SPACE;
                self.at(0, j).val = BLANK;
            }
            first_col_done = true;
            i += 1;
        }
    }

    /// Old-style scrolling (`-o`): shift the whole column down one row and
    /// decide what enters at the top.
    fn step_oldstyle(&mut self, j: usize, glyphs: &Glyphs) {
        let lines = lines();
        for i in (1..lines.max(1) as usize).rev() {
            self.at(i, j).val = self.at(i - 1, j).val;
        }
        let random = unsafe { rand() };

        let below = self.at(1, j).val;
        if is_blank(below) {
            if self.spaces[j] > 0 {
                self.at(0, j).val = SPACE;
                self.spaces[j] -= 1;
            } else {
                // Start a new stream, usually with a random glyph and one
                // time in three with the special head marker.
                self.at(0, j).val = if rnd(3) == 1 { 0 } else { glyphs.random() };
                self.spaces[j] = rnd(lines) + 1;
            }
        } else if below == 0 {
            self.at(0, j).val = 1;
        } else if below == 1 || rem(random, glyphs.count() + 8) <= glyphs.count() {
            self.at(0, j).val = glyphs.random();
        } else {
            self.at(0, j).val = SPACE;
        }
    }

    /// Gradient shade (0 brightest .. 4 dimmest) for each screen row of
    /// column `j`. A stream's head is the bottom cell of each unbroken run.
    fn shades(&mut self, j: usize, rows: usize, row_offset: usize) -> Vec<u8> {
        let mut shades = vec![0; rows];
        let mut r = rows;
        while r > 0 {
            if is_blank(self.at(r - 1 + row_offset, j).val) {
                r -= 1;
                continue;
            }
            let bottom = r - 1;
            while r > 0 && !is_blank(self.at(r - 1 + row_offset, j).val) {
                r -= 1;
            }
            let len = bottom + 1 - r;
            for (k, shade) in shades.iter_mut().enumerate().take(bottom + 1).skip(r) {
                *shade = ((bottom - k) * GRADIENT_STEPS / len).min(GRADIENT_STEPS - 1) as u8;
            }
        }
        shades
    }
}

// ------------------------------------------------------------------ options

struct Options {
    asynch: bool,
    /// -1 from `-n`, 0 off, 1 some characters, 2 all characters.
    bold: i32,
    classic: bool,
    force: bool,
    console: bool,
    lock: bool,
    lambda: bool,
    oldstyle: bool,
    rainbow: bool,
    screensaver: bool,
    xwindow: bool,
    update: i32,
    mcolor: i32,
    // Rust port extras.
    katakana: bool,
    charset: Option<Glyphs>,
    gradient: bool,
    glitch: bool,
    timeout: Option<Duration>,
}

fn parse_color(name: &[u8]) -> Option<i32> {
    const COLORS: [(&[u8], i32); 8] = [
        (b"green", COLOR_GREEN),
        (b"red", COLOR_RED),
        (b"blue", COLOR_BLUE),
        (b"white", COLOR_WHITE),
        (b"yellow", COLOR_YELLOW),
        (b"cyan", COLOR_CYAN),
        (b"magenta", COLOR_MAGENTA),
        (b"black", COLOR_BLACK),
    ];
    COLORS.iter().find(|(n, _)| name.eq_ignore_ascii_case(n)).map(|&(_, c)| c)
}

fn optarg_str() -> String {
    unsafe { CStr::from_ptr(optarg) }.to_string_lossy().into_owned()
}

fn parse_args() -> Options {
    let mut o = Options {
        asynch: false,
        bold: 0,
        classic: false,
        force: false,
        console: false,
        lock: false,
        lambda: false,
        oldstyle: false,
        rainbow: false,
        screensaver: false,
        xwindow: false,
        update: 4,
        mcolor: COLOR_GREEN,
        katakana: false,
        charset: None,
        gradient: false,
        glitch: false,
        timeout: None,
    };

    let args: Vec<CString> = std::env::args_os()
        .map(|a| CString::new(a.as_bytes()).expect("argument contains NUL"))
        .collect();
    let mut argv: Vec<*mut c_char> = args.iter().map(|a| a.as_ptr() as *mut c_char).collect();
    argv.push(null_mut());

    unsafe { opterr = 0 };
    loop {
        let opt = unsafe {
            getopt(args.len() as c_int, argv.as_ptr(), c"abBcfhlLnrosmxVu:C:kgGS:t:".as_ptr())
        };
        if opt == -1 {
            break;
        }
        match opt as u8 {
            b'a' => o.asynch = true,
            b'b' => {
                if o.bold != 2 {
                    o.bold = 1;
                }
            }
            b'B' => o.bold = 2,
            b'c' => o.classic = true,
            b'f' => o.force = true,
            b'l' => o.console = true,
            b'L' => o.lock = true,
            b'm' => o.lambda = true,
            b'n' => o.bold = -1,
            b'o' => o.oldstyle = true,
            b'r' => o.rainbow = true,
            b's' => o.screensaver = true,
            b'x' => o.xwindow = true,
            b'u' => o.update = unsafe { atoi(optarg) },
            b'C' => {
                let name = unsafe { CStr::from_ptr(optarg) };
                o.mcolor = parse_color(name.to_bytes()).unwrap_or_else(|| {
                    c_die(
                        " Invalid color selection\n Valid colors are green, red, blue, \
                         white, yellow, cyan, magenta and black.\n",
                    )
                });
            }
            b'k' => o.katakana = true,
            b'g' => o.gradient = true,
            b'G' => o.glitch = true,
            b'S' => {
                o.charset = Some(Glyphs::from_user(&optarg_str()).unwrap_or_else(|| {
                    c_die(" -S needs at least one visible character.\n")
                }));
            }
            b't' => {
                let secs = optarg_str().trim().parse::<f64>().ok().filter(|s| *s > 0.0);
                let secs = secs.unwrap_or_else(|| c_die(" -t needs a number of seconds.\n"));
                o.timeout = Some(Duration::from_secs_f64(secs));
            }
            b'V' => {
                version();
                exit(0);
            }
            b'h' | b'?' => {
                usage();
                exit(0);
            }
            _ => {}
        }
    }
    o
}

// ------------------------------------------------------------------- screen

/// Re-read the terminal size after SIGWINCH and rebuild the rain to fit.
fn resize_screen() -> Option<Rain> {
    let mut win = Winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    unsafe {
        let tty = ttyname(0);
        if tty.is_null() {
            return None;
        }
        let fd = open(tty, O_RDWR);
        if fd == -1 {
            return None;
        }
        let result = ioctl(fd, sys::TIOCGWINSZ, &mut win as *mut Winsize);
        close(fd);
        if result == -1 {
            return None;
        }

        COLS = (win.ws_col as c_int).max(10);
        LINES = (win.ws_row as c_int).max(10);
        resizeterm(LINES, COLS);
        if wresize(stdscr, LINES, COLS) == ERR {
            c_die("Cannot resize window!");
        }
    }
    let rain = Rain::new();
    unsafe {
        wclear(stdscr);
        wrefresh(stdscr);
    }
    Some(rain)
}

const GRADIENT_STEPS: usize = 5;
const GRADIENT_FIRST_PAIR: i32 = 8;

/// xterm-256 shades for each base color, brightest first. Black has none.
const GRADIENTS: [[c_short; GRADIENT_STEPS]; 8] = [
    [0, 0, 0, 0, 0],
    [196, 160, 124, 88, 52],
    [46, 40, 34, 28, 22],
    [226, 184, 142, 100, 58],
    [21, 20, 19, 18, 17],
    [201, 164, 127, 90, 53],
    [51, 44, 37, 30, 23],
    [255, 250, 245, 240, 236],
];

fn gradient_pair(color: i32, shade: u8) -> i32 {
    GRADIENT_FIRST_PAIR + color * GRADIENT_STEPS as i32 + shade as i32
}

/// Set up the original's color pairs. When `gradient` is asked for and the
/// terminal has 256 colors, also set up the fade pairs; returns whether it
/// did.
fn init_colors(gradient: bool) -> bool {
    unsafe {
        if !has_colors() {
            return false;
        }
        start_color();
        // Use the terminal's own background where it lets us.
        let bg: c_short = if use_default_colors() != ERR {
            init_pair(COLOR_BLACK as c_short, -1, -1);
            -1
        } else {
            init_pair(COLOR_BLACK as c_short, COLOR_BLACK as c_short, COLOR_BLACK as c_short);
            COLOR_BLACK as c_short
        };
        for color in [
            COLOR_GREEN,
            COLOR_WHITE,
            COLOR_RED,
            COLOR_CYAN,
            COLOR_MAGENTA,
            COLOR_BLUE,
            COLOR_YELLOW,
        ] {
            init_pair(color as c_short, color as c_short, bg);
        }

        let last_pair = gradient_pair(COLOR_WHITE, GRADIENT_STEPS as u8 - 1);
        if !gradient || COLORS < 256 || COLOR_PAIRS <= last_pair {
            return false;
        }
        for color in COLOR_RED..=COLOR_WHITE {
            for (shade, &fg) in GRADIENTS[color as usize].iter().enumerate() {
                init_pair(gradient_pair(color, shade as u8) as c_short, fg, bg);
            }
        }
        true
    }
}

/// Screensaver mode: push the keys that woke us back into the terminal's
/// input queue so the shell still receives them, then quit.
fn replay_keys_and_finish(first: i32) -> ! {
    let mut keys = Vec::new();
    let mut key = first;
    while key != ERR {
        keys.push(key as c_char);
        key = getch();
    }
    for key in &keys {
        unsafe { ioctl(0, sys::TIOCSTI, key as *const c_char) };
    }
    finish();
}

/// How cells are drawn this frame.
#[derive(Clone, Copy)]
struct Look {
    /// `-x`: the font in the alternate character set.
    alt: bool,
    /// Glyphs above ASCII are Unicode and go out as wide characters.
    wide: bool,
}

fn put_glyph(val: i32, look: Look) {
    if look.wide && val > 127 {
        add_wide(val);
    } else {
        addch(val as Chtype);
    }
}

/// Draw one cell. `shade` is set only in gradient mode.
fn draw_cell(cell: Cell, o: &mut Options, look: Look, shade: Option<u8>) {
    const RAINBOW: [i32; 6] =
        [COLOR_GREEN, COLOR_BLUE, COLOR_BLACK, COLOR_YELLOW, COLOR_CYAN, COLOR_MAGENTA];

    if cell.is_head && !o.rainbow {
        if look.alt {
            attron(A_ALTCHARSET);
        }
        attron(color_pair(COLOR_WHITE));
        if o.bold != 0 {
            attron(A_BOLD);
        }
        if cell.val == 0 {
            addch(if look.alt { 183 } else { b'&' as Chtype });
        } else {
            put_glyph(cell.val, look);
        }
        attroff(color_pair(COLOR_WHITE));
        if o.bold != 0 {
            attroff(A_BOLD);
        }
        if look.alt {
            attroff(A_ALTCHARSET);
        }
        return;
    }

    if o.rainbow {
        o.mcolor = RAINBOW[rnd(6) as usize];
    }
    let color = match shade {
        Some(shade) if o.mcolor != COLOR_BLACK => color_pair(gradient_pair(o.mcolor, shade)),
        _ => color_pair(o.mcolor),
    };
    attron(color);
    if cell.val == 1 {
        if o.bold != 0 {
            attron(A_BOLD);
        }
        addch(b'|' as Chtype);
        if o.bold != 0 {
            attroff(A_BOLD);
        }
    } else {
        if look.alt {
            attron(A_ALTCHARSET);
        }
        let bold = o.bold == 2 || (o.bold == 1 && cell.val % 2 == 0);
        if bold {
            attron(A_BOLD);
        }
        if cell.val == BLANK {
            addch(b' ' as Chtype);
        } else if o.lambda && cell.val != SPACE {
            addstr(c"λ");
        } else {
            put_glyph(cell.val, look);
        }
        if bold {
            attroff(A_BOLD);
        }
        if look.alt {
            attroff(A_ALTCHARSET);
        }
    }
    attroff(color);
}

fn draw_lock_banner() {
    let row = lines() / 2;
    let col = cols() / 2 - 10;
    mv(row - 1, col);
    for _ in 0..20 {
        addch(b' ' as Chtype);
    }
    mv(row, col);
    addstr(c"  Computer locked.  ");
    mv(row + 1, col);
    for _ in 0..20 {
        addch(b' ' as Chtype);
    }
}

fn handle_key(key: i32, o: &mut Options, pause: &mut bool) {
    let Ok(key) = u8::try_from(key) else { return };
    let color = match key {
        b'!' => Some(COLOR_RED),
        b'@' => Some(COLOR_GREEN),
        b'#' => Some(COLOR_YELLOW),
        b'$' => Some(COLOR_BLUE),
        b'%' => Some(COLOR_MAGENTA),
        b'^' => Some(COLOR_CYAN),
        b'&' => Some(COLOR_WHITE),
        _ => None,
    };
    if let Some(color) = color {
        o.mcolor = color;
        o.rainbow = false;
        return;
    }
    match key {
        b'0'..=b'9' => o.update = (key - b'0') as i32,
        b'q' => {
            if !o.lock {
                finish();
            }
        }
        b'a' => o.asynch = !o.asynch,
        b'b' => o.bold = 1,
        b'B' => o.bold = 2,
        b'n' => o.bold = 0,
        b'L' => o.lock = true,
        b'm' => o.lambda = !o.lambda,
        b'r' => o.rainbow = true,
        b'p' | b'P' => *pause = !*pause,
        // Extras.
        b'g' => o.gradient = !o.gradient,
        b'G' => o.glitch = !o.glitch,
        b'k' => o.katakana = !o.katakana,
        _ => {}
    }
}

fn main() {
    let started = Instant::now();
    unsafe {
        srand(time(null_mut()) as c_uint);
        setlocale(sys::LC_ALL, c"".as_ptr());
    }
    let mut o = parse_args();

    if o.force && std::env::var_os("TERM").is_none_or(|term| term != "linux") {
        // Safe: no other threads exist.
        unsafe { std::env::set_var("TERM", "linux") };
    }

    unsafe {
        initscr();
        savetty();
        nonl();
        cbreak();
        noecho();
        wtimeout(stdscr, 0);
        leaveok(stdscr, true);
        curs_set(0);
        signal(SIGINT, sighandler);
        signal(SIGQUIT, sighandler);
        signal(SIGWINCH, sighandler);
        signal(sys::SIGTSTP, sighandler);
    }

    // The original was built without setfont/consolechars support, so its
    // Linux console mode only ever reports this error.
    if o.console {
        c_die(" Unable to use both \"setfont\" and \"consolechars\".\n");
    }

    // Always set up the fade pairs if the terminal can, so `g` works at
    // runtime even without `-g`.
    let gradient_ok = init_colors(true);

    let (first, last) = if o.classic {
        (12288, 12351)
    } else if o.xwindow {
        (166, 217)
    } else {
        (33, 123)
    };
    let base_glyphs = o.charset.clone().unwrap_or(Glyphs::Range { first, count: last - first });
    let katakana = Glyphs::katakana();

    let mut rng = Rng::new();
    let mut rain = Rain::new();
    let mut pause = false;
    let mut count = 0;

    loop {
        if o.timeout.is_some_and(|t| started.elapsed() >= t) {
            finish();
        }

        // Lock mode ignores every signal that would otherwise quit.
        let sig = SIGNAL_STATUS.load(Ordering::Relaxed);
        if (sig == SIGINT || sig == SIGQUIT) && !o.lock {
            finish();
        }
        if sig == SIGWINCH {
            if let Some(resized) = resize_screen() {
                rain = resized;
            }
            SIGNAL_STATUS.store(0, Ordering::Relaxed);
        } else if sig == sys::SIGTSTP && !o.lock {
            finish();
        }

        count += 1;
        if count > 4 {
            count = 1;
        }

        // getch also flushes the previous frame to the terminal.
        let key = getch();
        if key != ERR {
            if o.screensaver {
                replay_keys_and_finish(key);
            }
            handle_key(key, &mut o, &mut pause);
        }

        let glyphs = if o.katakana { &katakana } else { &base_glyphs };
        let look = Look { alt: o.xwindow, wide: glyphs.wide() };
        let gradient = o.gradient && gradient_ok;

        let lines = lines();
        let rows = lines.max(1) as usize;
        // Screen row r shows matrix row r + 1, or row r in old-style mode.
        let row_offset = if o.oldstyle { 0 } else { 1 };
        for j in (0..rain.cols).step_by(2) {
            if (count > rain.updates[j] || !o.asynch) && !pause {
                if o.oldstyle {
                    rain.step_oldstyle(j, glyphs);
                } else {
                    rain.step(j, glyphs);
                }
            }
            let shades = gradient.then(|| rain.shades(j, rows, row_offset));
            for row in 0..rows {
                mv(row as i32, j as i32);
                let cell = rain.at(row + row_offset, j);
                if o.glitch && !cell.is_head && cell.val > 1 && cell.val != SPACE && rng.below(40) == 0
                {
                    cell.val = glyphs.pick(&mut rng);
                }
                let cell = *cell;
                draw_cell(cell, &mut o, look, shades.as_ref().map(|s| s[row]));
            }
        }

        if o.lock {
            draw_lock_banner();
        }

        unsafe { napms(o.update * 10) };
    }
}
