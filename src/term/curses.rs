//! The system ncurses: the same library and the same calls as the original,
//! so the bytes written to the terminal match it exactly.

use std::ffi::{CStr, c_char, c_int, c_short};
use std::ptr::null_mut;

use super::{Chtype, ERR, SIGINT, SIGQUIT, SIGTSTP, SIGWINCH, unix};

pub const BACKEND: &str = "ncurses";

#[cfg(target_os = "macos")]
mod sys {
    use std::ffi::{c_int, c_ulong};
    pub const TIOCGWINSZ: c_ulong = 0x4008_7468;
    pub const LC_ALL: c_int = 0;
}

#[cfg(target_os = "linux")]
mod sys {
    use std::ffi::{c_int, c_ulong};
    pub const TIOCGWINSZ: c_ulong = 0x5413;
    pub const LC_ALL: c_int = 6;
}

const O_RDWR: c_int = 2;

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

#[repr(C)]
struct Window {
    _opaque: [u8; 0],
}

/// `wchar_t` is 32 bits on both macOS and Linux.
type WChar = i32;

unsafe extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn ttyname(fd: c_int) -> *mut c_char;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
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
    fn start_color_() -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "use_default_colors$NCURSES60")]
    fn use_default_colors_() -> c_int;
    #[cfg_attr(target_os = "macos", link_name = "init_pair$NCURSES60")]
    fn init_pair_(pair: c_short, fg: c_short, bg: c_short) -> c_int;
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
    #[link_name = "has_colors"]
    fn has_colors_() -> bool;
    fn wmove(win: *mut Window, y: c_int, x: c_int) -> c_int;
    #[link_name = "napms"]
    fn napms_(ms: c_int) -> c_int;
}

// Everything below runs on the main thread only, and ncurses tolerates a
// null stdscr (it returns ERR), so these wrappers are sound.

pub fn pre_init() {
    unsafe { setlocale(sys::LC_ALL, c"".as_ptr()) };
}

pub fn start() {
    unsafe {
        initscr();
        savetty();
        nonl();
        cbreak();
        noecho();
        wtimeout(stdscr, 0);
        leaveok(stdscr, true);
        curs_set(0);
    }
    unix::catch(&[SIGINT, SIGQUIT, SIGWINCH, SIGTSTP]);
}

/// Restore the terminal. Like the original, this runs even before
/// `start()`, where every call is a harmless ERR.
pub fn end() {
    unsafe {
        curs_set(1);
        wclear(stdscr);
        wrefresh(stdscr);
        resetty();
        endwin();
    }
}

pub fn has_colors() -> bool {
    unsafe { has_colors_() }
}
pub fn start_color() {
    unsafe { start_color_() };
}
pub fn use_default_colors() -> i32 {
    unsafe { use_default_colors_() }
}
pub fn init_pair(pair: i16, fg: i16, bg: i16) {
    unsafe { init_pair_(pair, fg, bg) };
}
pub fn colors() -> i32 {
    unsafe { COLORS }
}
pub fn color_pairs() -> i32 {
    unsafe { COLOR_PAIRS }
}
/// 24-bit color isn't available through this ncurses API; callers fall
/// back to color pairs.
pub fn truecolor() -> bool {
    false
}
pub fn set_rgb(_rgb: Option<(u8, u8, u8)>) {}

pub fn lines() -> i32 {
    unsafe { LINES }
}
pub fn cols() -> i32 {
    unsafe { COLS }
}

pub fn mv(y: i32, x: i32) {
    unsafe { wmove(stdscr, y, x) };
}
pub fn addch(ch: Chtype) {
    unsafe { waddch(stdscr, ch) };
}
pub fn addstr(s: &CStr) {
    unsafe { waddnstr(stdscr, s.as_ptr(), -1) };
}
pub fn add_wide(ch: i32) {
    let s: [WChar; 2] = [ch, 0];
    unsafe { waddnwstr(stdscr, s.as_ptr(), -1) };
}
pub fn attron(attrs: Chtype) {
    unsafe { wattr_on(stdscr, attrs, null_mut()) };
}
pub fn attroff(attrs: Chtype) {
    unsafe { wattr_off(stdscr, attrs, null_mut()) };
}

/// Flush the frame to the terminal, then read a key without waiting.
pub fn getch() -> i32 {
    unsafe { wgetch(stdscr) }
}

pub fn napms(ms: i32) {
    unsafe { napms_(ms) };
}

/// Re-read the terminal size after SIGWINCH. Returns false if it could not
/// be read, in which case nothing changes.
pub fn resize() -> bool {
    let mut win = Winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    unsafe {
        let tty = ttyname(0);
        if tty.is_null() {
            return false;
        }
        let fd = open(tty, O_RDWR);
        if fd == -1 {
            return false;
        }
        let result = unix::ioctl(fd, sys::TIOCGWINSZ, &mut win as *mut Winsize);
        close(fd);
        if result == -1 {
            return false;
        }

        COLS = (win.ws_col as c_int).max(10);
        LINES = (win.ws_row as c_int).max(10);
        resizeterm(LINES, COLS);
        if wresize(stdscr, LINES, COLS) == ERR {
            crate::c_die("Cannot resize window!");
        }
    }
    true
}

pub fn clear_refresh() {
    unsafe {
        wclear(stdscr);
        wrefresh(stdscr);
    }
}
