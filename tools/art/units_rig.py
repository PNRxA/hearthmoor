"""A tiny sprite rig: pixels are placed relative to the anchor (centre of the feet), then cropped.

`x` grows east and `y` grows south; the ground line is the row y = -1, so a figure lives at negative y.
Figures are painted without outlines; `Fig.outlined` wraps the finished silhouette in INK.
"""

import math

import palette as P
from lib import canvas

SIDES = ((1, 0), (-1, 0), (0, 1), (0, -1))

GLYPHS = {
    "#": P.INK, "E": P.INK, "o": P.INK_SOFT,
    "1": P.TEAM[0], "2": P.TEAM[1], "3": P.TEAM[2], "4": P.TEAM[3],
    "J": P.METAL[0], "K": P.METAL[1], "L": P.METAL[2], "M": P.METAL[3], "N": P.METAL[4], "O": P.METAL[5],
    "g": P.GOLD[1], "G": P.GOLD[2], "Y": P.GOLD[3], "W": P.GOLD[4],
    "x": P.WOOD[0], "y": P.WOOD[1], "z": P.WOOD[2], "Z": P.WOOD[3], "@": P.WOOD[4],
    "c": P.ROOF_THATCH[1], "C": P.ROOF_THATCH[2], "D": P.ROOF_THATCH[3], "d": P.ROOF_THATCH[4],
    "a": P.EARTH[0], "f": P.EARTH[1], "F": P.EARTH[2], "k": P.EARTH[3], "l": P.EARTH[4],
    "b": P.PLASTER[2], "B": P.PLASTER[4], "n": P.PLASTER[1],
    "!": P.CLOTH_RED[0], "$": P.CLOTH_RED[1], "%": P.CLOTH_RED[2], "&": P.CLOTH_RED[3],
}


def glyphs(skin=0, hair=None, cloth=None, **extra):
    """The glyph map of one character. `cloth` fills t u v w, skin fills p q r s, hair fills h H j."""
    g = dict(GLYPHS)
    g.update(zip("pqrs", P.SKIN[skin]))
    if hair:
        g.update(zip("hHj", hair))
    if cloth:
        g.update(zip("tuvw", cloth))
    g.update(extra)
    return g


class Fig:
    def __init__(self, g=GLYPHS):
        self.px, self.over, self.g = {}, {}, g

    def color(self, c):
        return self.g[c] if isinstance(c, str) else c

    def dot(self, x, y, c):
        self.px[(round(x), round(y))] = self.color(c)

    def rect(self, x, y, w, h, c):
        for j in range(h):
            for i in range(w):
                self.dot(x + i, y + j, c)

    def art(self, rows, x, y, flip=False):
        """Stamp ASCII art with its top left at (x, y). '.' and ' ' are empty."""
        for j, row in enumerate(rows):
            for i, ch in enumerate(row[::-1] if flip else row):
                if ch not in ". ":
                    self.dot(x + i, y + j, ch)

    def line(self, x0, y0, x1, y1, c):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        n = math.ceil(n)
        for i in range(n + 1):
            self.dot(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c)

    def ray(self, x, y, angle, start, colors):
        """Pixels marching from (x, y) in a direction (degrees, counter-clockwise from east), one per colour."""
        a = math.radians(angle)
        dx, dy = math.cos(a), -math.sin(a)
        k = 1 / max(abs(dx), abs(dy))
        for i, c in enumerate(colors):
            if c != ".":
                self.dot(x + dx * k * (start + i), y + dy * k * (start + i), c)

    def solid(self):
        """Fill pinholes left by rotated shapes."""
        for x, y in {(x + i, y + j) for x, y in self.px for i, j in SIDES} - set(self.px):
            near = [self.px[(x + i, y + j)] for i, j in SIDES if (x + i, y + j) in self.px]
            if len(near) >= 3:
                self.px[(x, y)] = near[0]
        return self

    def glow(self, x, y, c):
        """A pixel painted after the outline: sparks, swooshes, flashes."""
        self.over[(round(x), round(y))] = self.color(c)

    def arc(self, x, y, r, a0, a1, colors):
        """A swoosh. The colour list runs along the arc from its tail to its head."""
        n = int(abs(a1 - a0) / 90 * r * 1.8) + 1
        for i in range(n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n)
            self.glow(x + math.cos(a) * r, y - math.sin(a) * r, colors[min(i * len(colors) // (n + 1), len(colors) - 1)])

    def add(self, other, edge=None, dx=0, dy=0):
        """Paint another figure on top; `edge` outlines it, but only where it overlaps this figure."""
        dx, dy = round(dx), round(dy)
        if edge:
            for (x, y) in other.px:
                for i, j in SIDES:
                    q = (x + i, y + j)
                    if q not in other.px and (q[0] + dx, q[1] + dy) in self.px:
                        self.px[(q[0] + dx, q[1] + dy)] = edge
        for (x, y), c in other.px.items():
            self.px[(x + dx, y + dy)] = c
        for (x, y), c in other.over.items():
            self.over[(x + dx, y + dy)] = c
        return self

    def moved(self, dx, dy):
        return Fig(self.g).add(self, None, dx, dy)

    def outlined(self, ink=P.INK):
        out = {}
        for (x, y) in self.px:
            for i, j in SIDES:
                q = (x + i, y + j)
                if q not in self.px:
                    out[q] = ink
        out.update(self.px)
        out.update(self.over)
        return out


def render(sheets):
    """Turn {id: [Fig, ...]} into equally sized frames. Returns ({id: [Image]}, ox, oy)."""
    drawn = {k: [f.outlined() for f in figs] for k, figs in sheets.items()}
    pts = [p for figs in drawn.values() for f in figs for p in f]
    x0, x1 = min(p[0] for p in pts), max(p[0] for p in pts)
    y0, y1 = min(p[1] for p in pts), max(p[1] for p in pts)
    out = {}
    for k, figs in drawn.items():
        out[k] = []
        for f in figs:
            im = canvas(x1 - x0 + 1, y1 - y0 + 1)
            for (x, y), c in f.items():
                im.putpixel((x - x0, y - y0), c)
            out[k].append(im)
    return out, -x0, -y0
