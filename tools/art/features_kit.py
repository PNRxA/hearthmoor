"""Pixel brush for the nature art: sparse dots, tinted outlines, ground shadows and leafy shading."""

import math

import palette as P
from lib import canvas

SHADOW = P.INK_SOFT[:3] + (84,)


class Brush:
    """A small pixel canvas that ignores dots outside its frame."""

    def __init__(self, w, h):
        self.w, self.h, self.px = w, h, {}

    def dot(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[x, y] = c

    def at(self, x, y):
        return self.px.get((x, y))

    def pixels(self):
        return list(self.px.items())

    def rect(self, x, y, w, h, c):
        for j in range(h):
            for i in range(w):
                self.dot(x + i, y + j, c)

    def line(self, x0, y0, x1, y1, c):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(int(n) + 1):
            self.dot(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n), c)

    def ellipse(self, cx, cy, rx, ry, c):
        for y in range(math.floor(cy - ry), math.ceil(cy + ry) + 1):
            for x in range(math.floor(cx - rx), math.ceil(cx + rx) + 1):
                if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1:
                    self.dot(x, y, c)

    def draw(self, rows, x, y, key):
        """Characters to colours; '.' is transparent."""
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch != ".":
                    self.dot(x + i, y + j, key[ch])

    def over(self, other, dx=0, dy=0):
        for (x, y), c in other.pixels():
            self.dot(x + dx, y + dy, c)

    def ground_shadow(self, cx, cy, rx, ry):
        """A flat translucent shadow under whatever is already drawn."""
        for y in range(math.floor(cy - ry), math.ceil(cy + ry) + 1):
            for x in range(math.floor(cx - rx), math.ceil(cx + rx) + 1):
                if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1 and (x, y) not in self.px:
                    self.dot(x, y, SHADOW)

    def image(self):
        out = canvas(self.w, self.h)
        for p, c in self.px.items():
            out.putpixel(p, c)
        return out


def bounds(rows):
    return max(map(len, rows)), len(rows)


def art(rows, key):
    """An image from rows of characters."""
    b = Brush(*bounds(rows))
    b.draw(rows, 0, 0, key)
    return b.image()


def outline(b, color, only=None):
    """One pixel around the silhouette (of the pixels accepted by `only`)."""
    solid = [p for p, c in b.pixels() if c[3] == 255 and (only is None or only(c))]
    for x, y in solid:
        for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if q not in b.px:
                b.dot(*q, color)


# Raised and sunk pixels in small scalloped clusters, repeated over foliage to break up flat tones.
LEAVES = [
    ".++....-..",
    "+++-..-...",
    "..--...++.",
    "-....+++--",
    "..++..--..",
    ".+++-....+",
    "...--.++..",
    "--...+++-.",
    "...+..--..",
]


def shade_blob(b, clumps, ramp, seed=0):
    """Overlapping leafy clumps (cx, cy, r), painted in order. `ramp` is 5 tones, dark to light."""
    x0, x1 = min(x - r for x, _, r in clumps), max(x + r for x, _, r in clumps)
    y0, y1 = min(y - r for _, y, r in clumps), max(y + r for _, y, r in clumps)
    for n, (cx, cy, r) in enumerate(clumps):
        for y in range(math.floor(cy - r) - 1, math.ceil(cy + r) + 2):
            for x in range(math.floor(cx - r) - 1, math.ceil(cx + r) + 2):
                dx, dy = x - cx, (y - cy) * 1.08
                ang = math.atan2(dy, dx)
                rim = r + 0.45 * math.sin(ang * 5 + n * 1.7 + seed)
                d = math.hypot(dx, dy)
                if d > rim:
                    continue
                own = -(dx * 0.62 + dy * 0.78) / r
                whole = -((x - (x0 + x1) / 2) / (x1 - x0) * 0.9 + (y - (y0 + y1) / 2) / (y1 - y0) * 1.1)
                leaf = {"+": 0.2, "-": -0.2, ".": 0}[LEAVES[(y + 2 * n + seed) % 9][(x + 3 * n + seed) % 10]]
                light = own * 0.75 + whole * 0.75 + leaf
                tone = 4 if light > 0.78 else 3 if light > 0.28 else 2 if light > -0.3 else 1
                if d > rim - 1 and own < -0.45:
                    tone = 1
                b.dot(x, y, ramp[tone])
