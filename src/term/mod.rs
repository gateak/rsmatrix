//! Terminal backends behind one small curses-style interface.
//!
//! The default backend is crossterm, which is pure Rust and also runs on
//! Windows. The `ncurses` feature switches to the system ncurses, the
//! library the original cmatrix uses, which makes the output byte-identical
//! to it.

use std::sync::atomic::{AtomicI32, Ordering};

#[cfg(all(feature = "ncurses", not(unix)))]
compile_error!("the ncurses backend needs a Unix system");

#[cfg(feature = "ncurses")]
mod curses;
#[cfg(feature = "ncurses")]
pub use curses::*;

#[cfg(all(feature = "crossterm", not(feature = "ncurses")))]
mod cross;
#[cfg(all(feature = "crossterm", not(feature = "ncurses")))]
pub use cross::*;

#[cfg(not(any(feature = "crossterm", feature = "ncurses")))]
compile_error!("enable the `crossterm` or `ncurses` feature");

/// A character plus attribute bits, laid out as ncurses lays out `chtype`.
pub type Chtype = u32;

pub const ERR: i32 = -1;
pub const A_BOLD: Chtype = 0x20_0000;
pub const A_ALTCHARSET: Chtype = 0x40_0000;

pub const COLOR_BLACK: i32 = 0;
pub const COLOR_RED: i32 = 1;
pub const COLOR_GREEN: i32 = 2;
pub const COLOR_YELLOW: i32 = 3;
pub const COLOR_BLUE: i32 = 4;
pub const COLOR_MAGENTA: i32 = 5;
pub const COLOR_CYAN: i32 = 6;
pub const COLOR_WHITE: i32 = 7;

pub fn color_pair(n: i32) -> Chtype {
    (n as Chtype) << 8
}

// Signal numbers. On Windows there are no signals; the crossterm backend
// raises these codes itself for Ctrl-C, Ctrl-\, Ctrl-Z and resizes.
pub const SIGINT: i32 = 2;
pub const SIGQUIT: i32 = 3;
pub const SIGWINCH: i32 = 28;
#[cfg(target_os = "linux")]
pub const SIGTSTP: i32 = 20;
#[cfg(not(target_os = "linux"))]
pub const SIGTSTP: i32 = 18;

static SIGNAL_STATUS: AtomicI32 = AtomicI32::new(0);

/// The last signal received, or 0. Only a resize is ever cleared.
pub fn signal_status() -> i32 {
    SIGNAL_STATUS.load(Ordering::Relaxed)
}

pub fn set_signal_status(sig: i32) {
    SIGNAL_STATUS.store(sig, Ordering::Relaxed);
}

/// Push bytes into the terminal's input queue so the shell receives them
/// (screensaver mode hands back the keys that woke it).
pub fn push_input(keys: &[u8]) {
    #[cfg(unix)]
    unix::push_input(keys);
    #[cfg(not(unix))]
    let _ = keys;
}

#[cfg(unix)]
pub(crate) mod unix {
    use std::ffi::{c_int, c_ulong};

    unsafe extern "C" {
        fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
        pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    extern "C" fn handler(sig: c_int) {
        super::set_signal_status(sig);
    }

    /// Record these signals in `signal_status` instead of dying.
    pub fn catch(signals: &[i32]) {
        for &sig in signals {
            unsafe { signal(sig, handler) };
        }
    }

    #[cfg(target_os = "macos")]
    const TIOCSTI: c_ulong = 0x8001_7472;
    #[cfg(target_os = "linux")]
    const TIOCSTI: c_ulong = 0x5412;

    pub fn push_input(keys: &[u8]) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        for key in keys {
            unsafe { ioctl(0, TIOCSTI, key as *const u8) };
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let _ = keys;
    }
}
