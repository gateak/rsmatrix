# cmatrix-rs

A Rust port of `cmatrix` 2.0, rebuilt from a Ghidra decompilation of the
Homebrew arm64 binary (`/opt/homebrew/Cellar/cmatrix/2.0/bin/cmatrix`). It
was written from the decompiled code alone, not from upstream source.

With no extra flags it writes the **same bytes** to the terminal as the
original, given the same `srand(time(NULL))` seed. `tools/compare.sh` checks
this for 15 flag combinations.

## Build and run

```bash
cargo build --release
./target/release/cmatrix-rs
./target/release/cmatrix-rs -k -g -G
```

It links the system ncurses (`libncurses.5.4.dylib`), the same library the
original uses. It has no crate dependencies.

## Extras

| Flag | Key | What it does |
|---|---|---|
| `-k` | `k` | Half-width katakana and digits, like the film |
| `-S chars` | | Rain any characters you give it, e.g. `-S 01` for binary rain |
| `-g` | `g` | Trails fade from bright to dark (needs a 256-color terminal) |
| `-G` | `G` | Glitch: characters inside trails keep changing |
| `-t secs` | | Exit by itself after this many seconds |

The extras use their own RNG and never call libc `rand()`, so the rain keeps
the same shape when they are on. `tools/feature_test.py` replays captured
frames and checks that the blank/non-blank pattern on each frame matches the
default run.

All original flags and keys work as before: `-abBcfhlLnorsmxV -u -C`, and
the keys `q a b B n m r p P L 0-9 ! @ # $ % ^ &`.

## Findings from the decompilation

These quirks are in the binary, and the port keeps them:

- **`-l` always fails.** The Homebrew build has no `setfont`/`consolechars`
  support, so `main` prints `Unable to use both "setfont" and "consolechars"`
  and exits.
- **Errors exit with status 0.** `c_die()` ends with `exit(0)`, and so does
  `-C badcolor`.
- **`-n` makes stream heads bold.** `-n` sets bold to `-1`, and the head
  drawing path only tests `bold != 0`.
- **`-o` prints NUL characters.** In old-style mode a new stream starts with
  a marker value of `0`. Only a cell flagged as a head draws that marker as
  `&`. Other cells pass it to `addch(0)`, so the terminal gets `^@`.
- **`-c` doesn't work on macOS.** It passes code points `0x3000–0x303F` to
  the narrow `waddch`, which cuts them down to control characters. Use `-k`
  for a working Japanese mode.
- **Division by zero doesn't crash.** On arm64, `rand() % 0` returns
  `rand()` instead of trapping. `rem()` copies this, so very small terminals
  behave the same.
- **A file descriptor leaks.** `resize_screen()` opens the tty on every
  SIGWINCH and never closes it. The port closes it, which doesn't change the
  output.
- Rainbow mode draws from the table `{green, blue, black, yellow, cyan,
  magenta}`, which is stored at `0x1000024b4`.

## Layout

- `src/main.rs`: the port.
- `ghidra/decompiled.c`: Ghidra 12.2 output for every function.
- `ghidra/DecompileAll.java`: the headless script that produced it.
- `tools/compare.sh PORT`: byte-for-byte comparison against `cmatrix`.
- `tools/feature_test.py PORT`: checks for the extras.
- `tools/ptyrun.py`, `tools/vt.py`: the pty runner and a small VT emulator
  that both scripts use.
- `screenshots/`: a frame rendered from a real capture.

To re-run the decompilation:

```bash
JAVA_HOME=/opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home \
  /opt/homebrew/Cellar/ghidra/12.2/libexec/support/analyzeHeadless /tmp/gproj cmatrix \
  -import /opt/homebrew/Cellar/cmatrix/2.0/bin/cmatrix -overwrite \
  -scriptPath ghidra -postScript DecompileAll.java ghidra
```

Only macOS arm64 has been tested. The Linux `cfg` constants are there, but
untested.

## License

GPL-3.0-or-later, the same license as cmatrix, since this is a derived work.
Original cmatrix by Abishek V Ashok and contributors:
<https://github.com/abishekvashok/cmatrix>.
