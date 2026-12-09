# rsmatrix

![rsmatrix --movie: katakana streams fading from white heads to dark green](screenshots/movie.png)

A Rust port of `cmatrix` 2.0, rebuilt from a Ghidra decompilation of the
Homebrew arm64 binary (`/opt/homebrew/Cellar/cmatrix/2.0/bin/cmatrix`). It
was written from the decompiled code alone, not from upstream source.

It has two terminal backends:

- **crossterm** (the default) is pure Rust and needs no C library.
- **ncurses** links the system ncurses (`libncurses.5.4.dylib`), the same
  library the original uses. With no extra flags it writes the **same bytes**
  to the terminal as the original, given the same `srand(time(NULL))` seed.

Both backends draw the same screens from the same seed.

## Build and run

```bash
cargo build --release
./target/release/rsmatrix
./target/release/rsmatrix -k -g -G
./target/release/rsmatrix --movie
```

The ncurses build, for the byte-identical mode:

```bash
cargo build --release --no-default-features --features ncurses --target-dir target/ncurses
./target/ncurses/release/rsmatrix
```

## Extras

| Flag | Key | What it does |
|---|---|---|
| `-k` | `k` | Half-width katakana and digits, like the film |
| `-S chars` | | Rain any characters you give it, e.g. `-S 01` for binary rain |
| `-g` | `g` | Trails fade from bright to dark (needs a 256-color terminal) |
| `-G` | `G` | Glitch: characters inside trails keep changing |
| `-t secs` | | Exit by itself after this many seconds |
| `-M`, `--movie` | `M` | Rain closer to the film's (see below) |

![rsmatrix -k -g -G: classic rain with katakana, gradient trails and glitch](screenshots/katakana-gradient-glitch.png)

The extras use their own RNG and never call libc `rand()`, so the rain keeps
the same shape when they are on. `tools/feature_test.py` replays captured
frames and checks that the blank/non-blank pattern on each frame matches the
default run.

### Movie mode

`--movie` replaces cmatrix's rain with a different model:

- Characters stay where they are, and falling streams light them up. Each
  cell fades out over 24 steps after a stream's head passes.
- The head is near white, and the cells right behind it are pale green.
- Lit characters change now and then, and the head flickers.
- Each stream has its own speed, trail length and gap.
- It uses half-width katakana, digits and a few symbols from the film
  (`Z : . " = * + - < > ¦ |`). `-S` replaces that set.

The colors depend on the terminal. With `COLORTERM=truecolor` (or `24bit`)
the crossterm build uses 24-bit color. Otherwise, in a 256-color terminal
both builds use the nearest xterm-256 colors, which give fewer and brighter
shades. With 8 colors, only white, bold green and green are available.
`-C` and the color keys change the hue, and `-u`, `p`, `-L`, `-s` and `-t`
work as usual. The other drawing options (`-a -b -B -o -r -m -g -G -k -c
-x`) do not apply.

The terminal can't mirror the characters as the film does, or make them
glow.

In 24-bit color it sends about 12 KB per frame at 110×36, about 2.5 times
the 256-color mode. The picture at the top is a frame from a capture
(`screenshots/movie.html`).

All original flags and keys work as before: `-abBcfhlLnorsmxV -u -C`, and
the keys `q a b B n m r p P L 0-9 ! @ # $ % ^ &`.

## The crossterm backend

`src/term/cross.rs` is a small curses emulation with the calls the program
uses (`mv`, `addch`, `attron`, `getch` and so on). Drawing goes into a
screen buffer, and each frame sends only the cells that changed, which is
what ncurses' `refresh()` does. Because the rain code is shared, both builds
make the same `rand()` calls and draw the same screens.

Where it differs from the ncurses build:

- **Ctrl-C, Ctrl-\ and Ctrl-Z** arrive as keys in raw mode. The backend maps
  them to SIGINT, SIGQUIT and SIGTSTP, so they quit (or are ignored in lock
  mode) as before.
- **`-c` shows real characters.** It prints U+3000–U+303F as Unicode instead
  of the control characters ncurses turns them into.
- **`-x` prints Latin-1 characters** instead of the alternate character set.
- **It sends 13–42% fewer bytes per frame in most modes,** but about 3.4×
  more with `-o`. Old-style mode shifts whole columns down every frame, and
  ncurses scrolls them with terminal commands, while this backend repaints
  the changed cells.
- **On Unix it still catches SIGINT, SIGQUIT and SIGTSTP from `kill`,** so
  the terminal is restored however the program is stopped. It also restores
  the terminal if the program panics.

### Performance

Measured on an Apple Silicon Mac in an 80×24 pseudo-terminal, three runs
each:

| | Original cmatrix | crossterm build |
|---|---|---|
| CPU at the default speed (`-u 4`) | 1.3% | 0.3% |
| Instructions over 6 s at `-u 4` | ~350M | ~85M |
| Peak memory (resident set size) | ~1.90 MB | ~1.87 MB |
| Memory footprint | ~1.46 MB | ~1.21 MB |
| Bytes per frame (default / `-g` / `-o`) | 1569 / 4099 / 831 | 1102 / 2379 / 2784 |
| Linked libraries | ncurses, libSystem | libSystem, libiconv |
| Binary size | 37 KB | 654 KB |

At full speed (`-u 0`) the original runs at about 96% CPU, while the
crossterm build runs at about 67% and spends the rest waiting for the
terminal to accept its output.

Ctrl-Z occasionally fails to quit the original cmatrix and the ncurses build
(about 1 run in 15 under `tools/behavior_test.py`). The crossterm build
never missed it in testing.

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

- `src/main.rs`: the rain, options and drawing.
- `src/movie.rs`: movie mode.
- `src/term/mod.rs`: the backend interface, shared constants and signals.
- `src/term/cross.rs`, `src/term/curses.rs`: the two backends.
- `ghidra/decompiled.c`: Ghidra 12.2 output for every function.
- `ghidra/DecompileAll.java`: the headless script that produced it.
- `screenshots/`: frames rendered from real captures.

## Tests

The scripts drive the program in a pseudo-terminal. `tools/vt.py` is a
small terminal emulator that replays the output into screens frame by frame.

| Script | Checks |
|---|---|
| `tools/compare.sh NCURSES_BIN` | The ncurses build is byte-identical to `cmatrix` (15 flag combinations) |
| `tools/backend_test.py NCURSES_BIN CROSSTERM_BIN` | Both builds draw identical screens, cell by cell (15 combinations) |
| `tools/feature_test.py BIN` | The extras work and leave the rain's shape unchanged; movie mode's shades, heads, glyphs and `M` key |
| `tools/behavior_test.py BIN...` | Quit keys, lock mode, screensaver mode, `kill -INT` and resizing |

To re-run the decompilation:

```bash
JAVA_HOME=/opt/homebrew/opt/openjdk@25/libexec/openjdk.jdk/Contents/Home \
  /opt/homebrew/Cellar/ghidra/12.2/libexec/support/analyzeHeadless /tmp/gproj cmatrix \
  -import /opt/homebrew/Cellar/cmatrix/2.0/bin/cmatrix -overwrite \
  -scriptPath ghidra -postScript DecompileAll.java ghidra
```

Only macOS arm64 has been tested. The crossterm build should also run on
Linux and Windows, and the ncurses build on Linux, but neither has been
built or run there yet.

## License

GPL-3.0-or-later, the same license as cmatrix, since this is a derived work.
Original cmatrix by Abishek V Ashok and contributors:
<https://github.com/abishekvashok/cmatrix>.
