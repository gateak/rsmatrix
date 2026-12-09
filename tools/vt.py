"""Tiny VT100/xterm emulator for the subset ncurses emits, so captured
cmatrix output can be replayed into screen grids frame by frame."""
import re

ANSI16 = ["#000", "#c00", "#0c0", "#cc0", "#00c", "#c0c", "#0cc", "#ccc"]


def xterm256(n):
    if n < 8:
        return ANSI16[n]
    if n < 16:
        return ["#555", "#f55", "#5f5", "#ff5", "#55f", "#f5f", "#5ff", "#fff"][n - 8]
    if n < 232:
        n -= 16
        v = [0, 95, 135, 175, 215, 255]
        return "#%02x%02x%02x" % (v[n // 36], v[n // 6 % 6], v[n % 6])
    g = 8 + (n - 232) * 10
    return "#%02x%02x%02x" % (g, g, g)


class Screen:
    def __init__(self, rows, cols):
        self.rows, self.cols = rows, cols
        self.grid: list[list[tuple]] = [[(" ", None, False)] * cols for _ in range(rows)]
        self.y = self.x = 0
        self.top, self.bot = 0, rows - 1
        self.fg, self.bold = None, False
        self.pending = b""

    def blank_line(self) -> list[tuple]:
        return [(" ", None, False)] * self.cols

    def scroll_up(self):
        del self.grid[self.top]
        self.grid.insert(self.bot, self.blank_line())

    def scroll_down(self):
        del self.grid[self.bot]
        self.grid.insert(self.top, self.blank_line())

    def put(self, ch):
        if self.x >= self.cols:
            self.x = self.cols - 1
        self.grid[self.y][self.x] = (ch, self.fg, self.bold)
        self.x += 1

    def sgr(self, params):
        ps = [int(p) if p else 0 for p in params.split(";")] if params else [0]
        i = 0
        while i < len(ps):
            p = ps[i]
            if p == 0:
                self.fg, self.bold = None, False
            elif p == 1:
                self.bold = True
            elif p == 22:
                self.bold = False
            elif 30 <= p <= 37:
                self.fg = ANSI16[p - 30]
            elif p == 39:
                self.fg = None
            elif p == 38 and i + 2 < len(ps) and ps[i + 1] == 5:
                self.fg = xterm256(ps[i + 2])
                i += 2
            elif p == 38 and i + 4 < len(ps) and ps[i + 1] == 2:
                self.fg = "#%02x%02x%02x" % tuple(ps[i + 2:i + 5])
                i += 4
            i += 1

    def csi(self, priv, params, final):
        if priv:
            return
        ps = [int(p) if p else None for p in params.split(";")] if params else []
        a = (ps[0] if ps and ps[0] is not None else 1)
        if final in "Hf":
            self.y = (ps[0] or 1) - 1 if ps else 0
            self.x = (ps[1] or 1) - 1 if len(ps) > 1 else 0
        elif final == "d":
            self.y = a - 1
        elif final == "G":
            self.x = a - 1
        elif final == "A":
            self.y = max(0, self.y - a)
        elif final == "B":
            self.y = min(self.rows - 1, self.y + a)
        elif final == "C":
            self.x = min(self.cols - 1, self.x + a)
        elif final == "D":
            self.x = max(0, self.x - a)
        elif final == "J":
            self.grid = [self.blank_line() for _ in range(self.rows)]
        elif final == "K":
            for k in range(self.x, self.cols):
                self.grid[self.y][k] = (" ", None, False)
        elif final == "X":
            for k in range(self.x, min(self.cols, self.x + a)):
                self.grid[self.y][k] = (" ", None, False)
        elif final == "r":
            self.top = (ps[0] or 1) - 1 if ps else 0
            self.bot = (ps[1] or self.rows) - 1 if len(ps) > 1 else self.rows - 1
            self.y = self.x = 0
        elif final == "L":
            for _ in range(a):
                del self.grid[self.bot]
                self.grid.insert(self.y, self.blank_line())
        elif final == "M":
            for _ in range(a):
                del self.grid[self.y]
                self.grid.insert(self.bot, self.blank_line())
        elif final == "S":
            for _ in range(a):
                self.scroll_up()
        elif final == "T":
            for _ in range(a):
                self.scroll_down()
        elif final == "m":
            self.sgr(params)
        elif final == "b":  # REP: repeat the last character
            last = self.grid[self.y][max(0, self.x - 1)][0]
            for _ in range(a):
                self.put(last)

    TOKEN = re.compile(
        rb"\x1b\[([?>]?)([0-9;]*)([@-~])|\x1b[()][0-9A-Za-z]|\x1b([A-Za-z=>78])|"
        rb"([\r\n\b\x07])|([\x00-\x06\x0e-\x1a\x1c-\x1f])|"
        rb"([\x20-\x7e]|[\xc0-\xdf][\x80-\xbf]|[\xe0-\xef][\x80-\xbf]{2}|[\xf0-\xf7][\x80-\xbf]{3})"
    )

    @staticmethod
    def incomplete(rest):
        """Whether `rest` could be the start of an escape code or UTF-8
        character whose remaining bytes haven't arrived yet."""
        lead = rest[0]
        if lead == 0x1b:
            return len(rest) < 32
        need = 2 if 0xC0 <= lead <= 0xDF else 3 if 0xE0 <= lead <= 0xEF else 4 if 0xF0 <= lead <= 0xF7 else 0
        return len(rest) < need and all(0x80 <= b <= 0xBF for b in rest[1:])

    def feed(self, data):
        data = self.pending + data
        pos = 0
        while pos < len(data):
            m = self.TOKEN.match(data, pos)
            if not m:
                if self.incomplete(data[pos:]):
                    break  # a sequence split across reads: wait for the rest
                if data[pos] >= 0x80:
                    self.put("�")  # invalid UTF-8
                pos += 1
                continue
            pos = m.end()
            if m.group(3):
                self.csi(m.group(1).decode(), m.group(2).decode(), m.group(3).decode())
            elif m.group(4):
                c = m.group(4)
                if c == b"M":
                    if self.y == self.top:
                        self.scroll_down()
                    else:
                        self.y = max(0, self.y - 1)
                elif c == b"D":
                    if self.y == self.bot:
                        self.scroll_up()
                    else:
                        self.y += 1
                elif c == b"E":
                    self.x = 0
                    if self.y == self.bot:
                        self.scroll_up()
                    else:
                        self.y += 1
            elif m.group(5):
                c = m.group(5)
                if c == b"\r":
                    self.x = 0
                elif c == b"\n":
                    if self.y == self.bot:
                        self.scroll_up()
                    else:
                        self.y = min(self.rows - 1, self.y + 1)
                elif c == b"\b":
                    self.x = max(0, self.x - 1)
            elif m.group(6):
                self.put("^" + chr(m.group(6)[0] + 64))  # caret notation, as ncurses shows it
                self.x -= 1
            elif m.group(7):
                self.put(m.group(7).decode("utf-8", "replace"))
        self.pending = data[pos:]

    def text(self):
        return "\n".join("".join(c[0][0] for c in row) for row in self.grid)

    def mask(self):
        return ["".join("#" if c[0] != " " else "." for c in row) for row in self.grid]

    def html(self, title):
        out = [f"<!doctype html><meta charset=utf-8><title>{title}</title>",
               "<style>body{background:#000;margin:0;padding:16px}"
               "pre{font:15px/1.15 Menlo,monospace;color:#ccc;margin:0}</style><pre>"]
        for row in self.grid:
            for ch, fg, bold in row:
                ch = {"<": "&lt;", ">": "&gt;", "&": "&amp;"}.get(ch[0]) or ch[0]
                style = (f"color:{fg};" if fg else "") + ("font-weight:bold;" if bold else "")
                out.append(f"<span style='{style}'>{ch}</span>" if style else ch)
            out.append("\n")
        out.append("</pre>")
        return "".join(out)


def frames(chunks, rows, cols, gap=0.012):
    """Yield a screen copy after each burst of output (bursts are separated
    by the napms() sleep between frames)."""
    import copy
    s = Screen(rows, cols)
    last_t = None
    for t, data in chunks:
        if last_t is not None and t - last_t > gap:
            yield copy.deepcopy(s)
        s.feed(data)
        last_t = t
    yield s
