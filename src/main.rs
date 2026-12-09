//! rsmatrix: cmatrix 2.0 in Rust.
//!
//! Reconstructed from the Ghidra decompilation in `ghidra/decompiled.c`.
//! Built with the `ncurses` feature and no extra flags, it makes the same
//! libc and ncurses calls in the same order as the original, so with the
//! same `srand` seed it writes the same bytes to the terminal. The default
//! crossterm build draws the same screens through a pure-Rust terminal layer.
//!
//! The extras (`-k -S -g -G -t -M`) draw from their own RNG and never call
//! `rand()`, so the rain itself is unchanged when they are on.

mod movie;
mod term;

use std::ffi::{c_int, c_uint};
use std::process::exit;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use term::{
    A_ALTCHARSET, A_BOLD, COLOR_BLACK, COLOR_BLUE, COLOR_CYAN, COLOR_GREEN, COLOR_MAGENTA,
    COLOR_RED, COLOR_WHITE, COLOR_YELLOW, Chtype, ERR, SIGINT, SIGQUIT, SIGTSTP, SIGWINCH,
    addch, addstr, attroff, attron, color_pair, getch, lines, cols, mv,
};

unsafe extern "C" {
    fn rand() -> c_int;
    fn srand(seed: c_uint);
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

    /// A number in `0.0 .. 1.0`.
    fn unit(&mut self) -> f32 {
        self.below(1 << 24) as f32 / (1 << 24) as f32
    }
}

/// C `atoi`: optional leading whitespace and sign, then digits up to the
/// first non-digit; no digits gives 0.
fn atoi(text: &str) -> i32 {
    let text = text.trim_start();
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let n = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0i64, |n, d| n.saturating_mul(10).saturating_add((d - b'0') as i64));
    (if negative { -n } else { n }) as i32
}

/// POSIX `getopt` with `opterr = 0`, as macOS implements it: flags can be
/// bundled (`-ab`), an option's argument can be attached (`-u0`) or the next
/// word (`-u 0`), and parsing stops at `--` or the first non-option word.
/// Unknown options and missing arguments come back as `'?'`.
struct GetOpt<'a> {
    args: &'a [String],
    spec: &'a str,
    index: usize,
    offset: usize,
}

impl<'a> GetOpt<'a> {
    fn new(args: &'a [String], spec: &'a str) -> GetOpt<'a> {
        GetOpt { args, spec, index: 1, offset: 0 }
    }

    fn next_word(&mut self) {
        self.index += 1;
        self.offset = 0;
    }
}

impl Iterator for GetOpt<'_> {
    type Item = (char, Option<String>);

    fn next(&mut self) -> Option<Self::Item> {
        let args = self.args;
        if self.offset == 0 {
            let word = args.get(self.index)?;
            if word == "--" {
                self.index += 1;
                return None;
            }
            if !word.starts_with('-') || word == "-" {
                return None;
            }
            self.offset = 1;
        }

        let word = &args[self.index];
        let opt = word[self.offset..].chars().next()?;
        self.offset += opt.len_utf8();
        let rest = &word[self.offset..];

        let takes_arg = match self.spec.find(opt) {
            Some(i) if opt != ':' => self.spec[i + 1..].starts_with(':'),
            _ => {
                if rest.is_empty() {
                    self.next_word();
                }
                return Some(('?', None));
            }
        };
        if !takes_arg {
            if rest.is_empty() {
                self.next_word();
            }
            return Some((opt, None));
        }

        let value = if rest.is_empty() {
            self.next_word();
            args.get(self.index).cloned()
        } else {
            Some(rest.to_string())
        };
        self.next_word();
        Some(value.map_or(('?', None), |v| (opt, Some(v))))
    }
}

fn finish() -> ! {
    term::end();
    exit(0);
}

/// Like the original, this exits with status 0.
pub(crate) fn c_die(msg: &str) -> ! {
    term::end();
    eprint!("{msg}");
    exit(0);
}

fn usage() {
    println!(" Usage: rsmatrix -[abBcfhlsmVx] [-u delay] [-C color]");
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
    println!(" -M, --movie: Closer to the film: still characters lit by falling");
    println!("     streams that fade, white heads, shimmer (24-bit color, key: M)");
}

fn version() {
    println!(" rsmatrix {} ({} backend)", env!("CARGO_PKG_VERSION"), term::BACKEND);
    println!(" A Rust port of CMatrix 2.0 by Abishek V Ashok");
    println!(" https://github.com/abishekvashok/cmatrix");
}

// ------------------------------------------------------------------ glyphs

/// The characters the rain is drawn from.
#[derive(Clone)]
enum Glyphs {
    /// `first .. first + count`, drawn with `addch` as in the original.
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

    /// Katakana and digits plus the few Latin letters and symbols seen in the
    /// film's code.
    fn film() -> Glyphs {
        let Glyphs::Set(mut set) = Glyphs::katakana() else { unreachable!() };
        set.extend("Z:.\"=*+-<>¦|".chars().map(|c| c as i32));
        Glyphs::Set(set)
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
    movie: bool,
}

fn parse_color(name: &str) -> Option<i32> {
    const COLORS: [(&str, i32); 8] = [
        ("green", COLOR_GREEN),
        ("red", COLOR_RED),
        ("blue", COLOR_BLUE),
        ("white", COLOR_WHITE),
        ("yellow", COLOR_YELLOW),
        ("cyan", COLOR_CYAN),
        ("magenta", COLOR_MAGENTA),
        ("black", COLOR_BLACK),
    ];
    COLORS.iter().find(|(n, _)| name.eq_ignore_ascii_case(n)).map(|&(_, c)| c)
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
        movie: false,
    };

    let mut args: Vec<String> =
        std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    // The one long option, as an alias for -M (only before a `--`).
    for arg in args.iter_mut().skip(1).take_while(|a| *a != "--") {
        if arg == "--movie" {
            *arg = "-M".into();
        }
    }
    for (opt, value) in GetOpt::new(&args, "abBcfhlLnrosmxVu:C:kgGS:t:M") {
        let value = value.unwrap_or_default();
        match opt {
            'a' => o.asynch = true,
            'b' => {
                if o.bold != 2 {
                    o.bold = 1;
                }
            }
            'B' => o.bold = 2,
            'c' => o.classic = true,
            'f' => o.force = true,
            'l' => o.console = true,
            'L' => o.lock = true,
            'm' => o.lambda = true,
            'n' => o.bold = -1,
            'o' => o.oldstyle = true,
            'r' => o.rainbow = true,
            's' => o.screensaver = true,
            'x' => o.xwindow = true,
            'u' => o.update = atoi(&value),
            'C' => {
                o.mcolor = parse_color(&value).unwrap_or_else(|| {
                    c_die(
                        " Invalid color selection\n Valid colors are green, red, blue, \
                         white, yellow, cyan, magenta and black.\n",
                    )
                });
            }
            'k' => o.katakana = true,
            'g' => o.gradient = true,
            'G' => o.glitch = true,
            'M' => o.movie = true,
            'S' => {
                o.charset = Some(Glyphs::from_user(&value).unwrap_or_else(|| {
                    c_die(" -S needs at least one visible character.\n")
                }));
            }
            't' => {
                let secs = value.trim().parse::<f64>().ok().filter(|s| *s > 0.0);
                let secs = secs.unwrap_or_else(|| c_die(" -t needs a number of seconds.\n"));
                o.timeout = Some(Duration::from_secs_f64(secs));
            }
            'V' => {
                version();
                exit(0);
            }
            'h' | '?' => {
                usage();
                exit(0);
            }
            _ => {}
        }
    }
    o
}

// ------------------------------------------------------------------- screen

const GRADIENT_STEPS: usize = 5;
const GRADIENT_FIRST_PAIR: i32 = 8;

/// xterm-256 shades for each base color, brightest first. Black has none.
const GRADIENTS: [[i16; GRADIENT_STEPS]; 8] = [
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

struct Colors {
    /// The 256-color fade pairs are set up.
    gradient: bool,
    /// Background for color pairs: -1 is the terminal's own.
    bg: i16,
}

/// Set up the original's color pairs. When `gradient` is asked for and the
/// terminal has 256 colors, also set up the fade pairs.
fn init_colors(gradient: bool) -> Colors {
    let none = Colors { gradient: false, bg: -1 };
    if !term::has_colors() {
        return none;
    }
    term::start_color();
    // Use the terminal's own background where it lets us.
    let bg: i16 = if term::use_default_colors() != ERR {
        term::init_pair(COLOR_BLACK as i16, -1, -1);
        -1
    } else {
        term::init_pair(COLOR_BLACK as i16, COLOR_BLACK as i16, COLOR_BLACK as i16);
        COLOR_BLACK as i16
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
        term::init_pair(color as i16, color as i16, bg);
    }

    let last_pair = gradient_pair(COLOR_WHITE, GRADIENT_STEPS as u8 - 1);
    if !gradient || term::colors() < 256 || term::color_pairs() <= last_pair {
        return Colors { gradient: false, bg };
    }
    for color in COLOR_RED..=COLOR_WHITE {
        for (shade, &fg) in GRADIENTS[color as usize].iter().enumerate() {
            term::init_pair(gradient_pair(color, shade as u8) as i16, fg, bg);
        }
    }
    Colors { gradient: true, bg }
}

/// Screensaver mode: push the keys that woke us back into the terminal's
/// input queue so the shell still receives them, then quit.
fn replay_keys_and_finish(first: i32) -> ! {
    let mut keys = Vec::new();
    let mut key = first;
    while key != ERR {
        keys.push(key as u8);
        key = getch();
    }
    term::push_input(&keys);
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
        term::add_wide(val);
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
        b'M' => o.movie = !o.movie,
        _ => {}
    }
}

fn main() {
    let started = Instant::now();
    // srand(time(NULL)): the same seed the original uses.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    unsafe { srand(now as c_uint) };
    term::pre_init();
    let mut o = parse_args();

    if o.force && std::env::var_os("TERM").is_none_or(|term| term != "linux") {
        // Safe: no other threads exist.
        unsafe { std::env::set_var("TERM", "linux") };
    }

    term::start();

    // The original was built without setfont/consolechars support, so its
    // Linux console mode only ever reports this error.
    if o.console {
        c_die(" Unable to use both \"setfont\" and \"consolechars\".\n");
    }

    // Always set up the fade pairs if the terminal can, so `g` works at
    // runtime even without `-g`.
    let colors = init_colors(true);
    let paint = if term::truecolor() {
        movie::Paint::Rgb
    } else if colors.gradient && term::color_pairs() > movie::LAST_PAIR {
        movie::Paint::Pairs(colors.bg)
    } else {
        movie::Paint::Basic
    };

    let (first, last) = if o.classic {
        (12288, 12351)
    } else if o.xwindow {
        (166, 217)
    } else {
        (33, 123)
    };
    let base_glyphs = o.charset.clone().unwrap_or(Glyphs::Range { first, count: last - first });
    let katakana = Glyphs::katakana();
    let film_glyphs = o.charset.clone().unwrap_or_else(Glyphs::film);

    let mut rng = Rng::new();
    let mut rain = Rain::new();
    // Made when movie mode first draws, and again after a resize.
    let mut film: Option<movie::Movie> = None;
    let mut was_movie = o.movie;
    let mut pause = false;
    let mut count = 0;

    loop {
        if o.timeout.is_some_and(|t| started.elapsed() >= t) {
            finish();
        }

        // Lock mode ignores every signal that would otherwise quit.
        let sig = term::signal_status();
        if (sig == SIGINT || sig == SIGQUIT) && !o.lock {
            finish();
        }
        if sig == SIGWINCH {
            if term::resize() {
                rain = Rain::new();
                film = None;
                term::clear_refresh();
            }
            term::set_signal_status(0);
        } else if sig == SIGTSTP && !o.lock {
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

        if o.movie != was_movie {
            was_movie = o.movie;
            term::clear_refresh();
        }
        if o.movie {
            let rows = lines().max(1) as usize;
            let film = film.get_or_insert_with(|| {
                movie::Movie::new(rows, rain.cols, &film_glyphs, &mut rng)
            });
            if !pause {
                film.step(&film_glyphs, &mut rng);
            }
            film.draw(o.mcolor, paint);
            if o.lock {
                draw_lock_banner();
            }
            term::napms(o.update * 10);
            continue;
        }

        let glyphs = if o.katakana { &katakana } else { &base_glyphs };
        let look = Look { alt: o.xwindow, wide: glyphs.wide() };
        let gradient = o.gradient && colors.gradient;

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

        term::napms(o.update * 10);
    }
}
