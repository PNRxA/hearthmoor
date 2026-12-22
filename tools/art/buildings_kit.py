"""Toolkit for painting buildings: sparse pixel pictures, materials, roofs, walls and openings.

Drawing coordinates are ground pixels: (0, 0) is the north-west corner of the footprint, y grows
south and anything tall reaches into negative y. Materials are functions `(u, v, base) -> colour`
where u runs along a course, v down the surface, and base is an index into the material's ramp.
"""

import math

import lib
import palette as P

# colour -> (ramp, index), so any painted pixel can be shifted lighter or darker along its own ramp
RAMP_OF = {}
for _name, _ramp in P.RAMPS.items():
    for _i, _c in enumerate(_ramp):
        RAMP_OF.setdefault(_c, (_ramp, _i))

# Lit edges get an outline tinted by the material; pale ramps need something darker than their own first shade.
_SOFT_EDGE = {id(P.PLASTER): P.INK_SOFT, id(P.SNOW): P.STONE[0], id(P.SAND): P.EARTH[0], id(P.ROOF_THATCH): P.WOOD[0],
              id(P.WATER): P.WATER[0], id(P.GOLD): P.WOOD[0], id(P.WINDOW_LIT): P.WOOD[0], id(P.SAVANNA): P.EARTH[0],
              id(P.BLOSSOM): P.ROOF_RED[0], id(P.AUTUMN): P.ROOF_RED[0], id(P.GRASS): P.FOLIAGE[0], id(P.TEAM): P.TEAM[0]}


def at(ramp, i):
    return ramp[max(0, min(len(ramp) - 1, i))]


def shift(c, d):
    if c not in RAMP_OF:
        return c
    ramp, i = RAMP_OF[c]
    return at(ramp, i + d)


def nz(*a):
    """Deterministic noise in 0..1 from integers."""
    h = 2166136261
    for v in a:
        h = ((h ^ (int(v) & 0xFFFFFFFF)) * 16777619) & 0xFFFFFFFF
        h ^= h >> 13
    h = (h * 0x5BD1E995) & 0xFFFFFFFF
    return ((h ^ (h >> 15)) & 0xFFFF) / 65536


class Pic:
    """A sparse picture. `lit` holds what each pixel becomes in the night overlay."""

    def __init__(self):
        self.p, self.lit = {}, {}

    def dot(self, x, y, c, lit=None):
        if c is None:
            return
        self.p[x, y] = c
        if lit:
            self.lit[x, y] = lit
        else:
            self.lit.pop((x, y), None)

    def dots(self, pts, c, lit=None):
        for x, y in pts:
            self.dot(x, y, c, lit)

    def erase(self, x, y):
        self.p.pop((x, y), None)
        self.lit.pop((x, y), None)

    def rect(self, x, y, w, h, c):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.dot(i, j, c)

    def hl(self, x0, x1, y, c):
        for x in range(x0, x1 + 1):
            self.dot(x, y, c)

    def vl(self, x, y0, y1, c):
        for y in range(y0, y1 + 1):
            self.dot(x, y, c)

    def line(self, x0, y0, x1, y1, c, thick=1):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(int(n) + 1):
            x, y = math.floor(x0 + (x1 - x0) * i / n + 0.5), math.floor(y0 + (y1 - y0) * i / n + 0.5)
            for t in range(thick):
                self.dot(x + (t if abs(y1 - y0) >= abs(x1 - x0) else 0), y + (t if abs(y1 - y0) < abs(x1 - x0) else 0), c)

    def ellipse(self, cx, cy, rx, ry, c):
        """`c` is a colour or `f(dx, dy) -> colour` with dx, dy in -1..1."""
        for y in range(math.floor(cy - ry), math.ceil(cy + ry) + 1):
            for x in range(math.floor(cx - rx), math.ceil(cx + rx) + 1):
                dx, dy = (x - cx) / (rx + 0.3), (y - cy) / (ry + 0.3)
                if dx * dx + dy * dy <= 1:
                    self.dot(x, y, c(dx, dy) if callable(c) else c)

    def fill(self, x, y, w, h, mat, b, u0=None, v0=None):
        """Paint a rectangle with a material."""
        u0, v0 = x if u0 is None else u0, y if v0 is None else v0
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.dot(i, j, mat(i - u0, j - v0, b))

    def art(self, x, y, rows, r1=P.WOOD, r2=P.METAL, r3=P.TEAM, flip=False, **extra):
        """Stamp hand-drawn pixels. 0-5 index r1, a-f index r2, A-F index r3, K/k ink, `extra` adds letters."""
        for j, row in enumerate(rows.strip("\n").split("\n") if isinstance(rows, str) else rows):
            row = row.strip()
            for i, ch in enumerate(row):
                if ch in "., ":
                    continue
                if ch in extra:
                    c = extra[ch]
                elif ch == "K":
                    c = P.INK
                elif ch == "k":
                    c = P.INK_SOFT
                elif ch.isdigit():
                    c = r1[int(ch)]
                elif "a" <= ch <= "f":
                    c = r2[ord(ch) - 97]
                else:
                    c = r3[ord(ch) - 65]
                self.dot(x + (len(row) - 1 - i if flip else i), y + j, c)

    def blit(self, o, dx=0, dy=0, flip=None):
        """`flip` mirrors around that x before the move."""
        for (x, y), c in o.p.items():
            fx = x if flip is None else 2 * flip - x
            self.dot(fx + dx, y + dy, c, o.lit.get((x, y)))

    def shade(self, pts, d=-1):
        for q in pts:
            if q in self.p and q not in self.lit:
                self.p[q] = shift(self.p[q], d)

    def outline(self, ink=None):
        """Add a 1 px outline: ink on shaded sides, material-tinted on lit ones."""
        add = {}
        for (x, y), c in self.p.items():
            for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                q = (x + dx, y + dy)
                if q in self.p:
                    continue
                if ink:
                    add[q] = ink
                elif dx > 0 or dy > 0:
                    add[q] = P.INK
                elif add.get(q) != P.INK:
                    r = RAMP_OF.get(c, (None, 0))[0]
                    add[q] = _SOFT_EDGE.get(id(r), r[0]) if r else P.INK
        self.p.update(add)
        return self

    def stamp(self, part, ink=None):
        """Outline a part and lay it over this picture."""
        self.blit(part.outline(ink))
        return self


# ---------------------------------------------------------------- materials

def tiles(R, h=3, w=4, var=0.07):
    """Rounded clay tiles or slates in staggered courses."""
    def f(u, v, b):
        c, r = divmod(v, h)
        t, s = divmod(u + (c % 2) * (w // 2), w)
        i, n = b, nz(t, c, w)
        if r == h - 1:
            i -= 1
        elif s == 0:
            i -= 1
        elif n < var:
            i -= 1
        elif n > 1 - var:
            i += 1
        return at(R, i)
    return f


def thatch(R=P.ROOF_THATCH, h=6):
    def f(u, v, b):
        j = int(nz(u, 5) * 3)
        c, r = divmod(v + j, h)
        n = nz(u, c, 11)
        i = b
        if r == h - 1:
            i -= 1
        elif n < 0.22 and r > 0:
            i -= 1
        elif n > 0.8 and r < 4:
            i += 1
        return at(R, i)
    return f


def shingle(R=P.WOOD, h=3):
    """Split wooden shingles of uneven width."""
    def f(u, v, b):
        c, r = divmod(v, h)
        t, s = divmod(u + int(nz(c, 3) * 5), 4)
        cut = 1 + int(nz(t, c, 9) * 3)
        n = nz(t, c, s >= cut)
        i = b - (n < 0.2) + (n > 0.86)
        if r == h - 1 or (s == cut and r == 1):
            i = b - 1
        return at(R, i)
    return f


def planks(R=P.WOOD, w=3, across=False):
    def f(u, v, b):
        if across:
            u, v = v, u
        t, s = divmod(u, w)
        n = nz(t, 21)
        if s == w - 1:
            return at(R, b - 1)
        if nz(t, v // 3, 4) > 0.9:
            return at(R, b - 1)
        return at(R, b + (n > 0.75))
    return f


def logs(R=P.WOOD, h=3):
    def f(u, v, b):
        r = v % h
        i = b + (1 if r == 0 else -1 if r == h - 1 else 0)
        if r == 1 and nz(u // 2, v // h, 8) > 0.88:
            i -= 1
        return at(R, i)
    return f


def stone(R=P.STONE, h=4, w=6):
    """Coursed rubble with lit upper edges."""
    def f(u, v, b):
        c, r = divmod(v, h)
        u += int(nz(c, 17) * w)
        t, s = divmod(u, w)
        n = nz(t, c, 2)
        if r == h - 1 or s == w - 1:
            return at(R, b - 1)
        i = b - (n < 0.2) + (n > 0.8)
        if r == 0 and s == 0:
            i += 1
        return at(R, i)
    return f


def ashlar(R=P.STONE, h=5, w=8):
    """Smooth dressed blocks: mostly flat with fine joints."""
    def f(u, v, b):
        c, r = divmod(v, h)
        s = (u + (c % 2) * (w // 2)) % w
        if r == h - 1 and nz(u // 3, c, 6) > 0.35:
            return at(R, b - 1)
        if s == 0 and r < h - 1 and nz(u // w, c, 7) > 0.3:
            return at(R, b - 1)
        return at(R, b)
    return f


def brick(R=P.ROOF_RED):
    def f(u, v, b):
        c, r = divmod(v, 3)
        t, s = divmod(u + (c % 2) * 2, 4)
        n = nz(t, c, 31)
        if r == 2:
            return at(R, b - 1) if nz(u // 2, c, 5) > 0.3 else at(R, b)
        if s == 3 and n > 0.4:
            return at(R, b - 1)
        return at(R, b + (n > 0.8) - (n < 0.12))
    return f


def plaster(R=P.PLASTER):
    def f(u, v, b):
        n = nz(u // 2, v, 13)
        return at(R, b - (n > 0.95))
    return f


def cobble(R=P.STONE):
    """Ground paving seen from above."""
    def f(u, v, b):
        c, r = divmod(v, 3)
        t, s = divmod(u + (c % 2) * 2, 4)
        n = nz(t, c, 41)
        if s == 3 or r == 2:
            return at(R, b - 1) if nz(u, v, 6) > 0.25 else at(R, b)
        return at(R, b + (n > 0.75) - (n < 0.12))
    return f


THATCH = thatch()
RED = tiles(P.ROOF_RED)
BLUE = tiles(P.ROOF_BLUE)
SLATE = tiles(P.STONE, 3, 5)
WOODEN = shingle()
MOSSY = shingle(P.PINE)
RUBBLE = stone()
SMOOTH = ashlar()
BRICK = brick()
STUCCO = plaster()
BOARDS = planks()
LOGS = logs()
COBBLE = cobble()


# ---------------------------------------------------------------- roofs

def roof_ew(p, x0, x1, yr, ye, mat, b=3, back=2, hip=0, hip_back=None, cap=None, eave=True, shadow=2):
    """Roof whose ridge runs east-west: ridge row `yr`, eaves row `ye`.

    `back` rows of the far slope peek over the ridge. `hip` pulls the ridge ends in and adds
    lit west and shaded east faces whose far corners sit `hip_back` rows below the ridge.
    """
    r = Pic()
    n = max(1, ye - yr)
    hb = hip_back if hip_back is not None else n // 3
    for y in range(yr, ye + 1):
        t = (y - yr) / n
        inset = round(hip * (1 - t))
        for x in range(x0 + inset, x1 - inset + 1):
            r.dot(x, y, mat(x - x0, y - yr, b))
    if hip:
        for i in range(hip):
            t = (hip - i) / hip
            top = yr + round(hb * t)
            for x, d in ((x0 + i, 1), (x1 - i, -1)):
                for y in range(top, ye + 1):
                    if (x, y) not in r.p:
                        r.dot(x, y, mat(y, hip - 1 - i, b + d))
            r.dot(x0 + i, yr + round(n * t), at(*_up(mat, b + 2)))
            r.dot(x1 - i, yr + round(n * t), at(*_up(mat, b)))
    for y in range(yr - back, yr):
        for x in range(x0 + hip, x1 - hip + 1):
            r.dot(x, y, mat(x, y - yr + 30, b + 1))
    cR, ci = cap if cap else _up(mat, b + 2)
    for x in range(x0 + hip, x1 - hip + 1):
        r.dot(x, yr, at(cR, ci if x % 4 else ci - 1))
    if eave:
        for x in range(x0, x1 + 1):
            r.dot(x, ye, mat(1, 0, b - 2) if (x % 4) else mat(1, 0, b - 1))
    _eave_shadow(p, [(x, ye) for x in range(x0, x1 + 1)], shadow)
    p.stamp(r)


def _up(mat, i):
    """Recover the ramp behind a material so trims can match it."""
    ramp, k = RAMP_OF[mat(1, 0, i)]
    return ramp, k


def _eave_shadow(p, pts, n):
    p.shade([(x, y + 2 + j) for x, y in pts for j in range(n)])


def roof_ns(p, cx, hw, apex, k, depth, mat, b=3, barge=P.WOOD, shadow=2, even=False):
    """Roof whose gable faces south: apex at (cx, apex), falling k px per px, running `depth` px north.

    With `even` the ridge is 2 px wide (cx and cx + 1).
    """
    r = Pic()
    ends = []
    for x in range(cx - hw, cx + hw + 1 + even):
        d = cx - x if x <= cx else x - cx - even
        yf = apex + math.floor(d * k + 0.5)
        ends.append((x, yf))
        side = 1 if x < cx else -1
        for y in range(yf - depth, yf + 1):
            r.dot(x, y, mat(y - yf + 60, d - 1, b + side))
        if d == 0:
            for y in range(yf - depth, yf + 1):
                r.dot(x, y, at(*_up(mat, b + (2 if x == cx else 0))))
        if barge:
            r.dot(x, yf, at(barge, 4 if x <= cx else 3))
            r.dot(x, yf - 1, at(barge, 3 if x <= cx else 2))
    _eave_shadow(p, ends, shadow)
    for x, y in ends:   # close any slit between the slope and the wall beneath
        below = [j for j in range(y + 1, y + 7) if (x, j) in p.p]
        if below and abs(x - cx) < hw - 1:
            for j in range(y + 1, below[0]):
                p.dot(x, j, P.INK_SOFT)
    p.stamp(r)


def cone(p, cx, hw, apex, base, mat, b=3, curve=2, power=1.0, even=False, shadow=2):
    """Conical roof with a curved eave."""
    r = Pic()
    ends = []
    for x in range(cx - hw, cx + hw + 1 + even):
        d = (x - cx - even / 2) / (hw + 0.5)
        yb = base + round(curve * math.sqrt(max(0, 1 - d * d)))
        ends.append((x, yb))
        for y in range(apex, yb + 1):
            half = (hw + 0.5) * (max(0, (y - apex + 0.6) / (base - apex + 0.6)) ** power)
            if abs(x - cx - even / 2) > half and y < base:
                continue
            e = (x - cx - even / 2) / max(half, 0.8)
            s = 1 if e < -0.35 else -1 if 0.3 < e < 0.75 else -2 if e >= 0.75 else 0
            sag = round(curve * math.sqrt(max(0, 1 - min(1, e * e))) * (y - apex) / max(1, base - apex))
            r.dot(x, y, mat(round(e * hw) + 40, y - apex - sag + 30, b + s))
        r.dot(x, yb, mat(1, 0, b - 2 if x % 3 else b - 1))
    _eave_shadow(p, ends, shadow)
    p.stamp(r)


def dome(p, cx, hw, top, base, R, b=3, ribs=0, even=False, curve=1, spec=True):
    """Shaded dome in flat bands; `ribs` draws that many meridians."""
    r = Pic()
    h = base - top
    w = hw + 0.5
    c = cx + even / 2
    for x in range(cx - hw, cx + hw + 1 + even):
        d = (x - c) / w
        yt = base - round(h * math.sqrt(max(0, 1 - d * d)) + 0.2)
        yb = base + round(curve * math.sqrt(max(0, 1 - d * d)))
        for y in range(yt, yb + 1):
            e = (y - base) / max(1, h)
            light = -d * 0.75 - e * 0.75
            i = b + (2 if light > 1.02 else 1 if light > 0.62 else 0 if light > 0.12 else -1 if light > -0.35 else -2)
            r.dot(x, y, at(R, i))
    for k in range(ribs):
        a = -1 + 2 * (k + 0.5) / ribs
        for y in range(top, base + curve):
            s = math.sqrt(max(0, 1 - ((y - base) / max(1, h)) ** 2)) if y < base else 1
            x = round(c + math.sin(a * math.pi / 2) * w * s - 0.01)
            if (x, y) in r.p:
                r.shade([(x, y)])
    if spec:
        x, y = round(c - hw * 0.45), round(base - h * 0.72)
        r.dots([(x, y), (x + 1, y)], at(R, b + 2))
    p.stamp(r)


# ---------------------------------------------------------------- walls

def wall(p, x, y, w, h, mat, b=3, foot=None, foot_h=2, east=1, ink=None):
    """South-facing wall whose bottom row is y + h - 1. `foot` is a (material, base) footing."""
    r = Pic()
    r.fill(x, y, w, h, mat, b)
    if foot:
        r.fill(x, y + h - foot_h, w, foot_h, foot[0], foot[1])
    r.shade([(x + w - 1 - i, j) for i in range(east) for j in range(y, y + h)])
    p.stamp(r, ink)


def gable_wall(p, cx, hw, apex, k, y1, mat, b=3, even=False, foot=None, foot_h=2, ink=None):
    """Wall under a south gable: slopes match roof_ns with the same apex and k."""
    r = Pic()
    for x in range(cx - hw, cx + hw + 1 + even):
        d = cx - x if x <= cx else x - cx - even
        for y in range(apex + math.floor(d * k + 0.5), y1 + 1):
            r.dot(x, y, mat(x - cx + 40, y - y1 + 60, b))
        if foot:
            for y in range(y1 - foot_h + 1, y1 + 1):
                r.dot(x, y, foot[0](x - cx + 40, y - y1 + 60, foot[1]))
    r.shade([(cx + hw + even, y) for y in range(apex, y1 + 1)])
    p.stamp(r, ink)


def tower(p, cx, hw, y0, y1, mat, b=3, curve=1, even=False, taper=0, ink=None):
    """Round tower wall lit from the west. `taper` narrows the top by that many px per side."""
    r = Pic()
    c = cx + even / 2
    for y in range(y0, y1 + curve + 1):
        half = hw - round(taper * (y1 - y) / max(1, y1 - y0))
        for x in range(cx - half, cx + half + 1 + even):
            e = (x - c) / (half + 0.5)
            sag = round(curve * math.sqrt(max(0, 1 - e * e)))
            if y > y1 + sag:
                continue
            s = 1 if -0.85 < e < -0.4 else -1 if 0.45 < e < 0.8 else -2 if e >= 0.8 else 0
            r.dot(x, y, mat(round(math.asin(max(-1, min(1, e))) * hw) + 60, y - y0 - sag + 4, b + s))
    p.stamp(r, ink)


def beams(p, x, y, w, h, posts=(), rails=(), braces=(), R=P.WOOD, i=1):
    """Timber framing over a wall: posts at x offsets, rails at y offsets, braces as (x0, y0, x1, y1) offsets."""
    for bx0, by0, bx1, by1 in braces:
        p.line(x + bx0, y + by0, x + bx1, y + by1, R[i + 1])
    for r in rails:
        p.hl(x, x + w - 1, y + r, R[i + 1])
    for q in posts:
        p.vl(x + q, y, y + h - 1, R[i])


def quoins(p, x, y, h, R=P.STONE, i=4, side=1):
    """Alternating corner stones."""
    for j in range(0, h, 2):
        wide = 2 if (j // 2) % 2 else 1
        for k in range(wide):
            for t in range(2):
                if j + t < h:
                    p.dot(x + k * side, y + j + t, R[i - (t == 1)])


def battlement(p, x0, x1, y, R=P.STONE, b=4, step=4, h=3, tooth=None):
    """Merlons standing on row y."""
    tooth = tooth or step // 2 + (step % 2)
    r = Pic()
    for x in range(x0, x1 + 1):
        if (x - x0) % step < tooth:
            for j in range(h):
                r.dot(x, y - j, at(R, b + (j == h - 1) - (x == x1)))
    p.stamp(r)


# ---------------------------------------------------------------- openings

GLASS = (P.DEEP[2], P.DEEP[3], P.WATER[4])


def window(p, x, y, w=2, h=3, frame=P.WOOD[1], arch=False, sill=P.WOOD[4], cross=False, shutters=None, box=False, glass=GLASS):
    """Glazed opening whose glass starts at (x, y); the frame is one px around it. Glows at night."""
    for j in range(-1, h + 1):
        for i in range(-1, w + 1):
            corner = arch and j == -1 and i in (-1, w)
            if not corner:
                p.dot(x + i, y + j, frame)
    for j in range(h):
        for i in range(w):
            if arch and w > 2 and j == 0 and i in (0, w - 1):
                continue
            c = glass[1] if j >= h // 2 + (h > 3) else glass[0]
            if (i, j) == (0, 0) or (w > 3 and (i, j) == (1, 0)) or (h > 4 and (i, j) == (0, 1)):
                c = glass[2]
            hot = 2 if j >= h // 2 and i < w - (w > 2) else 1
            p.dot(x + i, y + j, c, P.WINDOW_LIT[hot])
    if cross:
        for j in range(h):
            p.dot(x + w // 2, y + j, frame)
    if sill:
        p.hl(x - 1, x + w, y + h, sill)
    if shutters:
        for j in range(h + 1):
            p.dot(x - 2, y + j - (j == h), shutters[3 - (j % 2)])
            p.dot(x + w + 1, y + j - (j == h), shutters[2 - (j % 2)])
    if box:
        flower_box(p, x - 1, y + h, w + 2)


def flower_box(p, x, y, w, R=P.BLOSSOM):
    p.hl(x, x + w - 1, y + 1, P.WOOD[2])
    for i in range(w):
        p.dot(x + i, y, (P.FOLIAGE[3], R[3], P.FOLIAGE[2], P.GOLD[4])[(i + x) % 4])


def door(p, x, y1, w=5, h=8, R=P.WOOD, i=2, arch=True, frame=P.WOOD[0], jamb=None, lamp=False, step=True):
    """Boarded door whose threshold row is y1; x is its left board."""
    for j in range(-1, h):
        for q in range(-1, w + 1):
            if arch and j == -1 and q in (-1, w):
                continue
            p.dot(x + q, y1 - h + 1 + j, jamb or frame)
    for j in range(h):
        for q in range(w):
            if arch and w > 3 and j == 0 and q in (0, w - 1):
                continue
            p.dot(x + q, y1 - h + 1 + j, at(R, i + (q % 2 == 0) - (j == 0)))
    p.dot(x + w - 2, y1 - h // 2 + 1, P.GOLD[4])
    if step:
        p.hl(x - 1, x + w, y1 + 1, P.STONE[4])
    if lamp:
        lantern(p, x + w + 1, y1 - h + 1)


def lantern(p, x, y):
    p.dot(x, y, P.METAL[0])
    p.dot(x, y + 1, P.GOLD[4], P.WINDOW_LIT[2])
    p.dot(x, y + 2, P.GOLD[2], P.WINDOW_LIT[1])


def chimney(p, x, y, h, w=4, mat=BRICK, b=2, pot=False):
    """Chimney stack with its cap top at row y."""
    r = Pic()
    r.fill(x, y, w, h, mat, b)
    r.shade([(x + w - 1, j) for j in range(y, y + h)])
    r.shade([(x, j) for j in range(y + 2, y + h)], 1)
    ramp, _ = RAMP_OF[mat(1, 0, b)]
    r.hl(x - 1, x + w, y + 1, at(ramp, b + 1))
    r.hl(x, x + w - 1, y, P.INK_SOFT)
    r.dot(x, y, at(ramp, b + 1))
    p.stamp(r)


# ---------------------------------------------------------------- banners

def flag(p, x, y, frame, h=10, w=7, tall=4, n=4, finial=True):
    """TEAM pennant on a pole whose foot is (x, y), waving over n frames."""
    top = y - h
    p.vl(x, top, y, P.WOOD[1])
    p.vl(x - 1, top + 1, y, P.WOOD[4])
    if finial:
        p.dots([(x - 1, top), (x, top)], P.GOLD[4])
        p.dot(x, top - 1, P.GOLD[3])
    r = Pic()
    for i in range(w):
        ph = (i - frame * 8 // n) % 8      # a one-pixel ripple travelling away from the pole
        dy = 1 if ph >= 4 and i > 0 else 0
        for j in range(tall):
            if i == w - 1 and tall // 2 - 1 <= j < tall - tall // 2 + 1 - tall % 2 and tall > 3:
                continue        # swallow tail
            c = P.TEAM[1] if j == tall - 1 or ph in (4, 5) else P.TEAM[3] if j == 0 or (ph == 1 and j < 2) else P.TEAM[2]
            r.dot(x + 1 + i, top + 1 + j + dy, c)
    r.outline()
    for q, c in r.p.items():
        if q[0] > x:
            p.dot(*q, c)


def hanging(p, x, y, w=5, h=9, emblem=True, rod=True):
    """Vertical TEAM banner on a wall with a swallow tail."""
    if rod:
        p.hl(x - 1, x + w, y - 1, P.WOOD[4])
    for i in range(w):
        for j in range(h - (1 if i == w // 2 else 0)):
            p.dot(x + i, y + j, P.TEAM[3] if i == 0 else P.TEAM[1] if i == w - 1 or j == 0 else P.TEAM[2])
    if emblem and w >= 5:
        p.dots([(x + w // 2, y + 2), (x + w // 2 - 1, y + 3), (x + w // 2 + 1, y + 3), (x + w // 2, y + 4)], P.GOLD[4])


def awning(p, x, y, w, h=5, stripe=2, R=P.TEAM, alt=P.PLASTER, ink=None):
    """Striped market awning with scalloped hem, sloping south."""
    r = Pic()
    for i in range(w):
        team = (i // stripe) % 2 == 0
        for j in range(h):
            if j == h - 1 and i % stripe == stripe - 1 and stripe > 2:
                continue
            c = at(R, (3 if j == 0 else 1 if j >= h - 1 else 2) + (len(R) > 4)) if team else at(alt, 5 if j == 0 else 3 if j >= h - 1 else 4)
            r.dot(x + i, y + j, c)
    p.stamp(r, ink)


# ---------------------------------------------------------------- ground

def patch(p, cx, cy, rx, ry, R=P.EARTH, b=3, seed=0, specks=True):
    """Ragged worn-earth patch."""
    for y in range(int(cy - ry), int(cy + ry) + 1):
        for x in range(int(cx - rx), int(cx + rx) + 1):
            dx, dy = (x - cx) / rx, (y - cy) / ry
            if dx * dx + dy * dy < 0.72 + 0.4 * nz(x // 2, y, seed):
                n = nz(x, y, seed, 3)
                p.dot(x, y, at(R, b + ((n > 0.94) - (n < 0.08) if specks else 0)))


def yard(p, x, y, w, h, mat=None, b=3, R=P.EARTH, seed=0, rag=2):
    """Rectangular yard with nibbled edges."""
    for j in range(h):
        for i in range(w):
            e = min(i, j, w - 1 - i, h - 1 - j)
            if e < rag and nz((x + i) // 2, (y + j) // 2, seed) < 0.5 - 0.2 * e:
                continue
            if min(i, w - 1 - i) + min(j, h - 1 - j) < 2:
                continue
            n = nz(x + i, y + j, seed, 3)
            p.dot(x + i, y + j, mat(i, j, b) if mat else at(R, b + (n > 0.95) - (n < 0.07)))


def contact(p, x0, x1, y):
    """Contact shadow under a wall base, leaning south-east."""
    for x in range(x0 + 2, x1 + 2):
        if (x, y) not in p.p:
            p.dot(x, y, P.INK_SOFT)


# ---------------------------------------------------------------- output

def emit(atlas, sid, frames, size, fps=0, smoke=None, night=True, **extra):
    """Crop frames to a common box that contains the footprint and add them (plus the night overlay)."""
    frames = frames if isinstance(frames, list) else [frames]
    s = size * 16
    xs = [q[0] for f in frames for q in f.p] + [0, s - 1]
    ys = [q[1] for f in frames for q in f.p] + [0, s - 1]
    x0, y0, w, h = min(xs), min(ys), max(xs) - min(xs) + 1, max(ys) - min(ys) + 1

    def bake(d):
        im = lib.canvas(w, h)
        for (x, y), c in d.items():
            im.putpixel((x - x0, y - y0), c)
        return im

    if smoke:
        extra["smoke"] = [smoke[0] - x0, smoke[1] - y0]
    atlas.add(sid, [bake(f.p) for f in frames], ox=-x0, oy=-y0, fps=fps if len(frames) > 1 else 0, **extra)
    if night and any(f.lit for f in frames):
        same = all(f.lit == frames[0].lit for f in frames)
        lit = frames[:1] if same else frames
        atlas.add(sid + "/night", [bake(f.lit) for f in lit], ox=-x0, oy=-y0, fps=0 if same else fps)
