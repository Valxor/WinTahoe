"""Draws the pointers of the macOS look: black with a white rim, a white hand, a colour wheel that turns.

    python scripts/make-cursors.py [--sheet out.png]

Needs Pillow. Writes common/assets/cursors.zip, which common/src/cursors.rs puts in place. All of it is drawn here,
nothing is copied from anybody's system. --sheet draws them all into one picture and writes nothing else.
"""
import colorsys
import io
import math
import struct
import sys
import zipfile
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
U = 32  # a pointer is drawn on 32 x 32 units
K = 32  # px per unit while drawing
N = U * K
SIZES = [32, 48, 64, 96, 128]
TURNING = [32, 48, 64]
STEPS = 18  # pictures of a full turn
BLACK, WHITE = (12, 12, 14), (255, 255, 255)

ARROW = [(0, 0), (0, 15.7), (3.6, 12.3), (6.0, 17.9), (8.3, 16.9), (5.95, 11.4), (11.0, 11.4)]
TIP = (4, 3)


def mask(f):
    m = Image.new("L", (N, N), 0)
    f(ImageDraw.Draw(m))
    return m


def at(p):
    return [(x * K, y * K) for x, y in p]


def grow(m, by):
    """The mask, `by` units larger all round, its corners round."""
    small = m.resize((N // 4, N // 4), Image.LANCZOS)
    r = by * K / 4
    out = small.copy()
    for i in range(48):
        a = math.tau * i / 48
        out = ImageChops.lighter(out, ImageChops.offset(small, round(math.cos(a) * r), round(math.sin(a) * r)))
    return out.resize((N, N), Image.LANCZOS)


def solid(color, m):
    img = Image.new("RGBA", (N, N), color + (0,))
    img.putalpha(m)
    return img


def shape(m, fill=BLACK, rim=WHITE, wide=1.15):
    """A shape with its rim and a soft shadow."""
    outer = grow(m, wide)
    shadow = ImageChops.offset(outer, 0, round(0.7 * K)).filter(ImageFilter.GaussianBlur(0.9 * K)).point(lambda v: v * 0.34)
    img = solid((0, 0, 0), shadow)
    img.alpha_composite(solid(rim, outer))
    img.alpha_composite(solid(fill, m))
    return img


def arrow():
    return shape(mask(lambda d: d.polygon(at([(x + TIP[0], y + TIP[1]) for x, y in ARROW]), fill=255)))


def bar(d, x0, y0, x1, y1, w):
    """A stroke with round ends."""
    d.line(at([(x0, y0), (x1, y1)]), fill=255, width=round(w * K))
    for x, y in ((x0, y0), (x1, y1)):
        d.ellipse([(x - w / 2) * K, (y - w / 2) * K, (x + w / 2) * K, (y + w / 2) * K], fill=255)


def hand():
    def body(d):
        bar(d, 13.0, 6.4, 13.0, 18, 3.5)  # the pointing finger
        bar(d, 16.6, 13.4, 16.6, 18, 3.5)
        bar(d, 19.9, 14.1, 19.9, 19, 3.3)
        bar(d, 22.9, 15.3, 22.7, 20, 3.0)
        bar(d, 8.6, 16.4, 12.6, 22.5, 3.3)  # the thumb
        d.rounded_rectangle([11.2 * K, 15 * K, 24.3 * K, 26.4 * K], radius=4.6 * K, fill=255)
        d.polygon(at([(8.6, 18.8), (12, 25), (17, 20), (12, 15)]), fill=255)
    img = shape(mask(body), WHITE, BLACK, 1.0)
    lines = mask(lambda d: [bar(d, x, 18.4, x, 22.2, 0.75) for x in (14.9, 18.0, 21.0)])
    img.alpha_composite(solid(BLACK, lines))
    return img


def beam():
    def f(d):
        w = 1.5
        bar(d, 16, 8.4, 16, 23.6, w)
        for s, y in ((-1, 7.2), (1, 24.8)):
            bar(d, 16, y - s * 1.0, 13.0, y, w)
            bar(d, 16, y - s * 1.0, 19.0, y, w)
    return shape(mask(f), wide=0.95)


def two_way(turn):
    def f(d):
        bar(d, 10, 16, 22, 16, 1.9)
        d.polygon(at([(4.6, 16), (10.6, 11.6), (10.6, 20.4)]), fill=255)
        d.polygon(at([(27.4, 16), (21.4, 11.6), (21.4, 20.4)]), fill=255)
    return shape(mask(f).rotate(turn, Image.BICUBIC))


def four_way():
    one = mask(lambda d: (bar(d, 8, 16, 24, 16, 1.8), d.polygon(at([(3.6, 16), (8.6, 12.4), (8.6, 19.6)]), fill=255),
                          d.polygon(at([(28.4, 16), (23.4, 12.4), (23.4, 19.6)]), fill=255)))
    return shape(ImageChops.lighter(one, one.rotate(90)))


def cross():
    return shape(mask(lambda d: (bar(d, 16, 6, 16, 26, 1.1), bar(d, 6, 16, 26, 16, 1.1))), wide=0.85)


def up():
    return shape(mask(lambda d: (bar(d, 16, 11, 16, 26, 2.3), d.polygon(at([(16, 3.6), (10.4, 11.8), (21.6, 11.8)]), fill=255))))


def badge(img, fill, sign):
    cx, cy, r = 21.6, 22.4, 5.6
    img.alpha_composite(shape(mask(lambda d: d.ellipse([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], fill=255)), fill, WHITE, 0.9))
    img.alpha_composite(solid(WHITE, mask(lambda d: sign(d, cx, cy))))
    return img


def no():
    def sign(d, x, y):
        q = 3.3
        d.ellipse([(x - q) * K, (y - q) * K, (x + q) * K, (y + q) * K], outline=255, width=round(1.25 * K))
        bar(d, x - q * 0.62, y - q * 0.62, x + q * 0.62, y + q * 0.62, 1.2)
    return badge(arrow(), (228, 60, 52), sign)


def ask():
    def sign(d, x, y):
        d.arc([(x - 2.2) * K, (y - 3.8) * K, (x + 2.2) * K, (y + 0.6) * K], 180, 60, fill=255, width=round(1.25 * K))
        bar(d, x + 0.7, y + 0.1, x, y + 1.3, 1.1)
        d.ellipse([(x - 0.8) * K, (y + 2.4) * K, (x + 0.8) * K, (y + 4.0) * K], fill=255)
    return badge(arrow(), (20, 122, 255), sign)


def rays(n=720):
    """The colour wheel without light on it, its rays bent."""
    img = Image.new("RGB", (n, n))
    px, half = img.load(), n / 2
    hues = [[tuple(round(v * 255) for v in colorsys.hsv_to_rgb(h, 0.82 - 0.30 * max(0.0, 0.55 - d / 100), 0.98 - 0.22 * max(0.0, d / 100 - 0.72) / 0.28))
             for h in (0.98, 0.09, 0.15, 0.36, 0.57, 0.77)] for d in range(143)]
    for y in range(n):
        for x in range(n):
            dx, dy = (x + 0.5 - half) / half, (y + 0.5 - half) / half
            d = math.hypot(dx, dy)
            px[x, y] = hues[int(d * 100)][int((math.atan2(dy, dx) / math.tau + d * 0.16) % 1.0 * 6) % 6]
    return img


RAYS = rays()


def wheel(cx, cy, r, turn):
    """The colour wheel, `turn` of the way round."""
    side = round(2 * r * K)
    disk = mask(lambda d: d.ellipse([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], fill=255))
    ball = Image.new("RGB", (N, N))
    ball.paste(RAYS.rotate(-360 * turn, Image.BICUBIC).resize((side, side), Image.LANCZOS), (round((cx - r) * K), round((cy - r) * K)))
    light = mask(lambda d: d.ellipse([(cx - r * 0.62) * K, (cy - r * 0.92) * K, (cx + r * 0.62) * K, (cy - r * 0.05) * K], fill=95))
    ball = Image.composite(Image.new("RGB", (N, N), WHITE), ball, light.filter(ImageFilter.GaussianBlur(r * 0.16 * K))).convert("RGBA")
    ball.putalpha(disk)
    shadow = ImageChops.offset(disk, 0, round(0.7 * K)).filter(ImageFilter.GaussianBlur(0.9 * K)).point(lambda v: v * 0.40)
    img = solid((0, 0, 0), shadow)
    img.alpha_composite(ball)
    return img


def picture(img, size):
    """One picture of a .cur: a 32-bit bitmap, bottom up, and its (empty) mask."""
    im = img.resize((size, size), Image.LANCZOS).point(lambda v: 255 if v > 251 else v & 0xFC)  # packs a third smaller
    rows = im.tobytes("raw", "BGRA")
    line = size * 4
    flipped = b"".join(rows[i * line:(i + 1) * line] for i in reversed(range(size)))
    alpha = im.getchannel("A").tobytes()
    step = (size + 31) // 32 * 4
    bits = bytearray(step * size)
    for y in range(size):
        for x in range(size):
            if alpha[(size - 1 - y) * size + x] == 0:
                bits[y * step + x // 8] |= 0x80 >> x % 8
    head = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, len(flipped) + len(bits), 0, 0, 0, 0)
    return head + flipped + bytes(bits)


def cur(img, hot, sizes=SIZES):
    pics = [picture(img, s) for s in sizes]
    out = struct.pack("<HHH", 0, 2, len(pics))
    where = 6 + 16 * len(pics)
    for s, p in zip(sizes, pics):
        x, y = (min(s - 1, int(v * s / U)) for v in hot)
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, x, y, len(p), where)
        where += len(p)
    return out + b"".join(pics)


def ani(images, hot, jiffies=3):
    def chunk(name, data):
        return name + struct.pack("<I", len(data)) + data + b"\0" * (len(data) % 2)
    head = struct.pack("<9I", 36, len(images), len(images), 0, 0, 0, 0, jiffies, 1)
    frames = b"fram" + b"".join(chunk(b"icon", cur(i, hot, TURNING)) for i in images)
    body = b"ACON" + chunk(b"anih", head) + chunk(b"LIST", frames)
    return b"RIFF" + struct.pack("<I", len(body)) + body


def main():
    still = {
        "arrow": (arrow(), TIP), "help": (ask(), TIP), "no": (no(), TIP), "hand": (hand(), (13, 4.6)), "text": (beam(), (16, 16)),
        "cross": (cross(), (16, 16)), "up": (up(), (16, 3.6)), "move": (four_way(), (16, 16)), "we": (two_way(0), (16, 16)),
        "ns": (two_way(90), (16, 16)), "nesw": (two_way(45), (16, 16)), "nwse": (two_way(-45), (16, 16)),
    }
    turns = [i / STEPS for i in range(STEPS)]
    wait = [wheel(16, 16, 9.2, t) for t in turns]
    start, point = [], arrow()
    for t in turns:
        a = point.copy()
        a.alpha_composite(wheel(22, 22.4, 5.6, t))
        start.append(a)
    if "--sheet" in sys.argv:
        all_ = [i for i, _ in still.values()] + [wait[0], wait[3], start[0]]
        sheet = Image.new("RGBA", (len(all_) * 100, 330), (240, 240, 242, 255))
        ImageDraw.Draw(sheet).rectangle([0, 165, sheet.width, 330], fill=(40, 42, 48, 255))
        for i, im in enumerate(all_):
            for y in (0, 165):
                sheet.alpha_composite(im.resize((96, 96), Image.LANCZOS), (i * 100 + 2, y + 4))
                sheet.alpha_composite(im.resize((32, 32), Image.LANCZOS), (i * 100 + 34, y + 116))
        sheet.convert("RGB").save(sys.argv[sys.argv.index("--sheet") + 1])
        return
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        def put(name, data):
            z.writestr(zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0)), data, zipfile.ZIP_DEFLATED, 9)
        for name, (im, hot) in still.items():
            put(name + ".cur", cur(im, hot))
        put("wait.ani", ani(wait, (16, 16)))
        put("starting.ani", ani(start, TIP))
    (ROOT / "common/assets/cursors.zip").write_bytes(out.getvalue())
    print("cursors.zip", len(out.getvalue()))


main()
