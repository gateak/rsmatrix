"""Check that the crossterm build draws the same screens as the ncurses
build: run both with the same seed, replay each capture through vt.py, and
compare every cell (character, color, bold) frame by frame.

usage: python3 -I tools/backend_test.py NCURSES_BIN CROSSTERM_BIN
"""
import json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)  # for vt.py (we run with -I)
import vt

NCURSES, CROSS = sys.argv[1], sys.argv[2]
OUT = os.environ.get("OUT", "/tmp/cmatrix-backend")
os.makedirs(OUT, exist_ok=True)

# -c and -x are left out on purpose: ncurses mangles their code points (see
# README), while crossterm prints them as real characters. -G is left out
# because each process seeds its own glitch RNG.
CASES = ["", "-b", "-B", "-n", "-r", "-m", "-a", "-o", "-L", "-k", "-g", "-S 01",
         "-C red -b", "-a -B -m", "-k -g -C cyan"]


def screens(name):
    with open(os.path.join(OUT, name + ".bin.chunks.json")) as f:
        chunks = [(t, bytes.fromhex(h)) for t, h in json.load(f)]
    return list(vt.frames(chunks, 24, 80))


def visible(screen):
    """Each cell as shown: a space looks the same whatever its color."""
    return [[(" ", None, False) if c[0] == " " else c for c in row] for row in screen.grid]


fails = 0
for flags in CASES:
    tag = "x" + "".join(ch if ch.isalnum() else "_" for ch in flags)
    args = flags.split()
    subprocess.run(
        ["python3", "-I", os.path.join(HERE, "ptyrun.py"), "24", "80", "2", "q",
         os.path.join(OUT, f"n{tag}.bin"), NCURSES, *args, "--",
         os.path.join(OUT, f"c{tag}.bin"), CROSS, *args],
        check=True, capture_output=True)
    a, b = screens(f"n{tag}"), screens(f"c{tag}")
    last = min(len(a), len(b)) - 2
    bad = next((k for k in range(3, last) if visible(a[k]) != visible(b[k])), None)
    label = flags or "default"
    if last < 20:
        print(f"FAIL [{label}] only {last} frames")
        fails += 1
    elif bad is None:
        print(f"SAME [{label}] frames 3..{last - 1} identical (ncurses {len(a)}, crossterm {len(b)} frames)")
    else:
        fails += 1
        va, vb = visible(a[bad]), visible(b[bad])
        y, x = next((y, x) for y in range(24) for x in range(80) if va[y][x] != vb[y][x])
        print(f"DIFF [{label}] frame {bad}, row {y} col {x}: ncurses {va[y][x]} crossterm {vb[y][x]}")
        print("   ncurses  :", "".join(c[0] for c in va[y]))
        print("   crossterm:", "".join(c[0] for c in vb[y]))

print("ALL SAME" if not fails else f"{fails} FAILED")
sys.exit(1 if fails else 0)
