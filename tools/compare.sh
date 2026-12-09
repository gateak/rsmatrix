#!/bin/bash
# Run original cmatrix and the Rust port in identical ptys with the same
# time() seed, then report whether the port's output matches byte for byte
# (up to the length of the shorter capture, since frame timing differs).
S="$(cd "$(dirname "$0")" && pwd)"
PORT="$1"; shift
SECS="${SECS:-1.5}"
mkdir -p ${OUT:-/tmp/cmatrix-cmp}
fail=0
for flags in "" "-o" "-a" "-b" "-B" "-n" "-r" "-m" "-x" "-c" "-u 0" "-L" "-a -B -m" "-o -b -C red" "-C cyan -u 1"; do
  tag=$(echo "x$flags" | tr -c 'a-zA-Z0-9' '_')
  python3 -I "$S/ptyrun.py" 24 80 "$SECS" q ${OUT:-/tmp/cmatrix-cmp}/o$tag.bin cmatrix $flags -- ${OUT:-/tmp/cmatrix-cmp}/r$tag.bin "$PORT" $flags >/dev/null
  python3 -I - "${OUT:-/tmp/cmatrix-cmp}/o$tag.bin" "${OUT:-/tmp/cmatrix-cmp}/r$tag.bin" "$flags" <<'EOF' || fail=1
import sys
EXIT = b"\x1b[?12l\x1b[?25h"  # curs_set(1) in finish(): start of teardown
def frames(p):
    d = open(p, "rb").read()
    k = d.rfind(EXIT)
    return d[:k] if k > 0 else d, k > 0
(a, ea), (b, eb) = frames(sys.argv[1]), frames(sys.argv[2])
n = min(len(a), len(b))
i = next((k for k in range(n) if a[k] != b[k]), n)
ok = i == n and n > 2000 and ea == eb  # -L: neither should quit on 'q'
print(f"{'MATCH' if ok else 'DIFF '} [{sys.argv[3] or 'default'}] orig={len(a)} port={len(b)} common_prefix={i}")
if not ok:
    print("   orig:", a[max(0,i-60):i+60])
    print("   port:", b[max(0,i-60):i+60])
    sys.exit(1)
EOF
done
exit $fail
