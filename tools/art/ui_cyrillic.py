"""Cyrillic for the interface fonts, which have none: drawn here in the manner of their Latin letters. Used by ui_fonts.py.

Every letter is a set of pixels with (0, 0) at the left end of the base line. Those that look like Latin ones are taken from the font, and
the rest are put together from stems, bars and bowls that are as thick as those of the font.
"""

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

LATIN = {
    "А": "A", "В": "B", "Е": "E", "Ё": "Ë", "З": "3", "К": "K", "М": "M", "Н": "H", "О": "O", "Р": "P", "С": "C", "Т": "T", "Х": "X",
    "а": "a", "е": "e", "ё": "ë", "о": "o", "р": "p", "с": "c", "у": "y", "х": "x", "І": "I", "Ї": "Ï", "і": "i", "ї": "ï",
}


class Kit:
    """Stems `s` and bars `t` thick, letters `w` wide, corners cut by `r`."""

    def __init__(self, s, t, w, r, foot):
        self.s, self.t, self.w, self.r, self.foot = s, t, w, r, foot

    def box(self, x0, y0, x1, y1):
        return {(x, y) for x in range(x0, x1) for y in range(y0, y1)}

    def bowl(self, x0, y0, x1, y1, corners="lr"):
        """A ring with cut corners on the left or right."""
        out = self.box(x0, y0, x1, y1) - self.box(x0 + self.s, y0 + self.t, x1 - self.s, y1 - self.t)
        for i in range(self.r):
            for j in range(self.r - i):
                for y in (y0 + j, y1 - 1 - j):
                    if "l" in corners:
                        out.discard((x0 + i, y))
                    if "r" in corners:
                        out.discard((x1 - 1 - i, y))
        # The inner corners are filled in turn, which keeps the line as thick.
        if y1 - y0 > 2 * self.t + 1 and x1 - x0 > 2 * self.s + 1:
            for y in (y0 + self.t, y1 - 1 - self.t):
                if "l" in corners:
                    out.add((x0 + self.s, y))
                if "r" in corners:
                    out.add((x1 - 1 - self.s, y))
        return out

    def tail(self, x):
        return self.box(x, -self.foot, x + self.s, self.t)

    def arm(self, x, h, reach):
        """The two arms of a K to the right of a stem that ends at `x`."""
        out = set()
        mid = (h - 1) / 2
        for y in range(h):
            k = round(abs(y - mid) / mid * (reach - self.s) - 0.2)
            out |= self.box(x + max(k, 0), y, x + max(k, 0) + self.s, y + 1)
        return out | self.box(x, h // 2 - 1, x + 1, (h + 1) // 2 + 1)

    def letter(self, c, h):
        """A letter by its capital, `h` high. Small letters are mostly small capitals."""
        s, t, w = self.s, self.t, self.w
        box, bowl = self.box, self.bowl
        mid = (h - t) // 2
        stem = box(0, 0, s, h)
        far = box(w - s, 0, w, h)
        soft = (h * 3 + 2) // 5 + (t - 2)
        if c == "Б":
            return stem | bowl(0, 0, w, soft, "r") | box(0, h - t, w - 1, h)
        if c == "В":
            return stem | bowl(0, 0, w, mid + t, "r") | bowl(0, mid, w, h, "r")
        if c in "ГҐ":
            out = stem | box(0, h - t, w - 1, h)
            return out | box(w - 1 - s, h, w - 1, h + s) if c == "Ґ" else out
        if c == "Д":
            out = box(0, 0, w + 1, t) | box(0, -self.foot, s, t) | self.tail(w + 1 - s)
            out |= box(w - s, 0, w, h) | box(2, h - t, w, h) | box(2, h // 2, 2 + s, h)
            return out | box(1, t, 1 + s, h // 2)
        if c == "Ж":
            reach = s + 2 + (s - 2)
            right = self.arm(reach + s, h, reach)
            return box(reach, 0, reach + s, h) | right | mirror(right, 2 * reach + s)
        if c == "З":
            out = bowl(0, 0, w, mid + t) | bowl(0, mid, w, h)
            out -= box(0, self.t + 1, s, h - t - 1)
            return out | box(s, mid, w - 1, mid + t)
        if c in "ИЙ":
            out = stem | far
            for y in range(h):
                x = round((w - s) * y / (h - 1))
                out |= box(max(0, x), y, min(w, x + s), y + 1)
            if c == "Й":
                m = w // 2
                out |= {(x, h + 1 + (0 if abs(x + 0.5 - w / 2) < w / 4 else 1)) for x in range(1, w - 1)}
                if s > 2:
                    out |= {(x, y + 1) for x, y in out if y > h} - box(m - 1, h + 2, m + 1, h + 4)
            return out
        if c == "К":
            return stem | self.arm(s, h, w - s - 1)
        if c == "Л":
            out = far | box(1, h - t, w, h) | box(1, t, 1 + s, h)
            return out | box(0, 0, s, t) | {(s, t - 1)}
        if c == "М":
            wide = w + 2 + 2 * (s - 2)
            out = stem | box(wide - s, 0, wide, h)
            for x in range((wide + 1) // 2):
                top = h - max(0, x - s + 1)
                out |= box(x, max(0, top - s - 1), x + 1, top) if x >= s else set()
            return out | mirror(out, wide)
        if c == "Н":
            return stem | far | box(0, mid, w, mid + t)
        if c == "П":
            return stem | far | box(0, h - t, w, h)
        if c == "Т":
            wide = 3 * s
            return box(s, 0, 2 * s, h) | box(0, h - t, wide, h)
        if c == "У":
            out = far | bowl(0, mid - 1, w, h + 9, "l")
            out |= bowl(0, 0, w, h) - box(0, t, w - s, h) - box(0, 0, 1, h)
            return {(x, y) for x, y in out if y < h}
        if c == "Ф":
            wide = 2 * s + 2 * (w - s) // 2 + 1 + (w + s + 1) % 2
            wide += (wide - s) % 2
            low = h < 2 * self.r + 11 - (3 - s) and h <= 11
            ring = bowl(0, 0, wide, h) if low else bowl(0, 1, wide, h - 1)
            a = (wide - s) // 2
            return ring | box(a, -self.foot if low else 0, a + s, h + (self.foot if low else 0))
        if c == "Ц":
            return stem | far | box(0, 0, w, t) | self.tail(w - 1)
        if c == "Ч":
            low = {(x, y) for x, y in bowl(0, mid - 1, w, h + 9, "l") if y < h}
            return low | far
        if c in "ШЩ":
            wide = 5 * s
            out = stem | box(2 * s, 0, 3 * s, h) | box(4 * s, 0, wide, h) | box(0, 0, wide, t)
            return out | self.tail(wide - 1) if c == "Щ" else out
        if c == "Ь":
            return stem | bowl(0, 0, w, soft, "r")
        if c == "Ъ":
            return shift(stem | bowl(0, 0, w, soft, "r"), s) | box(0, h - t, s, h)
        if c == "Ы":
            return stem | bowl(0, 0, w - 1, soft, "r") | box(w + s - 2, 0, w + 2 * s - 2, h)
        if c in "ЭЄ":
            out = bowl(0, 0, w, h) - box(0, t + 1, s + 1, h - t - 1)
            out |= box(s, mid, w - 1, mid + t)
            return mirror(out, w) if c == "Є" else out
        if c == "Ю":
            x = 2 * s - 1
            return stem | box(s, mid, x, mid + t) | bowl(x, 0, x + w, h)
        if c == "Я":
            out = far | bowl(0, mid, w, h, "l")
            leg = box(1, 0, 1 + s, mid) | box(0, 0, s, max(1, mid - 1))
            return out | leg - box(w - s, 0, w, 0)
        raise KeyError(c)


    def small_be(self, cap, h):
        """The one small letter that is not a small capital: a ring with a flag."""
        top = cap - (self.s - 2)
        ring = self.bowl(0, 0, self.w, h - 1)
        neck = self.box(0, self.r, self.s, top - 1) | self.box(1, top - self.t, self.w - 1, top)
        return ring | neck


def mirror(pixels, w):
    return {(w - 1 - x, y) for x, y in pixels}


def shift(pixels, by):
    return {(x + by, y) for x, y in pixels}


def raster(font, name, g):
    """The pixels of a glyph that is drawn on a grid of `g` units."""
    glyphs = font.getGlyphSet()
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    outlines = []
    for op, points in pen.value:
        if op == "moveTo":
            outlines.append([points[0]])
        elif op == "lineTo":
            outlines[-1].append(points[0])
    out = set()
    for x in range(-2, 24):
        for y in range(-6, 24):
            px, py, wind = (x + 0.5) * g, (y + 0.5) * g, 0
            for line in outlines:
                for (x1, y1), (x2, y2) in zip(line, line[1:] + line[:1]):
                    if (y1 <= py) != (y2 <= py) and x1 > px:
                        wind += 1 if y2 > y1 else -1
            if wind:
                out.add((x, y))
    return out


def outline(pixels, g):
    """One glyph whose lines run around the pixels."""
    edges = {}
    for x, y in pixels:
        for a, b, beside in (
            ((x, y), (x, y + 1), (x - 1, y)),
            ((x, y + 1), (x + 1, y + 1), (x, y + 1)),
            ((x + 1, y + 1), (x + 1, y), (x + 1, y)),
            ((x + 1, y), (x, y), (x, y - 1)),
        ):
            if beside not in pixels:
                edges.setdefault(a, []).append(b)
    pen = TTGlyphPen(None)
    while edges:
        start = min(edges)
        line, at, way = [], start, None
        while True:
            ends = edges[at]
            # Where two pixels only touch at a corner, turning right keeps to the same one.
            right = way and (at[0] + way[1], at[1] - way[0])
            end = right if right in ends else ends[0]
            ends.remove(end)
            if not ends:
                del edges[at]
            step = (end[0] - at[0], end[1] - at[1])
            if step != way:
                line.append(at)
            at, way = end, step
            if at == start and at not in edges or at == start and len(line) > 3:
                break
        pen.moveTo((line[0][0] * g, line[0][1] * g))
        for x, y in line[1:]:
            pen.lineTo((x * g, y * g))
        pen.closePath()
    return pen.glyph()


UPPER = "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯІЇЄҐ"


def letters(font, kit, g, cap, small, bearing):
    """All of them: `{letter: (pixels with their bearing, width in pixels) or the Latin letter that is the same}`."""
    cmap = font.getBestCmap()
    out = {}
    for c in UPPER + UPPER.lower() + "№":
        if c in LATIN:
            out[c] = LATIN[c]
            continue
        if c == "Я":
            r = raster(font, cmap[ord("R")], g)
            left, right = min(x for x, _ in r), max(x for x, _ in r) + 1
            pixels = mirror(shift(r, -left), right - left)
        elif c == "№":
            n = shift(raster(font, cmap[ord("N")], g), -bearing)
            at = max(x for x, _ in n) + 2
            wide = 2 * kit.s + (1 if kit.s == 2 else 2)
            ring = kit.box(at, cap - wide - 1, at + wide, cap) - kit.box(at + kit.s - 1, cap - wide + 1, at + wide - kit.s + 1, cap - 2)
            pixels = n | ring | kit.box(at, 1, at + wide, 1 + kit.t)
        else:
            pixels = kit.letter(c.upper(), cap if c.isupper() else small) if c != "б" else kit.small_be(cap, small)
        width = max(x for x, _ in pixels) + 1
        out[c] = (shift(pixels, bearing), width + bearing + 1)
    return out


def add(font, kit, g, cap, small, bearing):
    glyf, hmtx = font["glyf"], font["hmtx"]
    names = font.getGlyphOrder()[:]
    cmap = font.getBestCmap()
    for c, made in letters(font, kit, g, cap, small, bearing).items():
        if isinstance(made, str):
            name = cmap[ord(made)]
        else:
            name = f"uni{ord(c):04X}"
            glyph = outline(made[0], g)
            glyf[name] = glyph
            glyph.recalcBounds(glyf)
            hmtx[name] = (made[1] * g, glyph.xMin)
            names.append(name)
        for table in font["cmap"].tables:
            if table.isUnicode():
                table.cmap[ord(c)] = name
    font.setGlyphOrder(names)
    font["OS/2"].ulUnicodeRange1 |= 1 << 9


# What each font is made of, measured from its Latin letters.
BODY = dict(kit=Kit(s=2, t=2, w=7, r=1, foot=2), g=75, cap=10, small=8, bearing=0)
HEADING = dict(kit=Kit(s=3, t=3, w=10, r=2, foot=3), g=50, cap=15, small=11, bearing=1)
