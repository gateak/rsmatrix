"""Behavior checks run against each build: quitting keys, lock mode,
screensaver mode, an outside SIGINT, and resizing the terminal.

usage: python3 -I tools/behavior_test.py BIN [BIN...]
"""
import fcntl, os, pty, select, signal, struct, sys, termios, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)  # for vt.py (we run with -I)
import vt

ENV = dict(os.environ, TERM="xterm-256color", LANG="en_US.UTF-8", LC_ALL="en_US.UTF-8")
LEAVE_ALT_SCREEN = b"\x1b[?1049l"


def set_size(fd, rows, cols):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))


def run(binary, args, actions, rows=24, cols=80):
    """Run in a pty, perform (seconds, kind, value) actions, then give the
    program 1s to exit by itself. Returns (exit code or None if it had to be
    killed, output bytes)."""
    pid, fd = pty.fork()
    if pid == 0:
        set_size(0, rows, cols)
        os.execvpe(binary, [binary, *args], ENV)
    out = bytearray()
    start = time.time()

    def pump(until):
        while time.time() < until:
            r, _, _ = select.select([fd], [], [], 0.02)
            if r:
                try:
                    data = os.read(fd, 65536)
                except OSError:
                    return
                out.extend(data)

    def reaped():
        done, status = os.waitpid(pid, os.WNOHANG)
        return os.waitstatus_to_exitcode(status) if done else None

    for at, kind, value in actions:
        pump(start + at)
        if kind == "keys":
            os.write(fd, value)
        elif kind == "resize":
            set_size(fd, *value)
        elif kind == "signal":
            os.kill(pid, value)

    deadline = time.time() + 1.0
    while time.time() < deadline:
        pump(time.time() + 0.05)
        code = reaped()
        if code is not None:
            return code, bytes(out)
    os.kill(pid, signal.SIGKILL)
    while reaped() is None:  # keep draining so the dying process can exit
        pump(time.time() + 0.05)
    return None, bytes(out)


fails = 0


def check(cond, what):
    global fails
    print(("  PASS " if cond else "  FAIL ") + what)
    fails += not cond


def exited_cleanly(result):
    code, out = result
    return code == 0 and LEAVE_ALT_SCREEN in out


for binary in sys.argv[1:]:
    print(binary)
    for key, name in [(b"q", "q"), (b"\x03", "Ctrl-C"), (b"\x1c", "Ctrl-\\")]:
        check(exited_cleanly(run(binary, [], [(1.0, "keys", key)])), f"{name} quits and restores the terminal")

    # ncurses builds, the original cmatrix included, now and then miss a
    # Ctrl-Z (about 1 run in 15 here), so allow retries and say when needed.
    misses = []
    for _ in range(3):
        code, out = run(binary, [], [(1.0, "keys", b"\x1a")])
        if exited_cleanly((code, out)):
            break
        misses.append("still running" if code is None else f"exit {code}")
    note = f" (missed {len(misses)}x: {', '.join(misses)})" if misses else ""
    check(len(misses) < 3, f"Ctrl-Z quits and restores the terminal{note}")

    code, _ = run(binary, ["-L"], [(1.0, "keys", b"q\x03\x1c\x1a")])
    check(code is None, "lock mode (-L) ignores q, Ctrl-C, Ctrl-\\ and Ctrl-Z")

    check(exited_cleanly(run(binary, ["-s"], [(1.0, "keys", b"x")])), "screensaver mode (-s) quits on any key")

    check(exited_cleanly(run(binary, [], [(1.0, "signal", signal.SIGINT)])),
          "kill -INT from outside quits and restores the terminal")

    code, out = run(binary, [], [(1.0, "resize", (30, 100)), (2.5, "keys", b"q")])
    # Both builds start teardown by showing the cursor again; ncurses then
    # clears the screen, so look at the last frame before that.
    end = out.rfind(b"\x1b[?25h")
    screen = vt.Screen(30, 100)
    screen.feed(out[:end] if end > 0 else out)
    wide = any(screen.grid[y][x][0] != " " for y in range(30) for x in range(80, 100))
    tall = any(screen.grid[y][x][0] != " " for y in range(24, 30) for x in range(100))
    check(code == 0 and wide and tall, "resizing to 100x30 redraws the rain over the new area")

print("ALL PASS" if not fails else f"{fails} FAILED")
sys.exit(1 if fails else 0)
