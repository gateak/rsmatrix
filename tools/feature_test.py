"""Feature checks for cmatrix-rs. usage: python3 -I feature_test.py PORT"""
import json, os, subprocess, sys

S = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, S)  # for vt.py (we run with -I)
import vt

PORT = sys.argv[1]
OUT = os.environ.get("OUT", "/tmp/cmatrix-feat")
os.makedirs(OUT, exist_ok=True)
fails = []


def run(secs, keys, *jobs):
    """jobs: (name, [flags]) run together with the same seed."""
    cmd = ["python3", "-I", os.path.join(S, "ptyrun.py"), "24", "80", str(secs), keys]
    for k, (name, flags) in enumerate(jobs):
        if k:
            cmd.append("--")
        cmd += [os.path.join(OUT, name + ".bin"), PORT] + flags
    res = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    status = {}
    for line in res.splitlines():
        path, rest = line.split(":", 1)
        status[os.path.basename(path)[:-4]] = int(rest.rsplit(" ", 1)[1])
    return status


def load_frames(name):
    chunks = [(t, bytes.fromhex(h)) for t, h in json.load(open(os.path.join(OUT, name + ".bin.chunks.json")))]
    return list(vt.frames(chunks, 24, 80))


def check(cond, what):
    print(("PASS " if cond else "FAIL ") + what)
    if not cond:
        fails.append(what)


# 1. The extras must not change the rain: same seed -> same blank/non-blank
#    pattern on the same frame, whatever the glyphs and colors.
run(2.5, "", ("base", []), ("glitch", ["-G"]), ("grad", ["-g"]), ("kana", ["-k"]),
    ("bin", ["-S", "01"]), ("all", ["-k", "-g", "-G"]))
fr = {n: load_frames(n) for n in ["base", "glitch", "grad", "kana", "bin", "all"]}
N = min(len(f) for f in fr.values()) - 2
print(f"   frames captured: { {n: len(f) for n, f in fr.items()} }, comparing frame {N}")
check(N > 20, "enough frames captured")
for n in ["glitch", "grad", "kana", "bin", "all"]:
    same = all(fr[n][k].mask() == fr["base"][k].mask() for k in range(5, N))
    check(same, f"-{n}: rain shape identical to default on frames 5..{N}")

base, glitch = fr["base"][N].text(), fr["glitch"][N].text()
changed = sum(a != b for a, b in zip(base, glitch))
check(changed > 0, f"-G: glitch changed {changed} visible characters")

colors = {c[1] for row in fr["grad"][N].grid for c in row if c[0] != " "}
check(len(colors) >= 4, f"-g: {len(colors)} distinct colors on screen: {sorted(c for c in colors if c)}")

kana = [c for c in fr["kana"][N].text() if c not in " \n"]
in_set = all(0xFF66 <= ord(c) <= 0xFF9D or c.isdigit() for c in kana)
check(kana and in_set, f"-k: {len(kana)} glyphs, all katakana/digits")

bins = set(fr["bin"][N].text()) - {" ", "\n"}
check(bins <= {"0", "1"} and bins, f"-S 01: glyphs used {sorted(bins)}")

# 2. -t exits on its own.
st = run(5, "", ("timed", ["-k", "-t", "3.5"]))
data = open(os.path.join(OUT, "timed.bin"), "rb").read()
check(st["timed"] == 0 and b"\x1b[?1049l" in data, f"-t 3.5: exited by itself (wait status {st['timed']})")

# 3. Runtime 'g' turns the gradient on.
run(1.5, "g", ("key_g", []))
f = load_frames("key_g")
before = {c[1] for row in f[len(f) // 2].grid for c in row if c[0] != " "}
after = {c[1] for row in f[-1].grid for c in row if c[0] != " "}
check(len(after) > len(before), f"key g: colors {len(before)} -> {len(after)}")

# Snapshot of the full-feature look for a visual check.
open(os.path.join(OUT, "all_frame.html"), "w").write(fr["all"][N].html("cmatrix-rs -k -g -G"))
print("FAILED:" if fails else "ALL PASS", fails or "")
sys.exit(1 if fails else 0)
