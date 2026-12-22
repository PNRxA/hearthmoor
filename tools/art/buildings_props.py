"""Hand-pixelled props shared between buildings. Every function draws at (x, y) = top-left unless noted."""

import palette as P
from buildings_kit import Pic, at, nz

BARREL = """
.0000.
045430
034320
0bdcb0
043320
043320
0bcba0
.0000.
"""
BARREL_SIDE = """
.000000.
04b44b30
05d55d43
04c44c30
03b33b20
.000000.
"""
CRATE = """
0000000
0545440
0432340
0423430
0333320
0000000
"""
SACK = """
..00..
..40..
.0440.
054430
054330
044320
.0000.
"""
LOG_END = """
.000.
04540
05350
04430
.000.
"""


def barrel(p, x, y, R=P.WOOD):
    p.art(x, y, BARREL, R)


def barrel_side(p, x, y):
    p.art(x, y, BARREL_SIDE)


def crate(p, x, y, R=P.WOOD):
    p.art(x, y, CRATE, R)


def sack(p, x, y, R=P.SAND):
    p.art(x, y, SACK.replace("0", "K"), R)


def basket(p, x, y, a=P.CLOTH_RED[2], b=P.CLOTH_RED[4]):
    p.art(x, y, """
.aAbA.
aAbAab
054340
043430
.0000.
""", P.WOOD, a=P.FOLIAGE[2], A=a, b=b)


def log_pile(p, x, y, cols=4, rows=3):
    """End-on logs stacked in a pyramid; y is the bottom row."""
    for r in range(rows):
        for c in range(cols - r):
            p.art(x + c * 4 + r * 2, y - 4 - r * 3, LOG_END)


def plank_stack(p, x, y, w=12, n=4):
    """Sawn planks; y is the bottom row."""
    r = Pic()
    for i in range(n):
        off = int(nz(i, x, 3) * 2)
        r.hl(x + off, x + w - 1 - (1 - off), y - i * 2, P.WOOD[3])
        r.hl(x + off, x + w - 1 - (1 - off), y - i * 2 - 1, P.WOOD[5])
        r.dot(x + w - 2 + off, y - i * 2, P.WOOD[2])
    p.stamp(r)


def rock(p, x, y, R=P.STONE, big=True):
    if big:
        p.art(x, y, """
..KKKK..
.K5544K.
K554433K
K444332K
K333221K
.KKKKKK.
""", R)
    else:
        p.art(x, y, """
.KKK.
K543K
K432K
.KKK.
""", R)


def block(p, x, y, w=7, h=5, R=P.STONE, b=4):
    """Dressed stone block with a lit top face."""
    r = Pic()
    r.rect(x, y, w, 2, at(R, b + 1))
    r.rect(x, y + 2, w, h - 2, at(R, b - 1))
    r.vl(x + w - 1, y + 2, y + h - 1, at(R, b - 2))
    p.stamp(r)


def bush(p, x, y, w=8, h=6, R=P.FOLIAGE, dots=None, seed=0):
    r = Pic()

    def f(dx, dy):
        n = nz(int(dx * 20), int(dy * 20), seed)
        if dots and n > 0.86:
            return dots
        i = 4 if dx + dy < -0.55 else 3 if dx + dy < 0.15 else 2
        return at(R, i + (n > 0.8) - (n < 0.18))
    r.ellipse(x + (w - 1) / 2, y + (h - 1) / 2, (w - 1) / 2, (h - 1) / 2, f)
    p.stamp(r)


def hedge(p, x, y, w, h=5, R=P.FOLIAGE, seed=0):
    """Clipped box hedge."""
    r = Pic()
    for j in range(h):
        for i in range(w):
            n = nz(x + i, y + j, seed, 77)
            r.dot(x + i, y + j, at(R, (4 if j < 2 else 2) + (n > 0.78) - (n < 0.2)))
    p.stamp(r)


def tree(p, x, y, r=6, R=P.FOLIAGE, trunk=5, dots=None, seed=0):
    """Small round tree; (x, y) is the foot of the trunk."""
    q = Pic()
    q.rect(x - 1, y - trunk, 2, trunk + 1, P.WOOD[2])
    q.vl(x - 1, y - trunk, y, P.WOOD[3])
    p.stamp(q)
    bush(p, x - r, y - trunk - 2 * r + 3, 2 * r + 1, 2 * r - 1, R, dots, seed)


def cypress(p, x, y, h=16, R=P.PINE):
    q = Pic()
    for j in range(h):
        half = min(2, j // 2 if j < 4 else 2) if j < h - 2 else 1
        for i in range(-half, half + 1):
            n = nz(x + i, j, 5)
            q.dot(x + i, y - h + j, at(R, 3 - (i > 0) + (i < 0 and n > 0.4) - (n < 0.15)))
    q.dot(x, y, P.WOOD[2])
    p.stamp(q)


def fence_h(p, x0, x1, y, R=P.WOOD, gap=5):
    """Post and rail fence whose feet stand on row y."""
    p.hl(x0, x1, y - 4, R[4])
    p.hl(x0, x1, y - 3, R[1])
    p.hl(x0, x1, y - 1, R[3])
    p.hl(x0, x1, y, R[0])
    for x in list(range(x0, x1, gap)) + [x1]:
        p.vl(x, y - 5, y, R[3])
        p.vl(x + 1, y - 5, y, R[1])
        p.dot(x, y - 6, R[5])


def fence_v(p, x, y0, y1, R=P.WOOD, gap=6):
    p.vl(x, y0 - 4, y1 - 1, R[4])
    p.vl(x + 1, y0 - 4, y1, R[1])
    for y in list(range(y0, y1, gap)) + [y1]:
        p.vl(x, y - 5, y, R[3])
        p.vl(x + 1, y - 5, y, R[1])
        p.dot(x, y - 6, R[5])


def hay(p, x, y):
    p.art(x, y, """
.KKKKKKK.
K4554544K
K3443433K
K0K1K1K0K
K3433432K
K2332322K
.KKKKKKK.
""", P.ROOF_THATCH, **{"1": P.ROOF_THATCH[2], "0": P.ROOF_THATCH[1]})


def wheel(p, x, y, r=3):
    q = Pic()
    q.ellipse(x, y, r, r, lambda dx, dy: P.WOOD[4] if dx * dx + dy * dy > 0.45 else None)
    q.hl(x - r + 1, x + r - 1, y, P.WOOD[3])
    q.vl(x, y - r + 1, y + r - 1, P.WOOD[3])
    q.dot(x, y, P.METAL[4])
    p.stamp(q, P.INK)


def cart(p, x, y, load=P.EARTH, lumps=True):
    """Handcart with a heaped load."""
    p.art(x, y, """
...aabba......
..abbccbba....
.K4444444444K.
.K3333333332KK
.K2222222221K4
..KKKKKKKKKK..
""", P.WOOD, a=load[2], b=load[3], c=load[4])
    wheel(p, x + 6, y + 6, 2)


def anvil(p, x, y):
    p.art(x, y, """
KKKKKKK.
4455443K
KK332KKK
.K22K...
K2211K..
K4332K..
KKKKKK..
""", P.METAL)


def bench(p, x, y, w=8):
    p.hl(x, x + w - 1, y, P.WOOD[5])
    p.hl(x, x + w - 1, y + 1, P.WOOD[3])
    p.hl(x, x + w - 1, y + 2, P.INK)
    p.dots([(x + 1, y + 3), (x + w - 2, y + 3)], P.WOOD[1])


def fire(p, x, y, frame=0, w=5):
    """Open flame sitting on row y; also glows at night."""
    shapes = ["..3..\n.343.\n23542\n24542\n.343.", ".3...\n.33..\n23432\n24542\n.353.", "...3.\n..33.\n23432\n24543\n.343.", "..3..\n..33.\n23443\n24552\n.343."]
    for j, row in enumerate(shapes[frame % 4].split("\n")):
        for i, ch in enumerate(row[:w]):
            if ch != ".":
                p.dot(x + i, y - 4 + j, P.FIRE[int(ch)], P.FIRE[int(ch)])


def glow_mouth(p, x, y, w, h, frame=0):
    """Arched furnace mouth full of embers; (x, y) is its top-left."""
    for j in range(h):
        for i in range(w):
            if j == 0 and i in (0, w - 1) and w > 3:
                continue
            e = min(i, w - 1 - i, j)
            n = nz(i, j, frame, 9)
            k = 2 + min(2, e) + (n > 0.6) - (n < 0.25) - (j < 2)
            c = at(P.FIRE, max(1, min(5, k)))
            p.dot(x + i, y + j, c, c)


def pile(p, x, y, w, h, R, seed=0, spark=None):
    """Heap of loose stuff (ore, clay, coal); y is the bottom row, x the left edge."""
    r = Pic()
    for i in range(w):
        d = abs(i - (w - 1) / 2) / (w / 2)
        top = round(h * (1 - d * d) + nz(i // 2, seed) * 1.4 - 0.5)
        for j in range(max(1, top)):
            n = nz(x + i, j, seed, 1)
            k = 3 + (j >= top - 1) - (i > w * 0.6) - (n < 0.25) + (n > 0.85)
            r.dot(x + i, y - j, spark if spark and n > 0.88 else at(R, k))
    p.stamp(r)


def sheep(p, x, y, frame=0, flip=False):
    up = "..KKKKK..\n.K55545KK\nK55555443\nK55454K33\nK4544443K\n.KKKKKKK.\n.K.K.K.K."
    down = "..KKKKK..\n.K55545K.\nK55555445K\nK55454444K\nK454444K33\n.KKKKKKK3K\n.K.K.K.K.K"
    p.art(x, y, down if frame else up, P.PLASTER, **{"3": P.INK_SOFT}, flip=flip)


def sign(p, x, y, icon, R=P.WOOD):
    """Hanging shop sign: a 7x6 board with 3-row icon art in `icon` (rows, letter colours)."""
    p.hl(x - 1, x + 6, y - 2, P.METAL[1])
    p.dots([(x + 1, y - 1), (x + 5, y - 1)], P.METAL[3])
    r = Pic()
    r.rect(x, y, 7, 6, R[4])
    r.hl(x, x + 6, y + 5, R[3])
    p.stamp(r)
    rows, cols = icon
    p.art(x + 1, y + 1, rows, **cols)


def flowers(p, x, y, w, h, seed=0, dens=0.3, cols=(P.BLOSSOM[3], P.GOLD[4], P.CLOTH_RED[3], P.MAGIC[3], P.SNOW[5])):
    for j in range(h):
        for i in range(w):
            n = nz(x + i, y + j, seed, 55)
            if n < dens:
                p.dot(x + i, y + j, cols[int(nz(i, j, seed) * len(cols))])


def pot(p, x, y, R=P.ROOF_RED):
    p.art(x, y, "K444K\n.323.\nK4332\nK3332\n.K2K.".replace("K", "1"), R)
