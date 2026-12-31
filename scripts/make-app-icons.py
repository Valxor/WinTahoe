"""Draws the app icons of the macOS Tahoe look: every app is a rounded square, as the dock wants it.

    python scripts/make-app-icons.py [--sheet out.png]

Needs Pillow. Writes, over what scripts/make-icons.mjs drew for the other styles:
 - each program's exe icon,
 - assets/icons/<app>/c0.ico and c1.ico, the window icons of the default variant (dark and light),
 - plugins/topbar/icons/<tool>.ico: what the dock shows for Windows' own tools (plugins/topbar/src/apps/stock.rs).
--sheet draws them all into one picture and writes nothing else.
"""
import io
import math
import struct
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
N = 1024  # the tile is drawn this large
WHITE = (255, 255, 255, 255)
EXE = [16, 20, 24, 32, 48, 64, 128, 256]
WINDOW = [16, 20, 24, 32, 48, 64, 128]
STOCK = [48, 96, 256]


def rgb(h, a=255):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (a,)


def squircle(n):
    """Apple's corners: a superellipse, the same the dock cuts (plugins/topbar/src/mac/tiles.rs)."""
    m = Image.new("L", (n, n), 0)
    pts = []
    for i in range(720):
        t = math.tau * i / 720
        c, s = math.cos(t), math.sin(t)
        pts.append((n / 2 + n / 2 * math.copysign(abs(c) ** 0.4, c), n / 2 + n / 2 * math.copysign(abs(s) ** 0.4, s)))
    ImageDraw.Draw(m).polygon(pts, fill=255)
    return m


def ramp(top, bottom, size=(N, N), tilt=0.0):
    """A gradient from top to bottom; `tilt` leans it to the right."""
    w, h = size
    g = Image.linear_gradient("L").resize((w, h))
    if tilt:
        g = ImageChops.blend(g, Image.linear_gradient("L").rotate(90).resize((w, h)), tilt)
    return Image.composite(Image.new("RGBA", (w, h), rgb(bottom)), Image.new("RGBA", (w, h), rgb(top)), g)


class Art:
    """A tile and what stands on it. Coordinates are 0..100 over the tile."""

    def __init__(self, top, bottom, tilt=0.15):
        self.img = ramp(top, bottom, tilt=tilt)

    def layer(self, f, shadow=0.28):
        """Draws with `f(draw)` twice as large, smooth, with a soft shadow under it."""
        big = Image.new("RGBA", (2 * N, 2 * N), (0, 0, 0, 0))
        f(Pen(big))
        top = big.resize((N, N), Image.LANCZOS)
        self.put(top, shadow)
        return self

    def put(self, top, shadow=0.28):
        if shadow:
            a = top.getchannel("A").filter(ImageFilter.GaussianBlur(N * 0.016)).point(lambda v: int(v * shadow))
            dark = Image.new("RGBA", (N, N), (0, 0, 0, 0))
            dark.paste(Image.merge("RGBA", [Image.new("L", (N, N), 0)] * 3 + [a]), (0, int(N * 0.014)))
            self.img = Image.alpha_composite(self.img, dark)
        self.img = Image.alpha_composite(self.img, top)

    def fill(self, top, bottom, f, shadow=0.28):
        """The shape `f` draws, in a gradient."""
        big = Image.new("RGBA", (2 * N, 2 * N), (0, 0, 0, 0))
        f(Pen(big))
        a = big.resize((N, N), Image.LANCZOS).getchannel("A")
        g = ramp(top, bottom, tilt=0)
        g.putalpha(a)
        self.put(g, shadow)
        return self

    def done(self):
        """Light along the upper edge, then the shape."""
        m = squircle(2 * N).resize((N, N), Image.LANCZOS)
        inner = m.resize((N - 12, N - 12), Image.LANCZOS)
        rim = m.copy()
        rim.paste(0, (6, 6), inner)
        rim = ImageChops.multiply(rim, Image.linear_gradient("L").rotate(180).resize((N, N)).point(lambda v: int(v * 0.42)))
        out = Image.alpha_composite(self.img, Image.merge("RGBA", [Image.new("L", (N, N), 255)] * 3 + [rim]))
        out.putalpha(m)
        return out


class Pen:
    """Shapes in 0..100 on the large layer."""

    def __init__(self, img):
        self.img, self.d, self.k = img, ImageDraw.Draw(img), img.width / 100

    def p(self, pts):
        return [(x * self.k, y * self.k) for x, y in pts]

    def box(self, x, y, w, h, r=0, c=WHITE):
        k = self.k
        self.d.rounded_rectangle((x * k, y * k, (x + w) * k - 1, (y + h) * k - 1), r * k, fill=c)

    def frame(self, x, y, w, h, r, t, c=WHITE):
        k = self.k
        self.d.rounded_rectangle((x * k, y * k, (x + w) * k - 1, (y + h) * k - 1), r * k, outline=c, width=int(t * k))

    def disc(self, x, y, r, c=WHITE):
        k = self.k
        self.d.ellipse(((x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k), fill=c)

    def ring(self, x, y, r, t, c=WHITE):
        k = self.k
        self.d.ellipse(((x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k), outline=c, width=int(t * k))

    def pie(self, x, y, r, a, b, c=WHITE):
        k = self.k
        self.d.pieslice(((x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k), a, b, fill=c)

    def poly(self, pts, c=WHITE, soft=0):
        if soft:  # rounded corners: the shape is drawn smaller and its line runs around it
            self.line(pts + [pts[0]], soft * 2, c)
        self.d.polygon(self.p(pts), fill=c)

    def line(self, pts, t, c=WHITE):
        q = self.p(pts)
        self.d.line(q, fill=c, width=int(t * self.k), joint="curve")
        for x, y in q:
            r = t * self.k / 2
            self.d.ellipse((x - r, y - r, x + r, y + r), fill=c)

    def text(self, s, x, y, size, c=WHITE, face="seguisb.ttf"):
        self.d.text((x * self.k, y * self.k), s, font=ImageFont.truetype(face, int(size * self.k)), fill=c, anchor="mm")

    def clear(self, f):
        """Cuts out what `f` draws."""
        hole = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
        f(Pen(hole))
        self.img.putalpha(ImageChops.subtract(self.img.getchannel("A"), hole.getchannel("A")))
        self.d = ImageDraw.Draw(self.img)


# ---------- the pieces more than one icon has ----------

def gear(p, x, y, r, c=WHITE, teeth=8, hole=0.42):
    p.disc(x, y, r * 0.78, c)
    for i in range(teeth):
        a = math.tau * i / teeth
        u, v = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
        at = lambda d, s: (x + u[0] * d * r + v[0] * s * r, y + u[1] * d * r + v[1] * s * r)
        p.poly([at(0.6, -0.24), at(0.97, -0.15), at(0.97, 0.15), at(0.6, 0.24)], c, soft=r * 0.03)
    p.clear(lambda q: q.disc(x, y, r * hole))


def lens(p, x, y, r, t, c=WHITE):
    p.ring(x, y, r, t, c)
    d = r * 0.7071
    p.line([(x + d + t * 0.1, y + d + t * 0.1), (x + d + r * 0.82, y + d + r * 0.82)], t * 1.25, c)


def cube(p, x, y, s, top, left, right):
    """An isometric cube whose upper corner is at (x, y)."""
    a, b = s * 0.866, s * 0.5
    p.poly([(x, y), (x + a, y + b), (x, y + 2 * b), (x - a, y + b)], top)
    p.poly([(x - a, y + b), (x, y + 2 * b), (x, y + 2 * b + s), (x - a, y + b + s)], left)
    p.poly([(x + a, y + b), (x, y + 2 * b), (x, y + 2 * b + s), (x + a, y + b + s)], right)


def rows(p, x, y, widths, step, t, c):
    for i, w in enumerate(widths):
        p.box(x, y + i * step, w, t, t / 2, c)


def window(p, x, y, w, h, bar, body=WHITE, head=None, r=5):
    p.box(x, y, w, h, r, body)
    if head:
        p.box(x, y, w, bar + r, r, head)
        p.box(x, y + bar, w, r + 0.5, 0, body)


def prompt(p, x, y, s, c=WHITE, under=True):
    p.line([(x, y), (x + s, y + s * 0.86), (x, y + s * 1.72)], s * 0.36, c)
    if under:
        p.box(x + s * 1.45, y + s * 1.54, s * 1.5, s * 0.36, s * 0.18, c)


# ---------- our apps ----------

def explorer():
    a = Art("#4AC8FF", "#0058E8")
    a.fill("#BAE4FF", "#7CBEF8", lambda p: (p.box(17, 23, 31, 22, 5.5), p.box(17, 29.5, 66, 40, 5.5)))
    a.fill("#FFFFFF", "#DCECFF", lambda p: p.box(17, 37.5, 66, 40, 6.5))
    return a.fill("#28A0FF", "#0064EC", lambda p: [p.box(x, y, 8.5, 8.5, 1.2) for x in (40.5, 51) for y in (48, 58.5)], 0)


def search():
    return Art("#8E7BFF", "#3A46E8").layer(lambda p: lens(p, 44, 44, 21, 7.5))


def settings():
    return Art("#A9AFBA", "#5B616E").layer(lambda p: gear(p, 50, 50, 34, teeth=10, hole=0.44)).fill("#FFFFFF", "#E4E8EF", lambda p: p.disc(50, 50, 7.5), 0)


def topbar():
    a = Art("#5C7CFF", "#1B2A8C")
    a.layer(lambda p: p.box(12, 55, 76, 25, 9, (255, 255, 255, 105)), 0.2)
    a.layer(lambda p: [p.box(17 + i * 17.4, 60, 14.4, 14.4, 4, rgb(c)) for i, c in enumerate(("#FFFFFF", "#FFC83D", "#46DE8A", "#FF6B7A"))], 0.2)
    return a.layer(lambda p: p.box(0, 0, 100, 9, 0, (255, 255, 255, 70)), 0)


def wiztree():
    a = Art("#2C2F3A", "#13141A")
    blocks = [(17, 17, 37, 66, "#25C2DC"), (57, 17, 26, 30, "#8E6CFF"), (57, 50, 26, 15, "#FF8A3D"), (57, 68, 11.5, 15, "#3FD98B"), (71.5, 68, 11.5, 15, "#FFC93C")]
    return a.layer(lambda p: [p.box(x, y, w, h, 4, rgb(c)) for x, y, w, h, c in blocks])


def photoview():
    a = Art("#8FD8FF", "#3E8DF5")
    a.layer(lambda p: p.disc(70, 29, 9.5, rgb("#FFE36B")), 0.12)
    a.fill("#7C6BF2", "#4B2FC4", lambda p: p.poly([(-5, 100), (-5, 78), (30, 41), (76, 100)]), 0.2)
    return a.fill("#B59BFF", "#6A3FE0", lambda p: p.poly([(28, 101), (66, 55), (105, 92), (105, 101)]), 0.2)


def rtaskmgr():
    a = Art("#20303A", "#0B1216")
    return a.fill("#58F0A8", "#18B877", lambda p: p.line([(12, 54), (31, 54), (40, 30), (52, 74), (61, 45), (66, 54), (88, 54)], 6), 0.3)


def notepad():
    a = Art("#FFFFFF", "#ECEFF4", 0)
    a.fill("#FFD84A", "#FFB800", lambda p: p.box(0, 0, 100, 27), 0.18)
    a.layer(lambda p: [p.disc(x, 27, 1.5, rgb("#D59500")) for x in range(8, 100, 7)], 0)
    return a.layer(lambda p: rows(p, 17, 41, (66, 66, 40), 15, 4.6, rgb("#AEB6C3")), 0)


def calc():
    a = Art("#4A4C55", "#1B1C21")
    a.layer(lambda p: p.box(17, 14, 66, 18, 5, rgb("#A9E4C8")), 0.2)

    def keys(p):
        for r in range(3):
            for c in range(4):
                p.box(17 + c * 17.3, 38.5 + r * 16.4, 14.1, 13.2, 4, rgb("#FF9F1C" if c == 3 else "#D5D9E2" if r else "#9298A6"))
    return a.layer(keys, 0.2)


def regedit():
    a = Art("#3FC6F0", "#0B62C4")
    s, u, v = 17, 14.72, 8.5  # a cube's edge and its isometric steps
    x, y = 44, 27

    def block(p):  # two cubes each way, the upper one at the right is missing
        for dx, dy, dz in ((0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1), (0, 0, 0), (0, 1, 0), (1, 1, 0)):
            cube(p, x + (dx - dy) * u, y + (dx + dy) * v + dz * s, s, rgb("#FFFFFF"), rgb("#CBE5F9"), rgb("#94C6EE"))
            e = rgb("#2E86D2")
            cx, cy = x + (dx - dy) * u, y + (dx + dy) * v + dz * s
            top, right, mid, left = (cx, cy), (cx + u, cy + v), (cx, cy + 2 * v), (cx - u, cy + v)
            down = lambda q: (q[0], q[1] + s)
            for line in ([top, right, mid, left, top], [left, down(left), down(mid), down(right), right], [mid, down(mid)]):
                p.line(line, 1.3, e)
    a.layer(block)
    return a.layer(lambda p: cube(p, 73, 13, 13.5, rgb("#FFE9A8"), rgb("#FFC73A"), rgb("#F09A12")))


def events():
    a = Art("#FFFFFF", "#EDF0F5", 0)
    a.fill("#FF8F45", "#F0541E", lambda p: p.box(0, 0, 100, 28), 0.18)
    a.layer(lambda p: [p.box(x, 10, 5, 11, 2.5) for x in (28, 67)], 0)
    a.layer(lambda p: [p.disc(23, 44 + i * 17, 4.6, rgb(c)) for i, c in enumerate(("#F0541E", "#FFB800", "#2F8CFF"))], 0)
    return a.layer(lambda p: rows(p, 34, 41.6, (48, 38, 44), 17, 4.8, rgb("#AEB6C3")), 0)


def devices():
    a = Art("#8F9CFF", "#4240C8")
    a.layer(lambda p: (p.box(15, 23, 58, 39, 5), p.box(38, 62, 12, 9, 0, rgb("#D6DAFF")), p.box(29, 70, 30, 5, 2.5)))
    a.fill("#6E7BFF", "#3A38B8", lambda p: p.box(19, 27, 50, 31, 2.5), 0)
    a.layer(lambda p: p.box(62, 41, 24, 41, 5.5, rgb("#1D1C4A")))
    return a.fill("#C9F0FF", "#7FC4FF", lambda p: p.box(65, 45, 18, 31, 2), 0)


def disks():
    a = Art("#DDE3EC", "#98A2B3")
    a.fill("#FFFFFF", "#DCE2EB", lambda p: p.poly([(27, 25), (73, 25), (83, 56), (17, 56)], soft=3))
    a.fill("#5C6677", "#363E4C", lambda p: p.box(14, 54, 72, 23, 6))
    return a.layer(lambda p: (p.disc(74, 65.5, 3.6, rgb("#38E08C")), p.box(23, 63.4, 30, 4.2, 2.1, rgb("#8C97AA"))), 0)


def player():
    return Art("#FF7AB8", "#C81E7C").layer(lambda p: p.poly([(39, 30), (71, 50), (39, 70)], soft=4.5))


def notify():
    a = Art("#FF6B5E", "#D8203A")
    pts = [(24, 68), (30, 60), (31, 44)] + [(50 + 19 * math.cos(t), 42 + 19 * math.sin(t)) for t in [math.pi + math.pi * i / 24 for i in range(25)]] + [(69, 44), (70, 60), (76, 68)]
    return a.layer(lambda p: (p.poly(pts, soft=2.5), p.disc(50, 21, 4.6), p.pie(50, 74, 8.5, 0, 180)))


def shell():
    return Art("#343743", "#101116").layer(lambda p: prompt(p, 26, 32, 20, rgb("#7CF2B4")))


def oxid():
    a = Art("#FFA24A", "#E2521A")
    return a.layer(lambda p: [(p.box(20, y - 2.6, 60, 5.2, 2.6, (255, 255, 255, 150)), p.disc(x, y, 8.5)) for y, x in ((30, 62), (50, 36), (70, 56))])


def reshell():
    a = Art("#6FB6FF", "#1E5BD8")
    a.layer(lambda p: window(p, 33, 21, 47, 38, 8, rgb("#BFDDFF"), rgb("#94C4FA")))
    return a.layer(lambda p: window(p, 20, 35, 50, 42, 9, WHITE, rgb("#FFC43D")))


def rsdu():
    a = Art("#38DCE8", "#087E9C")
    return a.layer(lambda p: (p.pie(48, 52, 29, 0, 270, (255, 255, 255, 235)), p.pie(53, 47, 29, 270, 360, rgb("#FFD45A"))))


def debloat():
    a = Art("#5CE08F", "#12924A")
    a.layer(lambda p: p.poly([(50, 19), (76, 28), (75, 52), (66, 68), (50, 80), (34, 68), (25, 52), (24, 28)], soft=2))
    return a.layer(lambda p: p.line([(37, 49), (47, 59), (64, 38)], 6.5, rgb("#17A254")), 0)


def purge():
    a = Art("#FF7A8A", "#D01844")
    a.layer(lambda p: (p.box(41, 17, 18, 9, 3), p.box(22, 23, 56, 8, 4), p.poly([(29, 38), (71, 38), (67, 78), (33, 78)], soft=3)))
    return a.layer(lambda p: [p.box(x, 44, 4.4, 28, 2.2, rgb("#DE2A52")) for x in (38, 47.8, 57.6)], 0)


# ---------- Windows' own tools, drawn by the dock ----------

def cmd():
    a = Art("#3A3C44", "#0E0F12")
    return a.layer(lambda p: (p.text("C:\\", 38, 47, 34), p.box(62, 60, 20, 5.5, 2.7)))


def powershell():
    return Art("#4C8DF0", "#10328E").layer(lambda p: prompt(p, 27, 31, 21))


def terminal():
    a = Art("#454954", "#15161B")
    a.layer(lambda p: (p.box(0, 0, 100, 21, 0, (255, 255, 255, 26)), p.box(11, 8, 34, 14, 4, (255, 255, 255, 52))), 0)
    return a.layer(lambda p: prompt(p, 27, 38, 17))


def console():
    a = Art("#9FB4D0", "#4C6488")
    a.layer(lambda p: window(p, 17, 22, 66, 55, 11, WHITE, rgb("#2F72D8")))
    a.layer(lambda p: rows(p, 23, 41, (15, 15, 15), 11, 4, rgb("#B4C0D2")), 0)
    return a.layer(lambda p: gear(p, 60, 56, 16, rgb("#5A7192")), 0)


def services():
    a = Art("#7F92B2", "#33435F")
    a.layer(lambda p: gear(p, 40, 42, 25, teeth=9))
    return a.layer(lambda p: gear(p, 68, 68, 17, rgb("#FFC94A")))


def schedule():
    a = Art("#58A8FF", "#1650C8")
    a.layer(lambda p: p.disc(50, 50, 32))
    return a.layer(lambda p: (p.line([(50, 50), (50, 29)], 5, rgb("#1C2740")), p.line([(50, 50), (64, 58)], 5, rgb("#FF5A4A")), p.disc(50, 50, 4.2, rgb("#1C2740"))), 0)


def chart():
    a = Art("#25344E", "#0C1322")
    a.layer(lambda p: [p.box(14, y, 72, 1.2, 0.6, (255, 255, 255, 38)) for y in (30, 47, 64)], 0)
    return a.layer(lambda p: [p.box(19 + i * 16.5, 80 - h, 11, h, 3.5, rgb(c)) for i, (h, c) in enumerate(((22, "#38C6F4"), (40, "#4DE29A"), (30, "#FFC93C"), (56, "#FF6F61")))])


def paint():
    a = Art("#FFFFFF", "#E6EBF3", 0)

    def palette(p):
        p.d.ellipse([v * p.k for v in (15, 20, 85, 80)], fill=rgb("#F0C08A"))
        p.clear(lambda q: q.disc(66, 62, 7.5))
    a.layer(palette)
    return a.layer(lambda p: [p.disc(x, y, 6.2, rgb(c)) for x, y, c in ((29, 48, "#F0453A"), (40, 34, "#FFC21A"), (57, 31, "#35C46A"), (72, 42, "#2F8CFF"), (40, 64, "#9A5BF0"))], 0.12)


def snip():
    a = Art("#C78BFF", "#6A2FD0")

    def dashes(p):
        p.frame(20, 22, 60, 56, 9, 5.2)
        for x in (36, 56):
            p.clear(lambda q: q.box(x, 18, 8, 64))
        for y in (36, 55):
            p.clear(lambda q: q.box(16, y, 68, 8))
    a.layer(dashes)
    return a.layer(lambda p: (p.box(47.4, 36, 5.2, 28, 2.6), p.box(36, 47.4, 28, 5.2, 2.6)))


def charmap():
    return Art("#FFC25A", "#E27A0C").layer(lambda p: p.text("Ω", 50, 49, 62))


def info():
    return Art("#5CC0FF", "#0A5CD8").layer(lambda p: (p.disc(50, 27, 6.6), p.box(43.6, 41, 12.8, 37, 6.4)))


def config():
    a = Art("#8C97A8", "#3D4655")
    a.layer(lambda p: gear(p, 45, 47, 30, teeth=9))
    return a.layer(lambda p: (p.disc(70, 70, 15, rgb("#27C46B")), p.line([(63, 70), (68.4, 75.4), (77, 65)], 4.4)))


def control():
    a = Art("#6FC3FF", "#1A66DA")
    return a.layer(lambda p: [(p.box(y - 2.6, 20, 5.2, 60, 2.6, (255, 255, 255, 150)), p.disc(y, x, 8.5)) for y, x in ((30, 40), (50, 62), (70, 33))])


def cleanup():
    a = Art("#7FE3D4", "#12897C")
    a.layer(lambda p: (p.line([(71, 21), (52, 48)], 6), p.poly([(39, 45), (62, 60), (52, 80), (20, 68)], soft=2.5)))
    return a.layer(lambda p: [p.line([(41 + i * 7.5, 56 + i * 4.6), (31 + i * 9, 70 + i * 3)], 2.2, rgb("#12897C")) for i in range(3)], 0)


def defrag():
    a = Art("#37405A", "#141829")
    colours = ["#38C6F4", "#38C6F4", "#4DE29A", "#4DE29A", "#38C6F4", "#4DE29A", "#4DE29A", "#FFC93C", "#4DE29A", "#4DE29A", "#FFC93C", "#59637F", "#FF6F61", "#59637F", "#59637F", "#59637F"]
    return a.layer(lambda p: [p.box(18 + i % 4 * 16.8, 18 + i // 4 * 16.8, 13.6, 13.6, 3.6, rgb(c)) for i, c in enumerate(colours)], 0.2)


def remote():
    a = Art("#59B4FF", "#1246B8")
    a.layer(lambda p: (p.box(15, 22, 70, 45, 6), p.box(44, 67, 12, 8, 0, rgb("#CFE3FF")), p.box(33, 74, 34, 5, 2.5)))
    a.fill("#2D86F0", "#123C9C", lambda p: p.box(19.5, 26.5, 61, 36, 3), 0)
    return a.layer(lambda p: (p.line([(43, 36), (34.5, 44.5), (43, 53)], 4.6), p.line([(57, 36), (65.5, 44.5), (57, 53)], 4.6)), 0)


def keyboard():
    a = Art("#4B5060", "#191B22")
    a.layer(lambda p: p.box(11, 30, 78, 41, 7, rgb("#E9EDF4")))

    def keys(p):
        for r, n in enumerate((7, 7)):
            for i in range(n):
                p.box(16.5 + i * 9.8, 36 + r * 10.4, 7.6, 7.8, 2, rgb("#59627A"))
        p.box(16.5, 57, 9.5, 7.6, 2, rgb("#59627A"))
        p.box(28.4, 57, 43, 7.6, 2, rgb("#59627A"))
        p.box(73.8, 57, 9.5, 7.6, 2, rgb("#2F8CFF"))
    return a.layer(keys, 0)


def magnify():
    return Art("#6FE0C8", "#0E8F8A").layer(lambda p: (lens(p, 44, 44, 22, 6.8), p.box(41.7, 34, 4.6, 20, 2.3), p.box(34, 41.7, 20, 4.6, 2.3)))


def firewall():
    a = Art("#FF9A5A", "#C93A1C")

    def wall(p):
        for r in range(4):
            y = 20 + r * 15.4
            for x, w in (((18, 30), (50.4, 31.6)) if r % 2 == 0 else ((18, 14), (34.4, 30), (66.8, 15.2))):
                p.box(x, y, w, 13, 2.6)
    return a.layer(wall)


def printer():
    a = Art("#AAB6C8", "#556176")
    a.layer(lambda p: (p.box(30, 17, 40, 26, 3, rgb("#E4EAF3")), p.box(15, 37, 70, 31, 7), p.disc(74, 47, 2.8, rgb("#27C46B"))))
    a.layer(lambda p: p.box(28, 55, 44, 27, 3, rgb("#F7F9FC")))
    return a.layer(lambda p: rows(p, 34, 62.5, (32, 22), 8, 3, rgb("#A3AEBF")), 0)


def folder_tools():
    a = Art("#8FA3C2", "#43557A")
    a.fill("#CFE6FF", "#9CCBFA", lambda p: (p.box(17, 23, 31, 22, 5.5), p.box(17, 29.5, 66, 40, 5.5)))
    a.fill("#FFFFFF", "#DCECFF", lambda p: p.box(17, 37.5, 66, 40, 6.5))
    return a.layer(lambda p: gear(p, 50, 57.5, 14, rgb("#5A78A8")), 0)


def run():
    a = Art("#5FD0F5", "#1677D8")
    a.layer(lambda p: window(p, 16, 30, 68, 42, 11, WHITE, rgb("#BFE6FA")))
    return a.layer(lambda p: (p.box(23, 50, 40, 12, 3.4, rgb("#DDE6F0")), p.poly([(69, 50.5), (77, 56), (69, 61.5)], rgb("#1677D8"), soft=1.2)), 0)


def database():
    a = Art("#8AD0A8", "#1F7F58")

    def drums(p):
        k = p.k
        for y in (62, 45, 28):
            p.box(24, y, 52, 13, 0)
            p.d.ellipse((24 * k, (y + 6) * k, 76 * k, (y + 20) * k), fill=WHITE)
            p.d.ellipse((24 * k, (y - 7) * k, 76 * k, (y + 7) * k), fill=rgb("#CFEEDD"))
    return a.layer(drums)


# program -> (picture, its exe icon, its folder in assets/icons)
APPS = [
    (explorer, "plugins/rust-explorer/app.ico", "explorer"), (settings, "plugins/rust-settings/app.ico", "settings"),
    (topbar, "plugins/topbar/app.ico", "topbar"), (wiztree, "plugins/wiztree/app.ico", "wiztree"),
    (photoview, "plugins/photoview/app.ico", "photoview"), (rtaskmgr, "plugins/rtaskmgr-win32/app.ico", "rtaskmgr"),
    (search, "plugins/rust-search/app.ico", "rust-search"), (notepad, "plugins/wintools/icons/notepad.ico", "notepad"),
    (calc, "plugins/wintools/icons/calc.ico", "calc"), (regedit, "plugins/wintools/icons/regedit.ico", "regedit"),
    (events, "plugins/wintools/icons/events.ico", "events"), (devices, "plugins/wintools/icons/devices.ico", "devices"),
    (disks, "plugins/wintools/icons/disks.ico", "disks"), (player, "plugins/wintools/icons/player.ico", "player"),
    (notify, "plugins/wintools/icons/notify.ico", "notify"), (reshell, "ReShell/app.ico", None),
    (debloat, "plugins/debloat/app.ico", None), (purge, "plugins/purge/app.ico", None), (rsdu, "plugins/rs-du/app.ico", None),
    (shell, "plugins/rs-shell/app.ico", None), (oxid, "plugins/oxid-settings/oxid.ico", None),
]
# the names are those of `Tool` in plugins/topbar/src/apps/stock.rs
TOOLS = [
    regedit, notepad, calc, settings, events, devices, disks, rtaskmgr, cmd, powershell, terminal, console, services, schedule,
    chart, paint, snip, charmap, info, config, control, cleanup, defrag, remote, keyboard, magnify, firewall, printer,
    folder_tools, run, database, player,
]


def fitted(tile, size):
    """The tile in a picture of `size` px: a little air around it, none where every pixel counts."""
    n = size if size <= 24 else round(size * 0.92 / 2) * 2 if size > 32 else size - 2
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    small = tile.convert("RGBa").resize((n, n), Image.LANCZOS).convert("RGBA")
    out.paste(small, ((size - n) // 2, (size - n) // 2))
    return out


def ico(tile, sizes):
    frames = []
    for s in sizes:
        b = io.BytesIO()
        fitted(tile, s).save(b, "PNG", optimize=True)
        frames.append((s, b.getvalue()))
    head, at = struct.pack("<HHH", 0, 1, len(frames)), 6 + 16 * len(frames)
    for s, png in frames:
        head += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(png), at)
        at += len(png)
    return head + b"".join(p for _, p in frames)


def main():
    sheet = sys.argv[sys.argv.index("--sheet") + 1] if "--sheet" in sys.argv else None
    made = {f: f().done() for f in dict.fromkeys([a[0] for a in APPS] + TOOLS)}
    if sheet:
        cols, cell = 10, 116
        out = Image.new("RGB", (cols * cell, -(-len(made) // cols) * (cell + 40)), (52, 74, 104))
        for i, (f, tile) in enumerate(made.items()):
            x, y = i % cols * cell, i // cols * (cell + 40)
            for s, dx, dy in ((96, 10, 6), (32, 10, 106), (24, 48, 110), (16, 80, 114)):
                small = fitted(tile, s)
                out.paste(small, (x + dx, y + dy), small)
        out.save(sheet)
        return
    for f, exe, folder in APPS:
        (ROOT / exe).write_bytes(ico(made[f], EXE))
        if folder:
            for look in ("c0", "c1"):
                (ROOT / f"assets/icons/{folder}/{look}.ico").write_bytes(ico(made[f], WINDOW))
    target = ROOT / "plugins/topbar/icons"
    target.mkdir(exist_ok=True)
    for f in TOOLS:
        (target / f"{f.__name__}.ico").write_bytes(ico(made[f], STOCK))


if __name__ == "__main__":
    main()
