"""Pixel tools for the interface art.

Two ways to draw:

* `Pix` puts exact palette colours down (panels, portraits, scenes).
* `Icon` works in *materials*: you draw silhouettes in letters ("w" wood, "m" metal, ...) and it adds
  north-west light, south-east shade and the ink outline, which keeps a few hundred icons consistent.
"""

import palette as P
from PIL import Image, ImageDraw

# letter: (ramp, base level). Lit pixels go one level up, shaded ones one down.
MATERIALS = {
    "w": (P.WOOD, 3), "d": (P.WOOD, 2), "s": (P.STONE, 4), "S": (P.STONE, 2), "m": (P.METAL, 4), "M": (P.METAL, 2),
    "g": (P.GOLD, 3), "G": (P.GOLD, 2), "r": (P.CLOTH_RED, 2), "q": (P.ROOF_RED, 3), "b": (P.ROOF_BLUE, 2), "B": (P.ROOF_BLUE, 4),
    "a": (P.WATER, 3), "f": (P.FOLIAGE, 3), "F": (P.PINE, 2), "l": (P.GRASS, 4), "p": (P.PLASTER, 4), "t": (P.ROOF_THATCH, 3),
    "e": (P.EARTH, 3), "E": (P.EARTH, 2), "v": (P.MAGIC, 3), "V": (P.MAGIC, 1), "i": (P.FIRE, 3), "I": (P.FIRE, 2),
    "o": (P.AUTUMN, 3), "O": (P.AUTUMN, 2), "n": (P.SNOW, 4), "N": (P.SNOW, 2), "c": (P.BLOSSOM, 3), "C": (P.BLOSSOM, 2),
    "h": (P.SKIN[0], 2), "H": (P.SKIN[1], 2), "T": (P.TEAM, 2), "z": (P.SAND, 3),
}
FLAT = {"k": P.INK, "x": P.INK_SOFT, "y": P.WINDOW_LIT[1], "Y": P.WINDOW_LIT[2]}


def scale2(img, k=2):
    return img.resize((img.width * k, img.height * k), Image.NEAREST)


def outline(img, color=P.INK, diagonal=False, sides="nsew"):
    """One pixel of `color` around everything opaque. The image must leave room for it."""
    src, out = img.load(), img.copy()
    dst = out.load()
    steps = [d for d, s in (((0, 1), "n"), ((0, -1), "s"), ((1, 0), "w"), ((-1, 0), "e")) if s in sides]
    if diagonal:
        steps += [(1, 1), (-1, 1), (1, -1), (-1, -1)]
    for y in range(img.height):
        for x in range(img.width):
            if src[x, y][3]:
                continue
            for dx, dy in steps:
                if 0 <= x + dx < img.width and 0 <= y + dy < img.height and src[x + dx, y + dy][3]:
                    dst[x, y] = color
                    break
    return out


def recolor(img, table):
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            px[x, y] = table.get(px[x, y], px[x, y])
    return out


def _dedent(art):
    rows = [r for r in art.split("\n") if r.strip()]
    cut = min(len(r) - len(r.lstrip(" ")) for r in rows)
    return [r[cut:].rstrip() for r in rows]


class Pix:
    """An image with bounds-checked drawing in exact colours."""

    def __init__(self, w, h, fill=P.CLEAR):
        self.img = Image.new("RGBA", (w, h), fill)
        self.w, self.h, self.px = w, h, self.img.load()
        self.draw = ImageDraw.Draw(self.img)

    def dot(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[x, y] = c

    def get(self, x, y):
        return self.px[x, y] if 0 <= x < self.w and 0 <= y < self.h else P.CLEAR

    def dots(self, points, c):
        for x, y in points:
            self.dot(x, y, c)

    def rect(self, x, y, w, h, c):
        if w > 0 and h > 0:
            self.draw.rectangle((x, y, x + w - 1, y + h - 1), fill=c)

    def line(self, x0, y0, x1, y1, c, width=1):
        self.draw.line((x0, y0, x1, y1), fill=c, width=width)

    def poly(self, points, c):
        self.draw.polygon([(round(x), round(y)) for x, y in points], fill=c)

    def ell(self, cx, cy, rx, ry, c):
        """Filled ellipse. Use half values for even sizes."""
        for y in range(max(0, int(cy - ry) - 1), min(self.h, int(cy + ry) + 2)):
            for x in range(max(0, int(cx - rx) - 1), min(self.w, int(cx + rx) + 2)):
                if ((x - cx) / (rx + 0.35)) ** 2 + ((y - cy) / (ry + 0.35)) ** 2 <= 1:
                    self.px[x, y] = c

    def art(self, art, key, x=0, y=0):
        for j, row in enumerate(_dedent(art)):
            for i, ch in enumerate(row):
                if ch in key:
                    self.dot(x + i, y + j, key[ch])

    def paste(self, img, x=0, y=0):
        img = img.img if isinstance(img, Pix) else img
        self.img.alpha_composite(img, (max(x, 0), max(y, 0)), (max(-x, 0), max(-y, 0)))
        self.px, self.draw = self.img.load(), ImageDraw.Draw(self.img)

    def flip(self):
        out = Pix(self.w, self.h)
        out.paste(self.img.transpose(Image.FLIP_LEFT_RIGHT))
        return out


class Icon:
    """A small emblem drawn in materials. Later parts sit on top; `cut` rings them with ink."""

    def __init__(self, w=16, h=16):
        self.w, self.h = w, h
        self.cell = {}  # (x, y) -> (part, letter, level or None)
        self.part = 0

    def _put(self, cells, cut):
        self.part += 1
        cells = {k: v for k, v in cells.items() if 0 <= k[0] < self.w and 0 <= k[1] < self.h}
        if cut:
            for x, y in cells:
                for n in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if n not in cells and n in self.cell:
                        self.cell[n] = (self.part, "k", None)
        for k, (ch, lv) in cells.items():
            self.cell[k] = (self.part, ch, lv)
        return self

    def art(self, art, x=None, y=None, cut=False, swap=None, flip=False):
        """Letters are materials, "+"/"-" are a glint or a deep shade of whatever is to their left."""
        rows = _dedent(art)
        width = max(map(len, rows))
        x = (self.w - width) // 2 if x is None else x
        y = (self.h - len(rows)) // 2 if y is None else y
        cells, last = {}, "s"
        for j, row in enumerate(rows):
            for ch in row:  # a shade that starts a row borrows the row's first material, or the row above's
                ch = (swap or {}).get(ch, ch)
                if ch in MATERIALS:
                    last = ch
                    break
            for i, ch in enumerate(row):
                if ch in ". ":
                    continue
                lv = None
                if ch in "+-":
                    lv = 5 if ch == "+" else max(0, MATERIALS[last][1] - 2)
                    ch = last
                else:
                    ch = (swap or {}).get(ch, ch)
                last = ch if ch in MATERIALS else last
                cells[(x + (width - 1 - i if flip else i), y + j)] = (ch, lv)
        return self._put(cells, cut)

    def _shape(self, m, cut, lv, paint):
        tmp = Pix(self.w, self.h)
        paint(tmp)
        return self._put({(x, y): (m, lv) for y in range(self.h) for x in range(self.w) if tmp.px[x, y][3]}, cut)

    def rect(self, m, x, y, w, h, cut=False, lv=None):
        return self._shape(m, cut, lv, lambda t: t.rect(x, y, w, h, P.INK))

    def line(self, m, x0, y0, x1, y1, width=1, cut=False, lv=None):
        return self._shape(m, cut, lv, lambda t: t.line(x0, y0, x1, y1, P.INK, width))

    def poly(self, m, points, cut=False, lv=None):
        return self._shape(m, cut, lv, lambda t: t.poly(points, P.INK))

    def ell(self, m, cx, cy, rx, ry=None, cut=False, lv=None):
        return self._shape(m, cut, lv, lambda t: t.ell(cx, cy, rx, rx if ry is None else ry, P.INK))

    def ring(self, m, cx, cy, r, width=1, cut=False):
        def paint(t):
            t.ell(cx, cy, r, r, P.INK)
            t.ell(cx, cy, r - width, r - width, P.CLEAR)
        return self._shape(m, cut, None, paint)

    def dot(self, m, *points, lv=None):
        for x, y in points:
            self.cell[(x, y)] = (self.part, m, lv)
        return self

    def erase(self, *points):
        for p in points:
            self.cell.pop(p, None)
        return self

    def add(self, other, x=0, y=0, cut=False):
        """Stamps another icon's materials."""
        base = self.part
        self._put({(i + x, j + y): ("k", None) for (i, j) in other.cell}, cut)
        for (i, j), (part, ch, lv) in other.cell.items():
            if 0 <= i + x < self.w and 0 <= j + y < self.h:
                self.cell[(i + x, j + y)] = (base + part + 1, ch, lv)
        self.part = base + other.part + 2
        return self

    def image(self, ink=P.INK):
        out = Pix(self.w, self.h)
        for (x, y), (part, ch, lv) in self.cell.items():
            if ch in FLAT:
                out.dot(x, y, FLAT[ch])
                continue
            ramp, base = MATERIALS[ch]
            if lv is None:
                def same(nx, ny):
                    c = self.cell.get((nx, ny))
                    return c is not None and c[0] == part and c[1] == ch
                lit = not same(x, y - 1) or not same(x - 1, y)
                shade = not same(x, y + 1) or not same(x + 1, y)
                lv = base + lit - shade
            out.dot(x, y, ramp[max(0, min(len(ramp) - 1, lv))])
        return outline(out.img, ink) if ink else out.img
