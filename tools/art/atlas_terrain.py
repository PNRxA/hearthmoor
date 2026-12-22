"""Ground: dual-grid terrain sheets, shoreline, roads, bridges and territory borders.

A dual-grid cell is centred on a tile corner. Its coverage comes from a smooth field over the four corners plus
periodic noise, so a boundary leaves a cell exactly where the neighbouring cell picks it up. Cells are painted on a
padded grid (`PAD` px each side) so rims, scarps and shadows agree across cells too.

Every terrain is made twice from the same painters:
* `t/<id>` and `t/<id>/v0..v3`: one 16 px pattern, usable anywhere in any order.
* `t/<id>/wide`: a 64 px pattern as 4x4 blocks of mask sheets, block = corner position mod 4. This is the good one.
"""

import random

import numpy as np
from PIL import Image

import palette as P
from lib import Atlas

N = 16
WIDE = 64
PAD = 16
FULL = N + 2 * PAD
CORE = slice(PAD, PAD + N)
PX = 0.094  # change of the corner field per pixel at a straight boundary
FRAMES = 4
SHADOW = P.INK_SOFT[:3] + (84,)

YY, XX = np.mgrid[0:FULL, 0:FULL] - PAD


# --- periodic patterns ------------------------------------------------------------------------------------------------

def noise(seed, size, low, high, sharp=False):
    """Noise in -1..1 with period `size`; wave numbers run from `low` to `high`."""
    rng = random.Random(f"{seed}/{size}")
    y, x = np.mgrid[0:size, 0:size]
    out = np.zeros((size, size))
    for a in range(-high, high + 1):
        for b in range(high + 1):
            f = np.hypot(a, b)
            if low <= f <= high:
                wave = np.cos(2 * np.pi * (a * x + b * y) / size + rng.uniform(0, 6.28))
                out += rng.uniform(0.3, 1) * (1 - 2 * np.abs(wave) if sharp else wave) / f ** 0.8
    return out / np.abs(out).max()


def edge_noise(seed, size, sharp=False):
    return noise(seed, size, 1, 2, sharp) if size == N else noise(seed, size, 3, 11, sharp)


def view(pattern, i, j):
    """The padded surroundings of cell (i, j) in a periodic pattern."""
    size = pattern.shape[0]
    return pattern[np.ix_((np.arange(FULL) - PAD + j * N) % size, (np.arange(FULL) - PAD + i * N) % size)]


def fill(size, color):
    out = np.zeros((size, size, 4), np.uint8)
    out[:] = color
    return out


def stamp(tex, art, x, y, key):
    """Draw rows of characters into `tex`, wrapping at the edges. `key` maps characters to colours."""
    size = tex.shape[0]
    for j, row in enumerate(art.split("|")):
        for i, ch in enumerate(row):
            if ch != ".":
                tex[(y + j) % size, (x + i) % size] = key[ch]


class Scatter:
    """Evenly spaced random spots. On a 16 px pattern they keep off the rim so variants join in any order."""

    def __init__(self, seed, size):
        self.rng, self.size, self.taken = random.Random(f"scatter/{seed}/{size}"), size, []

    def spots(self, per_wide, w, h, gap=5):
        """About `per_wide` spots per 64x64 px for art of w x h."""
        size = self.size
        want = per_wide * size * size / WIDE ** 2
        count = int(want + (self.rng.random() if size == N else 0.5))
        out = []
        for _ in range(count * 30):
            if len(out) == count:
                break
            if size == N:
                x, y = self.rng.randint(1, max(1, N - 1 - w)), self.rng.randint(1, max(1, N - 1 - h))
            else:
                x, y = self.rng.randrange(size), self.rng.randrange(size)
            cx, cy = x + w / 2, y + h / 2

            def apart(p):
                dx, dy = abs(p[0] - cx), abs(p[1] - cy)
                return np.hypot(min(dx, size - dx), 1.3 * min(dy, size - dy))
            if all(apart(p) >= gap for p in self.taken):
                self.taken.append((cx, cy))
                out.append((x, y))
        return out

    def stamps(self, tex, key, *arts, gap=5):
        """`arts` are (art, how many per 64x64 px)."""
        for art, per_wide in arts:
            rows = art.split("|")
            for x, y in self.spots(per_wide, max(map(len, rows)), len(rows), gap):
                stamp(tex, art, x, y, key)


def patches(seed, size, share):
    """Soft organic areas covering about `share` of the pattern."""
    if size == N:
        y, x = np.mgrid[0:N, 0:N]
        rng = random.Random(f"patch/{seed}")
        if rng.random() > share * 1.8:
            return np.zeros((N, N), bool)
        cx, cy, rx, ry = rng.uniform(6, 10), rng.uniform(6, 10), rng.uniform(4, 5.5), rng.uniform(2.5, 4)
        ang = np.arctan2(y - cy, x - cx)
        return np.hypot((x - cx) / rx, (y - cy) / ry) < 1 + 0.18 * np.cos(3 * ang + rng.uniform(0, 6))
    f = noise(f"patch/{seed}", size, 1, 7)
    m = f > np.quantile(f, 1 - share)
    around = sum(np.roll(m, s, a).astype(int) for s, a in ((1, 0), (-1, 0), (1, 1), (-1, 1)))
    return (m & (around > 1)) | (around > 2)


# --- ground textures: every function takes (size, seed) after its colours ----------------------------------------------

TUFT = "l.l|.dd"
TUFT_BIG = "..l..|l.d.l|.ddd."
BLADES = "d.|dl"
SPRIG = "l|d"


def grassy(base, patch, dark, light, bloom=None, fleck=None, lush=1.0):
    def paint(size, seed):
        tex = fill(size, base)
        tex[patches(seed, size, 0.3)] = patch
        s = Scatter(seed, size)
        key = {"d": dark, "l": light, "b": bloom, "f": fleck or dark}
        s.stamps(tex, key, (TUFT_BIG, 7 * lush), (TUFT, 11 * lush), (BLADES, 9), (SPRIG, 9), gap=6)
        if bloom:
            s.stamps(tex, key, ("b", 9), ("b.|.b", 5), ("f", 7), gap=4)
        elif fleck:
            s.stamps(tex, key, ("f", 9), ("ff", 7), (".f|f.", 4), gap=4)
        return tex
    return paint


def drifts(base, dark, light, patch, specks):
    """Sand ripples and snow drifts: a light crest with a shaded lee under it."""
    def paint(size, seed):
        tex = fill(size, base)
        tex[patches(seed, size, 0.22)] = patch
        s = Scatter(seed, size)
        key = {"d": dark, "l": light, **{str(i): c for i, c in enumerate(specks)}}
        wide = [("..lllll...|ll.....lll|..ddddd...", 5), (".....lll|..lll..l|ll.ddd..", 5)] if size > N else []
        s.stamps(tex, key, *wide, (".lll.|l...l|.dd..", 9), ("ll|.d", 6), gap=9)
        s.stamps(tex, key, *((str(i), 5) for i in range(len(specks))), gap=5)
        return tex
    return paint


def marsh(m, water, glint, moss):
    def paint(size, seed):
        tex = fill(size, m[3])
        tex[patches(f"{seed}/moss", size, 0.3)] = moss
        pool = patches(f"{seed}/pool", size, 0.2)
        above = np.roll(pool, 1, 0)
        bank = pool & ~above
        tex[pool] = water
        tex[(np.roll(pool, 1, 1) | np.roll(pool, -1, 1) | np.roll(pool, -1, 0) | above) & ~pool] = m[2]
        tex[bank] = m[0]
        tex[pool & np.roll(bank, 1, 0)] = m[1]
        s = Scatter(seed, size)
        key = {"d": m[1], "l": m[4], "g": glint, "m": m[2]}
        s.stamps(tex, key, (TUFT_BIG, 10), (TUFT, 10), (BLADES, 8), ("mmm|.mm", 5), gap=6)
        for x, y in s.spots(26, 3, 1, 4):
            if all(pool[y % size, (x + k) % size] and not bank[y % size, (x + k) % size] for k in range(-1, 4)):
                stamp(tex, "ggg", x, y, key)
        return tex
    return paint


def tundra(t, moss, stone):
    def paint(size, seed):
        tex = fill(size, t[3])
        tex[patches(seed, size, 0.12)] = t[4]
        tex[patches(f"{seed}/moss", size, 0.07)] = moss
        s = Scatter(seed, size)
        key = {"d": t[2], "l": t[5], "s": stone[4], "h": stone[5], "k": stone[2]}
        s.stamps(tex, key, ("hs.|sskk", 3), ("s.|sk", 6), (TUFT, 12), ("dd", 9), (SPRIG, 6), gap=6)
        return tex
    return paint


def savanna(base, patch, dark, deep, light):
    def paint(size, seed):
        tex = fill(size, base)
        tex[patches(seed, size, 0.32)] = patch
        s = Scatter(seed, size)
        key = {"d": dark, "l": light, "k": deep}
        s.stamps(tex, key, ("..l.l|l.d.d|.ddd.", 9), ("l.l.|.dd.|.d..", 9), ("dd..|..dd|...d", 4), ("l|d", 9), ("dd", 8), ("k", 4), gap=6)
        return tex
    return paint


def hills(base, light, bright, dark, deep, tuft):
    """Overlapping rounded hillocks, lit from the north-west with a shaded flank to the south-east."""
    def paint(size, seed):
        tex = fill(size, base)
        s = Scatter(seed, size)
        if size == N:
            mounds = [(7.5 + s.rng.uniform(-1, 1), 8.5 + s.rng.uniform(-1, 1), s.rng.uniform(5, 6), s.rng.uniform(5, 6))]
        else:
            mounds = [(x, y, s.rng.uniform(11, 15), s.rng.uniform(9, 13)) for x, y in s.spots(7, 0, 0, 18)]
            mounds += [(x, y, s.rng.uniform(5, 7), s.rng.uniform(4.5, 6)) for x, y in s.spots(7, 0, 0, 11)]
        for cx, cy, rx, ry in sorted(mounds, key=lambda m: m[1]):
            for y in range(int(cy - ry) - 1, int(cy + ry * 0.5) + 2):
                for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
                    u = (x - cx) / rx
                    v = (y - cy) / (ry if y < cy else ry * 0.45)
                    d2 = u * u + v * v
                    if d2 >= 1:
                        continue
                    lit = -(u * 0.4 + v)
                    c = base
                    if y < cy and d2 > 0.8 and u < 0.55:
                        c = bright
                    elif y < cy and lit > 0.56 and u < 0.6:
                        c = light
                    elif lit < -0.55 and d2 > 0.7:
                        c = deep
                    elif lit < -0.25:
                        c = dark
                    tex[y % size, x % size] = c
        key = {"d": deep, "l": bright, "t": tuft, "k": dark}
        s.taken.clear()
        s.stamps(tex, key, ("l.l|.d", 10), ("tt|.d", 5), ("k.|kl", 7), gap=7)
        return tex
    return paint


def peak(img, cx, foot, h, half, seed, snow=0.4, wrap=False):
    """One rocky summit in an RGBA array: lit western facets, shaded eastern ones and a snowcap."""
    rng = random.Random(seed)
    s, w = P.STONE, P.SNOW
    lit, dark = (s[4], s[3], s[4], s[3]), (s[1], s[2], s[1], s[0])
    teeth = [rng.choice((0, 1, 2, 4)) for _ in range(8)]
    ribs = [rng.uniform(0.15, 0.32), rng.uniform(0.6, 0.85), rng.uniform(0.3, 0.5), rng.uniform(0.7, 0.9)]
    ridge, lean, wob_l, wob_r = float(cx), 0.0, 0.0, 0.0
    for r in range(h):
        t = (r + 1) / h
        if r % 3 == 0:
            lean = rng.choice((-0.9, -0.2, 0.5, 0.9))
            wob_l, wob_r = rng.uniform(-1.3, 1), rng.uniform(-1, 1.3)
        width = half * t ** 0.9
        left, right = min(cx - width + wob_l * t, cx - 0.5), max(cx + width + wob_r * t, cx + 0.5)
        ridge = min(max(ridge + lean * 0.55, left + 1), right - 1)
        ribs = [min(max(q + rng.uniform(-0.09, 0.09), 0.15), 0.95) for q in ribs]
        x0, x1, y = round(left), round(right), foot - h + 1 + r
        for x in range(x0, x1 + 1):
            west = x <= ridge
            if h - 1 - r < 0.2 * h * (abs(x - cx) / half) ** 2:
                continue  # the foot curves around the mountain
            q = abs(x - ridge) / max(ridge - left if west else right - ridge, 1)
            a, b = ribs[:2] if west else ribs[2:]
            band = 0 if q < a * (1.7 - t) else 1 if q < b else 2 + (q > 0.93 and t > 0.5)
            below = r - snow * h - teeth[(x - x0 + seed) // 2 % 8] + abs(x - cx) * 0.3
            if snow and below < 0:
                c = (w[4] if q > 0.7 else w[5]) if west else (w[2] if q < 0.5 else w[1])
            else:
                c = lit[band] if west else dark[band]
                if below < 1 and west:
                    c = s[2]
            if r and x == x1:
                c = s[0]
            elif r and x == x0:
                c = w[2] if snow and below < 0 else s[2]
            at = (y % img.shape[0], x % img.shape[1]) if wrap else (y, x)
            if 0 <= at[0] < img.shape[0] and 0 <= at[1] < img.shape[1]:
                img[at] = c


def mountain(size, seed):
    s = P.STONE
    tex = fill(size, s[2])
    sc = Scatter(seed, size)
    rng = sc.rng
    key = {"d": s[1], "l": s[3], "b": s[4], "k": s[0]}
    sc.stamps(tex, key, ("lb.|ddl", 10), (".bl|kdd", 10), ("dd", 8), gap=6)
    sc.taken.clear()
    if size == N:
        h = rng.randint(9, 12)
        peaks = [(rng.randint(6, 9), rng.randint(h + 1, 14), h, h * 0.45, 0.35)]
    else:
        peaks = [(x, y, h, h * rng.uniform(0.44, 0.52), 0.38) for x, y in sc.spots(7, 0, 0, 19) for h in [rng.choice((24, 28, 32, 38))]]
        peaks += [(x, y, h, h * rng.uniform(0.5, 0.62), 0) for x, y in sc.spots(7, 0, 0, 12) for h in [rng.randint(11, 16)]]
        peaks += [(x, y, h, h * 0.62, 0) for x, y in sc.spots(5, 0, 0, 9) for h in [rng.randint(5, 7)]]
    for x, y, h, half, snow in sorted(peaks, key=lambda p: p[1]):
        peak(tex, x, y, h, half, rng.randrange(999), snow, wrap=True)
    return tex


# --- cells ------------------------------------------------------------------------------------------------------------

def corners(mask):
    """Smooth 0..1 field that is 1 at the corners in `mask`; constant beyond the cell."""
    def ease(v):
        t = np.clip((v + 0.5) / N, 0, 1)
        return t * t * (3 - 2 * t)
    x, y = ease(XX), ease(YY)
    nw, ne, sw, se = (mask >> i & 1 for i in range(4))
    return (nw * (1 - x) + ne * x) * (1 - y) + (sw * (1 - x) + se * x) * y


def shift(a, dx, dy):
    """Move a boolean grid by (dx, dy), repeating the border."""
    ys = np.clip(np.arange(FULL) - dy, 0, FULL - 1)
    xs = np.clip(np.arange(FULL) - dx, 0, FULL - 1)
    return a[np.ix_(ys, xs)]


def grow_down(a, n):
    out = a.copy()
    for i in range(1, n + 1):
        out |= shift(a, 0, i)
    return out


def coverage(mask, bump, amp, reach=0.46):
    """Which padded pixels the terrain covers. `reach` below 0.5 makes neighbours overlap instead of leaving gaps."""
    if mask in (0, 15):
        return np.full((FULL, FULL), mask == 15)
    a = corners(mask) + bump * amp > reach
    around = sum(shift(a, dx, dy).astype(int) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
    return (a & (around > 1)) | (around > 2)  # drop single-pixel spurs and holes


def blank():
    return np.zeros((FULL, FULL, 4), np.uint8)


LAND_AMP = 0.3
BLADE_PATTERN = "..#...#.#....#...#..#....#.#...#....#..#.#....#...#..#....#.#..."


def lip(mask, ground, bump, at, dark, light, under=None, blades=False, shadow=True):
    """A soft carpet edge: lit along the north-west, darker along the south-east, optional blades hanging over."""
    cov = coverage(mask, bump, LAND_AMP)
    out = blank()
    out[cov] = ground[cov]
    if mask == 15:
        return out
    if shadow:
        out[(shift(cov, 0, 1) | shift(cov, 1, 0) | shift(cov, 1, 1)) & ~cov] = SHADOW
    inside = shift(cov, 0, -1) & shift(cov, -1, 0)
    rim = cov & ~inside
    out[cov & ~(shift(cov, 0, 1) & shift(cov, 1, 0))] = light
    if under:
        out[cov & inside & ~(shift(inside, 0, -1) & shift(inside, -1, 0))] = under
    out[rim] = dark
    if blades:
        columns = np.array([c == "#" for c in BLADE_PATTERN])[(XX + at[0] * N) % len(BLADE_PATTERN)]
        foot = shift(cov, 0, 1) & ~cov & columns
        out[foot] = dark
        out[shift(foot, 0, -1) & cov] = light
    return out


def columns(seed, low, high):
    """64 px of vertical rock or earth columns as shade numbers, 1-3 px wide."""
    rng = random.Random(seed)
    out = []
    while len(out) < WIDE:
        shade = rng.choice([v for v in range(low, high + 1) if not out or v != out[-1]])
        out += [shade] * rng.choice((1, 2, 2, 3))
    return out[:WIDE]


def scarp(mask, bump, amp, height, sink, paint_top, face):
    """Raised ground. The footprint is pushed `sink` px south and its lowest `height` px become a face."""
    cov = coverage(mask, bump, amp)
    if mask not in (0, 15):
        cov = grow_down(cov, sink)
    out = blank()
    out[(shift(cov, 2, 1) | shift(cov, 1, 2) | shift(cov, 0, 2)) & ~cov] = SHADOW
    top = cov.copy()
    for i in range(1, height + 1):
        top &= shift(cov, 0, -i)
    paint_top(out, cov, top)
    depth, rise = np.zeros((2, FULL, FULL), int)  # px below the crest, px above the foot
    for i in range(1, height + 1):
        depth[(depth == 0) & cov & ~top & shift(top, 0, i)] = i
        rise[(rise == 0) & cov & ~shift(cov, 0, -i)] = i
    for y, x in zip(*np.nonzero(cov & ~top)):
        out[y, x] = face(x - PAD, depth[y, x] or height, rise[y, x])
    return out


def rims(cov):
    """Outermost pixels facing west, east and north."""
    return cov & ~shift(cov, 1, 0), cov & ~shift(cov, -1, 0), cov & ~shift(cov, 0, 1)


HILL_COLUMNS = columns("earth", 1, 4)
CLIFF_COLUMNS = columns("cliff", 1, 4)


def hill_cell(mask, ground, bump, at, look):
    _, light, bright, dark, deep, _ = look
    earth = P.EARTH

    def top_paint(out, cov, top):
        out[top] = ground[top]
        west, east, north = rims(cov)
        out[top & (shift(east, -1, 0) | shift(east, -2, 0))] = dark
        out[top & shift(north | west, 0, 1)] = light
        out[top & (north | west)] = bright
        out[top & east] = deep
        crest = top & ~shift(top, 0, -1)
        out[crest] = light

    def face(x, depth, rise):
        c = HILL_COLUMNS[(x + at[0] * N) % WIDE]
        if depth == 1 or depth == 2 and c <= 2:
            return deep
        if rise == 1:
            return earth[0] if c < 3 else earth[1]
        return earth[c if depth < 5 else c - 1]

    return scarp(mask, bump, 0.28, 6, 3, top_paint, face)


def cliff_cell(mask, ground, bump, at):
    s, e = P.STONE, P.EARTH

    def top_paint(out, cov, top):
        out[top] = ground[top]
        west, east, north = rims(cov)
        out[top & (shift(east, -1, 0) | shift(east, -2, 0))] = s[1]
        out[top & shift(west, 1, 0)] = s[4]
        out[top & shift(north, 0, 1)] = s[3]
        out[top & west] = s[3]
        out[top & north] = s[4]
        out[top & east] = s[0]
        crest = top & ~shift(top, 0, -1)
        out[shift(crest, 0, -1) & top] = s[3]
        out[crest] = s[5]

    def face(x, depth, rise):
        c = CLIFF_COLUMNS[(x + at[0] * N) % WIDE]
        if rise == 1:
            return s[0]
        if rise == 2 and c >= 3:
            return e[2]
        if depth == 1:
            return s[2] if c < 4 else s[4]
        if depth > 5:
            return s[max(c - 1, 0)]
        return s[c]

    return scarp(mask, bump, 0.24, 10, 5, top_paint, face)


# --- water ------------------------------------------------------------------------------------------------------------

def ripples(base, low, soft, bright):
    """Open water, as a list of frames: slow dark swells and glints that grow, split and fade."""
    def paint(size, seed):
        s = Scatter(seed, size)
        glints = [(x, y, s.rng.randrange(FRAMES), s.rng.randint(4, 6)) for x, y in s.spots(17, 6, 2, 8)]
        calm = fill(size, base)
        calm[patches(seed, size, 0.2)] = low
        frames = []
        for f in range(FRAMES):
            tex = calm.copy()
            for x, y, phase, w in glints:
                step = (f + phase) % FRAMES
                art = (f".{'s' * (w - 2)}.", f"s{'b' * (w - 2)}s", f"{'.' * w}|ss{'.' * (w - 4)}ss", None)[step]
                if art:
                    stamp(tex, art, x, y, {"b": bright, "s": soft})
            frames.append(tex)
        return frames
    return paint


def deep_cell(mask, ground, bump, at, frame):
    return ground if mask else blank()


def shallow_cell(mask, ground, bump, at, frame):
    """Shallows sink into the deep through two darker bands."""
    out = blank()
    if mask == 15:
        return ground
    if mask:
        f = corners(mask) + bump * 0.3 + 0.02 * np.sin(np.pi * (XX + YY) / 8 + frame * np.pi / 2)
        out[f > 0.28] = P.DEEP[3]
        out[f > 0.42] = P.WATER[2]
        inner = f > 0.58
        out[inner] = ground[inner]
    return out


def shore_cell(mask, bump, at, frame):
    """Wet sand and breaking foam around land. Drawn over water, under every land terrain."""
    out = blank()
    if mask == 15:
        out[:] = P.SAND[4]
    if mask in (0, 15):
        return out
    field = corners(mask)
    reach = (0.46 - field - bump * LAND_AMP * np.clip(field * 5, 0, 1)) / PX  # px outside the land edge
    x, y = XX + at[0] * N, YY + at[1] * N
    turn = frame * np.pi / 2
    wash = 1.9 + 0.55 * (1 + np.sin(turn + np.pi * (x + y) / 32)) + 0.25 * np.sin(np.pi * (x - y) / 8)
    out[reach < 4.3] = P.WATER[4]
    out[reach < wash] = P.WATER[5]
    foam = np.abs(reach - wash - 0.3) < 0.55
    out[foam & (np.sin(np.pi * (2 * x - 3 * y) / 16 + turn) < 0.8)] = P.SNOW[5]
    out[reach < 1.5] = P.SAND[2]
    out[reach < 0.4] = P.SAND[3]
    return out


# --- roads, bridges, borders ------------------------------------------------------------------------------------------

def links(mask):
    return [bool(mask >> i & 1) for i in range(4)]


def path_shape(mask, half, wobble):
    """Tile mask of a path with arms to the linked sides and rounded inner corners."""
    y, x = np.mgrid[0:N, 0:N] + 0.5
    n, e, s, w = links(mask)
    dist = np.hypot(x - 8, y - 8) - 0.6
    if n:
        dist = np.minimum(dist, np.where(y < 8, np.abs(x - 8), 99))
    if s:
        dist = np.minimum(dist, np.where(y >= 8, np.abs(x - 8), 99))
    if w:
        dist = np.minimum(dist, np.where(x < 8, np.abs(y - 8), 99))
    if e:
        dist = np.minimum(dist, np.where(x >= 8, np.abs(y - 8), 99))
    out = dist + wobble < half
    # fillet the inside of corners
    for a, b, cx, cy in ((n, w, 0, 0), (n, e, 16, 0), (s, w, 0, 16), (s, e, 16, 16)):
        if a and b:
            dx, dy = np.abs(x - cx), np.abs(y - cy)
            out |= (np.hypot(dx, dy) > 16 - half - 5.2) & (np.maximum(dx, dy) < 8.5)
    return out


COBBLES = [
    "aab.ccbb.aac.bbb",
    "abb.cbb.aabb.bba",
    "...bb...bbb.....",
    "bb.bba.c....aab.",
    "ab....cca.bbbb.a",
    "...cc.cb..abb...",
    "bb.ccb....bb..bb",
    "bba.bb.aab...cbb",
    "....b..abb.a.ccb",
    "aab...b....bb...",
    "abb.aabb.cc.b.aa",
    "....abb..ccb..ab",
    "bbc......bb.....",
    "bcc.bba.a...bbc.",
    "....baa.bba.bcc.",
    "cc......abb.....",
]


def road(mask):
    e, sand = P.EARTH, P.SAND
    tone = {".": e[2], "a": e[4], "b": sand[2], "c": e[3]}
    bump = noise("road", N, 1, 2) * 0.7
    shape = path_shape(mask, 5.4, bump)
    out = np.zeros((N, N, 4), np.uint8)
    pad = np.pad(shape, 1, mode="edge")
    inner = shape & pad[:-2, 1:-1] & pad[2:, 1:-1] & pad[1:-1, :-2] & pad[1:-1, 2:]
    for y, x in zip(*np.nonzero(shape)):
        c = tone[COBBLES[y][x]]
        if not inner[y, x]:
            c = e[2] if COBBLES[y][x] == "." else e[3]
        elif COBBLES[y][x] != "." and COBBLES[y - 1][x] == "." and COBBLES[y][x - 1] == ".":
            c = e[5]
        out[y, x] = c
    return Image.fromarray(out)


def bridge(mask):
    w = P.WOOD
    n, e, s, west = links(mask)
    if not mask:
        e = west = True
    across = (e or west) and not (n or s)
    out = np.zeros((N, N, 4), np.uint8)
    x0, x1 = (0 if west else 2), (15 if e else 13)
    y0, y1 = (0 if n else 2), (15 if s else 11)
    if (n or s) and not (e or west):
        x0, x1 = 2, 13
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            run = x if across else y
            c = w[4] if (run // 3) % 2 else w[3]
            if run % 3 == 2:
                c = w[2]
            elif run % 3 == 0 and (x * 5 + y * 3) % 11 == 0:
                c = w[5]
            out[y, x] = c
    for linked, ys, xs in ((n and west, slice(0, 2), slice(0, 2)), (n and e, slice(0, 2), slice(14, 16)),
                           (s and west, slice(12, 16), slice(0, 2)), (s and e, slice(12, 16), slice(14, 16))):
        if linked:
            out[ys, xs] = P.CLEAR
    rail, cap = w[1], w[5]
    if not n:
        out[y0, x0:x1 + 1] = cap
        out[y0 + 1, x0:x1 + 1] = rail
    if not s:
        out[y1 - 1, x0:x1 + 1] = cap
        out[y1, x0:x1 + 1] = w[2]
        out[y1 + 1, x0:x1 + 1] = w[0]
        out[y1 + 2:y1 + 4, x0:x1 + 1] = SHADOW
        for x in (3, 12):
            out[y1 + 1:y1 + 4, x:x + 2] = (w[2], w[0])
    if not west:
        out[y0:y1 + 1, x0] = cap
        out[y0 + 1:y1 + 1, x0 + 1] = rail
    if not e:
        out[y0:y1 + 1, x1] = w[1]
        out[y0:y1 + 1, x1 - 1] = cap
    for x, y, on in ((x0, y0, not (n and west)), (x1 - 1, y0, not (n and e)), (x0, y1 - 2, not (s and west)), (x1 - 1, y1 - 2, not (s and e))):
        if on:  # posts
            out[y:y + 2, x:x + 2] = w[5]
            out[y + 2, x:x + 2] = w[1]
            out[y + 1, x + 1] = w[3]
    return Image.fromarray(out)


def border(mask):
    """Dashes just inside the owned sides, with a closed corner where two sides meet."""
    t = P.TEAM
    out = np.zeros((N, N, 4), np.uint8)
    n, e, s, w = links(mask)
    dashes = [i for i in range(N) if i % 8 in (2, 3, 4, 5)]

    def line(put):
        for i in dashes:
            put(i, 0, t[3] if i % 8 == 2 else t[2])
            put(i, 1, t[1])

    def h(y, step):
        return lambda i, d, c: out.__setitem__((y + d * step, i), c)

    def v(x, step):
        return lambda i, d, c: out.__setitem__((i, x + d * step), c)

    for on, put in ((n, h(1, 1)), (s, h(13, 1)), (w, v(1, 1)), (e, v(13, 1))):
        if on:
            line(put)
    for a, b, x, y in ((n, w, 1, 1), (n, e, 12, 1), (s, w, 1, 12), (s, e, 12, 12)):
        if a and b:
            out[y:y + 3, x:x + 3] = t[1]
            out[y:y + 2, x:x + 2] = t[2]
            out[y, x] = t[3]
    return Image.fromarray(out)


# --- assembly ---------------------------------------------------------------------------------------------------------

def crop(a):
    return Image.fromarray(a[CORE, CORE])


def sheet(cell):
    """The sixteen cells of `cell(mask)` as a 4x4 sheet."""
    out = Image.new("RGBA", (4 * N, 4 * N), P.CLEAR)
    for mask in range(16):
        out.paste(crop(cell(mask)), (mask % 4 * N, mask // 4 * N))
    return out


def wide_sheet(cell):
    """Sheets of `cell(mask, i, j)` for the sixteen positions in the 64 px pattern."""
    out = Image.new("RGBA", (16 * N, 16 * N), P.CLEAR)
    for j in range(4):
        for i in range(4):
            out.paste(sheet(lambda m: cell(m, i, j)), (i * 4 * N, j * 4 * N))
    return out


def add_ground(atlas, name, texture, cell, edge, sharp=False):
    full = [texture(N, v) for v in range(4)]
    bump = view(edge_noise(edge, N, sharp), 0, 0)
    atlas.add(name, sheet(lambda m: cell(m, view(full[0], 0, 0), bump, (0, 0))))
    for v, tex in enumerate(full):
        atlas.add(f"{name}/v{v}", Image.fromarray(tex))
    tex, bumps = texture(WIDE, name), edge_noise(edge, WIDE, sharp)
    atlas.add(f"{name}/wide", wide_sheet(lambda m, i, j: cell(m, view(tex, i, j), view(bumps, i, j), (i, j))))


def add_water(atlas, name, texture, cell):
    small, large = edge_noise("water", N), edge_noise("water", WIDE)
    full = [texture(N, v) for v in range(4)]
    atlas.add(name, [sheet(lambda m: cell(m, view(full[0][f], 0, 0), view(small, 0, 0), (0, 0), f)) for f in range(FRAMES)], fps=3)
    for v, frames in enumerate(full):
        atlas.add(f"{name}/v{v}", [Image.fromarray(t) for t in frames], fps=3)
    tex = texture(WIDE, name)
    atlas.add(f"{name}/wide", [
        wide_sheet(lambda m, i, j: cell(m, view(tex[f], i, j), view(large, i, j), (i, j), f)) for f in range(FRAMES)
    ], fps=3)


def add_shore(atlas):
    small, large = edge_noise("land", N), edge_noise("land", WIDE)
    atlas.add("t/shore", [sheet(lambda m: shore_cell(m, view(small, 0, 0), (0, 0), f)) for f in range(FRAMES)], fps=3)
    atlas.add("t/shore/wide", [
        wide_sheet(lambda m, i, j: shore_cell(m, view(large, i, j), (i, j), f)) for f in range(FRAMES)
    ], fps=3)


def grounds():
    """Every carpet-like terrain: id -> (texture, lip options). Seasonal looks are `<id>/<season>`."""
    g, m, sv, ms = P.GRASS, P.MEADOW, P.SAVANNA, P.MARSH
    t, sn, sd, au, th = P.TUNDRA, P.SNOW, P.SAND, P.AUTUMN, P.ROOF_THATCH
    frost = dict(dark=sn[1], under=sn[2], light=sn[5])
    return {
        "sand": (drifts(sd[4], sd[3], sd[5], P.PLASTER[4], (sd[2], sd[3])), dict(dark=sd[3], light=sd[5], shadow=False)),
        "marsh": (marsh(ms, P.DEEP[4], P.WATER[4], P.GRASS[2]), dict(dark=ms[1], light=ms[4], blades=True)),
        "marsh/winter": (marsh([ms[0], t[1], t[2], t[3], t[5], t[5]], sn[2], sn[4], sn[3]), dict(dark=t[1], light=t[5], blades=True)),
        "savanna": (savanna(sv[3], th[3], sv[2], sv[1], sv[4]), dict(dark=sv[2], light=sv[4], blades=True)),
        "grass": (grassy(g[3], m[3], g[2], g[4]), dict(dark=g[1], light=g[4], blades=True)),
        "grass/autumn": (grassy(ms[4], ms[5], ms[3], ms[5], fleck=au[3]), dict(dark=ms[2], light=ms[5], blades=True)),
        "grass/winter": (grassy(sn[3], sn[4], t[3], sn[5], fleck=sn[2], lush=0.7), frost),
        "meadow": (grassy(m[3], m[4], m[2], m[5], P.BLOSSOM[5], P.GOLD[4]), dict(dark=m[1], light=m[4], blades=True)),
        "meadow/autumn": (grassy(ms[5], sv[4], ms[4], t[5], au[3], au[2]), dict(dark=ms[3], light=t[5], blades=True)),
        "meadow/winter": (grassy(sn[4], sn[5], t[4], sn[5], fleck=sn[3], lush=0.7), frost),
        "tundra": (tundra(t, ms[4], P.STONE), dict(dark=t[1], light=t[4], blades=True)),
        "tundra/winter": (tundra([t[0], t[1], t[2], sn[3], sn[4], sn[5]], sn[2], P.STONE), frost),
        "snow": (drifts(sn[4], sn[3], sn[5], sn[5], (sn[3], sn[2])), frost),
    }


def hill_looks():
    """(base, light, bright, dark, deep, tuft) for each season of the hills."""
    m, g, sv, sn = P.MARSH, P.GRASS, P.SAVANNA, P.SNOW
    return {
        "hills": (m[4], g[4], m[5], m[3], m[2], P.STONE[4]),
        "hills/autumn": (sv[3], sv[4], sv[5], sv[2], sv[1], P.AUTUMN[2]),
        "hills/winter": (sn[3], sn[4], sn[5], sn[2], sn[1], P.TUNDRA[2]),
    }


def build():
    w, d = P.WATER, P.DEEP
    atlas = Atlas("terrain", 2048)
    add_water(atlas, "t/deep_water", ripples(d[2], w[1], d[3], d[4]), deep_cell)
    add_water(atlas, "t/water", ripples(w[3], d[4], w[4], w[5]), shallow_cell)
    add_shore(atlas)
    for name, (texture, edge) in grounds().items():
        add_ground(atlas, f"t/{name}", texture, lambda *a: lip(*a, **edge), "land")
    for name, look in hill_looks().items():
        add_ground(atlas, f"t/{name}", hills(*look), lambda *a: hill_cell(*a, look), "hills")
    add_ground(atlas, "t/mountain", mountain, cliff_cell, "mountain", sharp=True)
    for m in range(16):
        atlas.add(f"road/{m}", road(m))
        atlas.add(f"bridge/{m}", bridge(m))
        atlas.add(f"border/{m}", border(m))
    atlas.save()
