#!/usr/bin/env python3
"""Run one or more commands in ptys of a fixed size, started at the same
wall-clock second (so srand(time(NULL)) seeds match), and save raw output.

usage: ptyrun.py ROWS COLS SECONDS KEYS OUT1 CMD1... [-- OUT2 CMD2...]
KEYS is sent after SECONDS (use "" for none); then the child gets 0.5s and SIGKILL.
"""
import fcntl, os, pty, select, signal, struct, sys, termios, time

rows, cols, secs, keys = int(sys.argv[1]), int(sys.argv[2]), float(sys.argv[3]), sys.argv[4]
jobs, cur = [], []
for a in sys.argv[5:]:
    if a == "--":
        jobs.append(cur); cur = []
    else:
        cur.append(a)
jobs.append(cur)

env = dict(os.environ, TERM="xterm-256color", LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")

# wait for the start of a fresh second so every child sees the same time()
now = time.time()
time.sleep(1.0 - (now - int(now)) + 0.05)

procs = []
for job in jobs:
    out, cmd = job[0], job[1:]
    pid, fd = pty.fork()
    if pid == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        os.execvpe(cmd[0], cmd, env)
    procs.append([pid, fd, out, bytearray(), True, []])

def pump(deadline):
    while time.time() < deadline:
        fds = [p[1] for p in procs if p[4]]
        if not fds:
            return
        r, _, _ = select.select(fds, [], [], 0.05)
        for p in procs:
            if p[1] in r:
                try:
                    d = os.read(p[1], 65536)
                except OSError:
                    d = b""
                if d:
                    p[3] += d
                    p[5].append((time.time(), d.hex()))
                else:
                    p[4] = False

pump(time.time() + secs)
if keys:
    for p in procs:
        if p[4]:
            os.write(p[1], keys.encode())
pump(time.time() + 0.5)
import json
for p in procs:
    try:
        os.kill(p[0], signal.SIGKILL)
    except ProcessLookupError:
        pass
# A dying process waits for its tty output to drain (macOS), so keep reading
# every pty until each child has been reaped.
status_of = {}
while len(status_of) < len(procs):
    for p in procs:
        if p[0] not in status_of:
            done, status = os.waitpid(p[0], os.WNOHANG)
            if done:
                status_of[p[0]] = status
    pump(time.time() + 0.02)
for pid, fd, out, buf, alive, chunks in procs:
    status = status_of[pid]
    open(out, "wb").write(buf)
    json.dump(chunks, open(out + ".chunks.json", "w"))
    print(f"{out}: {len(buf)} bytes, wait status {status}")
