"""Nature and places: trees and plants in four seasons, deposits, fish, ground decorations and points of interest."""

import math
import random

import features_places
import palette as P
from features_kit import Brush, art, outline, shade_blob
from lib import Atlas

SEASONS = ("spring", "summer", "autumn", "winter")
TILE = 16


# --- broadleaf --------------------------------------------------------------------------------------------------------

TREE_W, TREE_H = 28, 34
FOOT = (14, 31)  # where the trunk meets the ground, in the frame

# Leaf clumps as (dx, dy above the foot, radius), back to front.
CROWNS = [
    [(0, 21, 5.5), (-5, 18, 5), (5, 18, 5), (0, 16, 6), (-5, 13, 4.6), (5, 13, 4.6), (0, 11, 5)],
    [(1, 22, 4.6), (-3, 19, 5), (4, 18, 4.8), (-5, 14, 4.6), (1, 15, 5.6), (6, 13, 4), (-1, 11, 4.6)],
    [(-1, 19, 5.2), (4, 18, 4.6), (-6, 15, 4.4), (7, 14, 4.2), (1, 14, 6), (-4, 11, 4.4), (4, 10, 4.2)],
    [(0, 23, 4), (-3, 20, 4.4), (3, 19, 4.6), (-4, 15, 4.8), (4, 14, 4.8), (0, 12, 5.2)],
]


def leaf_ramp(season, v):
    f, a, m = P.FOLIAGE, P.AUTUMN, P.MEADOW
    if season == "spring":
        return [f[0], f[2], f[3], f[4], f[5]]
    if season == "autumn":
        return [
            [a[0], a[1], a[2], a[3], a[4]],
            [a[0], a[2], a[3], a[4], a[5]],
            [a[0], a[1], a[2], a[2], a[3]],
            [a[0], P.SAVANNA[1], P.SAVANNA[2], P.SAVANNA[3], P.SAVANNA[4]],
        ][v]
    return [f[0], f[1], m[1], m[2], m[3]] if v % 2 else f[:5]


def trunk(b, x, y, h, w=3):
    wood = P.WOOD
    for r in range(h):
        for i in range(w):
            b.dot(x - w // 2 + i, y - r, (wood[3], wood[2], wood[1])[min(i * 3 // w, 2)])
    b.dot(x - w // 2 - 1, y, wood[2])
    b.dot(x - w // 2 + w, y, wood[1])


def broadleaf(season, v):
    if season == "winter":
        return bare_tree(v)
    b = Brush(TREE_W, TREE_H)
    fx, fy = FOOT
    trunk(b, fx, fy - 1, 9)
    shade_blob(b, [(fx + dx, fy - dy, r) for dx, dy, r in CROWNS[v]], leaf_ramp(season, v), seed=v)
    outline(b, P.FOLIAGE[0] if season != "autumn" else P.AUTUMN[0])
    rng = random.Random(f"tree{season}{v}")
    crown = [p for p, c in b.pixels() if c not in P.WOOD and c not in (P.FOLIAGE[0], P.AUTUMN[0])]
    if season == "spring":
        for x, y in rng.sample(crown, (10, 26, 6, 16)[v]):
            b.dot(x, y, P.BLOSSOM[4])
            if (x + 1, y) in crown and v % 2:
                b.dot(x + 1, y, P.BLOSSOM[3])
    b.ground_shadow(fx + 2, fy, 8, 2.6)
    if season == "autumn":
        for _ in range(5):
            b.dot(fx + rng.randint(-7, 8), fy + rng.randint(-1, 2), rng.choice(P.AUTUMN[2:5]))
    return b.image()


def bare_tree(v):
    """Naked winter branches carrying snow."""
    rng = random.Random(f"bare{v}")
    b = Brush(TREE_W, TREE_H)
    fx, fy = FOOT
    wood = P.WOOD

    def branch(x, y, angle, length, width):
        for i in range(int(length)):
            for k in range(width):
                b.dot(round(x) + k, round(y), wood[2] if k == 0 and width > 1 else wood[1])
            x += math.cos(angle)
            y -= math.sin(angle)
            angle += rng.uniform(-0.12, 0.12)
        if length > 4:
            spread = rng.uniform(0.45, 0.65)
            branch(x, y, angle + spread * 0.8, length * 0.7, 1)
            branch(x, y, angle - spread * 1.1, length * 0.62, 1)
            if length > 6:
                branch(x, y, angle + rng.uniform(-0.1, 0.1), length * 0.6, 1)

    trunk(b, fx, fy - 1, 8)
    branch(fx - 1, fy - 8, 1.57 + (0.15, -0.2, 0.25, -0.05)[v], (6, 7, 5, 8)[v], 2)
    branch(fx - 1, fy - (7, 9, 8, 10)[v], (2.35, 2.2, 2.5, 2.1)[v], (6, 6.6, 7, 6)[v], 1)
    branch(fx + 1, fy - (9, 7, 9, 8)[v], (0.95, 0.75, 1.0, 1.1)[v], (6.6, 6, 6, 5.5)[v], 1)
    for (x, y), _ in list(b.pixels()):
        if not b.at(x, y - 1) and (x * 3 + y + v) % 4:
            b.dot(x, y - 1, P.SNOW[5] if x <= fx else P.SNOW[3])
    b.ground_shadow(fx + 2, fy, 7, 2.2)
    for x in range(-4, 5):
        if abs(x) != 4 or v % 2:
            b.dot(fx + x, fy, P.SNOW[4 if x < 2 else 3])
    for x in range(-2, 3):
        b.dot(fx + x, fy - 1, P.SNOW[5])
    return b.image()


# --- pine -------------------------------------------------------------------------------------------------------------

def pine(season, v):
    b = Brush(TREE_W, TREE_H)
    fx, fy = FOOT
    p = P.PINE
    rng = random.Random(f"pine{v}")
    height, half = ((26, 9), (23, 8.5), (28, 9), (20, 8))[v]
    trunk(b, fx, fy - 1, 5, 2)
    tiers = 5 if height > 25 else 4
    top = fy - height
    span = (height - 4) / (tiers + 0.6)
    for t in reversed(range(tiers)):  # bottom tier first, upper ones hang over it
        y0 = top + t * span
        rows = int(span * 1.75) + 1
        reach = half * (t + 1.6) / (tiers + 0.6)
        lean = rng.choice((-0.4, 0, 0.4))
        for r in range(rows):
            w = reach * (r + 0.8) / rows
            for x in range(math.ceil(fx - w + lean), math.floor(fx + w + lean) + 1):
                u = (x - fx - lean) / max(w, 1)
                y = int(y0) + r
                if r == rows - 1 and (x + t) % 3 == 0:
                    continue  # ragged needles
                tone = 3 if u < -0.05 else 2 if u < 0.5 else 1
                if r >= rows - 2 and u > -0.5:
                    tone -= 1
                if r <= 1 and t:
                    tone = min(tone, 1)
                if u < 0.1 and (x * 2 + y + t) % 4 == 0 and r > rows // 2:
                    tone += 1
                c = p[max(tone, 0) + (season == "spring" and tone == 4)]
                if season == "winter" and u < 0.55 and r > 0:
                    drift = rows - 2 - (x + t * 2) % 3
                    if r < drift and (r > 1 or t == 0):
                        c = P.SNOW[5] if u < -0.2 else P.SNOW[4] if u < 0.15 else P.SNOW[2]
                b.dot(x, y, c)
    outline(b, p[0])
    b.ground_shadow(fx + 2, fy, 7, 2.4)
    if season == "winter":
        for x in range(-4, 5):
            b.dot(fx + x, fy, P.SNOW[4 if x < 2 else 3])
    return b.image()


# --- palm -------------------------------------------------------------------------------------------------------------

def palm(season, v):
    b = Brush(TREE_W + 4, TREE_H)
    fx, fy = FOOT[0] + 2, FOOT[1]
    lean, height = ((3, 18), (-3, 16), (2, 21), (-4, 19))[v]
    wood, f = P.WOOD, P.FOLIAGE
    ramp = {"autumn": [f[0], f[2], P.MARSH[4], P.SAVANNA[4]], "winter": [f[0], f[1], f[2], P.MARSH[4]]}.get(season, [f[0], f[2], f[3], f[5]])
    for r in range(height):
        x = fx + round(lean * (r / height) ** 1.7)
        light, dark = (wood[4], wood[2]) if r % 3 else (wood[2], wood[1])
        b.dot(x, fy - 1 - r, light)
        b.dot(x + 1, fy - 1 - r, dark)
        if r < 2:
            b.dot(x - 1, fy - 1 - r, wood[3])
            b.dot(x + 2, fy - 1 - r, wood[1])
    hx, hy = fx + lean, fy - height - 1
    # (direction, length, how far the tip droops)
    fronds = [(-1, 6, 5, -4), (1, 6, 5, -4), (-1, 11, 3, -3), (1, 11, 3, -3), (-1, 10, 9, -2), (1, 10, 9, -2), (-1, 5, 10, 0), (1, 5, 10, 0)]
    for n, (d, reach, drop, rise) in enumerate(fronds):
        for i in range(reach * 2):
            t = i / (reach * 2 - 1)
            x = hx + 0.5 + d * reach * t
            y = hy + rise * math.sin(t * 2.2) + drop * t * t
            lit = ramp[3] if d < 0 else ramp[2]
            b.dot(round(x), round(y), lit)
            if 0.1 < t < 0.95:
                b.dot(round(x), round(y) + 1, ramp[2] if d < 0 else ramp[1])
            if 0.25 < t < 0.9 and round(x) % 2 == 0:
                b.dot(round(x), round(y) + 2, ramp[1])
    for dx, dy in ((0, 1), (2, 2), (-1, 2)):
        b.dot(hx + dx, hy + dy, wood[2])
        b.dot(hx + dx, hy + dy + 1, wood[1])
    if season == "spring":
        for dx in (-1, 1, 2):
            b.dot(hx + dx, hy + 1, P.GOLD[4])
    outline(b, f[0], only=lambda c: c not in wood)
    b.ground_shadow(fx + 2, fy, 7, 2.2)
    return b.image()


# --- bushes and reeds -------------------------------------------------------------------------------------------------

BUSHES = [
    [(8, 7, 5), (4, 11, 4), (12, 11, 4), (8, 12, 4)],
    [(6, 9, 4.4), (11, 8, 4.4), (8, 12, 4.2)],
    [(5, 7, 3.8), (11, 11, 4.6), (5, 12, 3.4)],
    [(8, 9, 5.4), (3.6, 12, 3), (12.4, 12, 3)],
]


def berries(season, v):
    b = Brush(20, 20)
    clumps = [(x + 2, y + 2, r) for x, y, r in BUSHES[v]]
    ramp = {
        "spring": [P.FOLIAGE[i] for i in (0, 2, 3, 4, 5)],
        "summer": [P.FOLIAGE[i] for i in (0, 1, 2, 3, 4)],
        "autumn": [P.AUTUMN[0], P.AUTUMN[1], P.MARSH[2], P.MARSH[4], P.SAVANNA[4]],
        "winter": [P.TUNDRA[0], P.TUNDRA[1], P.TUNDRA[3], P.SNOW[4], P.SNOW[5]],
    }[season]
    shade_blob(b, clumps, ramp, seed=v + 9)
    outline(b, P.FOLIAGE[0] if season != "winter" else P.TUNDRA[0])
    fruit, glint = {
        "spring": (P.BLOSSOM[5], None), "summer": (P.CLOTH_RED[2], P.CLOTH_RED[4]),
        "autumn": (P.CLOTH_RED[2], P.CLOTH_RED[4]), "winter": (P.CLOTH_RED[2], None),
    }[season]
    for i, (x, y, r) in enumerate(clumps):
        for k in range(3 if season != "winter" else 1):
            a = k * 2.1 + i * 0.9 + v
            px, py = round(x + math.cos(a) * r * 0.55), round(y + math.sin(a) * r * 0.5)
            b.dot(px, py, fruit)
            if glint:
                b.dot(px + 1, py, P.CLOTH_RED[1]), b.dot(px, py + 1, P.CLOTH_RED[1]), b.dot(px + 1, py + 1, P.CLOTH_RED[0])
                b.dot(px, py, glint)
    b.ground_shadow(11, 17, 8, 2.2)
    return b.image()


def reeds(season, v):
    """Wild flax: slender stems with blue flowers, later seed heads."""
    rng = random.Random(f"reeds{v}")
    b = Brush(20, 24)
    stem = {
        "spring": (P.FOLIAGE[2], P.FOLIAGE[4]), "summer": (P.FOLIAGE[1], P.FOLIAGE[3]),
        "autumn": (P.SAVANNA[1], P.SAVANNA[4]), "winter": (P.TUNDRA[1], P.SAVANNA[4]),
    }[season]
    foot = [(x + rng.uniform(-0.6, 0.6), 21 - abs(x - 10) * 0.12 - (i % 3) * 2) for i, x in enumerate(range(3, 18, 1))]
    for i, (x, y) in enumerate(sorted(foot, key=lambda p: p[1])):
        h = rng.randint(8, 14)
        bend = rng.uniform(-2.2, 2.2)
        for r in range(h):
            t = r / h
            b.dot(round(x + bend * t * t), round(y - r), stem[1] if t > 0.35 and i % 3 != 1 else stem[0])
        tx, ty = round(x + bend), round(y - h)
        if i % 2 == 0:
            if season in ("spring", "summer"):
                c = P.ROOF_BLUE[4] if season == "summer" else P.MAGIC[4]
                b.dot(tx, ty, c), b.dot(tx + 1, ty, P.ROOF_BLUE[3]), b.dot(tx, ty - 1, P.ROOF_BLUE[5])
            else:
                b.dot(tx, ty, P.WOOD[3]), b.dot(tx, ty - 1, P.WOOD[4] if season == "autumn" else P.SNOW[5])
    b.ground_shadow(10, 20, 8, 2.4)
    return b.image()


# --- deposits ---------------------------------------------------------------------------------------------------------

ROCKS = [  # (centre x, foot y, width, height), back to front
    [(12, 14, 11, 11), (5, 17, 9, 8), (15, 18, 7, 5)],
    [(8, 15, 13, 12), (16, 17, 7, 7), (5, 19, 6, 4)],
    [(13, 14, 12, 10), (5, 16, 8, 6), (16, 19, 6, 4)],
    [(10, 17, 16, 12), (16, 19, 6, 5)],
]


def boulder(b, cx, foot, w, h, ramp, seed):
    """A faceted rock: bright top plane, mid front, dark east side."""
    rng = random.Random(seed)
    x0 = cx - w / 2
    crown = rng.uniform(0.3, 0.5)
    for x in range(round(x0), round(x0 + w)):
        t = (x + 0.5 - x0) / w
        edge = min(1.5 * t / crown, 1.3 * (1 - t) / (1 - crown), 1)
        top = foot - h * (0.35 + 0.65 * edge ** 0.6) + (x * 7 + seed) % 3 * 0.35
        low = foot - (1.4 if t < 0.12 or t > 0.88 else 0)
        for y in range(round(top), round(low) + 1):
            v = (y - top) / max(low - top, 1)
            ledge = 0.36 + 0.16 * math.sin(t * 6 + seed)
            if v < ledge:
                tone = 4 if t < 0.62 else 3
                if v < 0.14 and t < 0.6:
                    tone = 5
            else:
                tone = 3 if t < 0.3 else 2 if t < 0.68 else 1
            if v > 0.86:
                tone = min(tone, 1)
            b.dot(x, y, ramp[tone])
    for _ in range(max(w // 5, 1)):  # cracks
        x, y = cx + rng.randint(-w // 4, w // 4), foot - rng.randint(2, max(3, h // 2))
        for _ in range(3):
            if b.at(x, y):
                b.dot(x, y, ramp[1])
            x, y = x + rng.choice((-1, 0, 1)), y + 1


def rocks(v, ramp, ink):
    b = Brush(22, 24)
    for i, (x, foot, w, h) in enumerate(ROCKS[v]):
        one = Brush(22, 24)
        boulder(one, x, foot + 2, w, h, ramp, v * 5 + i)
        outline(one, ink)
        b.over(one)
    return b


def finish_rocks(b):
    b.ground_shadow(13, 20, 10, 2.8)
    return b.image()


def stone_deposit(v):
    b = rocks(v, P.STONE, P.STONE[0])
    for x, y, c in ((3, 21, 3), (4, 21, 2), (18, 22, 3), (12, 22, 4), (13, 22, 2)):
        b.dot(x, y, P.STONE[c])
    for (x, y), c in list(b.pixels()):  # moss creeping over the crowns
        if c == P.STONE[5] and (x + v) % 5 < 2:
            b.dot(x, y, P.MARSH[4])
    return finish_rocks(b)


NUGGETS = [  # (dx, dy, tone)
    [(0, 0, 4), (1, 0, 3), (2, 0, 2), (0, 1, 3), (1, 1, 2), (2, 1, 1), (1, 2, 0), (2, 2, 0)],
    [(0, -1, 4), (1, -1, 3), (0, 0, 3), (1, 0, 2), (0, 1, 1), (1, 1, 0)],
    [(-1, 0, 4), (0, 0, 3), (1, 0, 2), (0, 1, 2), (1, 1, 1), (2, 1, 0), (0, 2, 0)],
]


def veined(v, rock, ore, sparkle, gems):
    """Rock with lumps of ore. A sparkle wanders over the lumps, one frame in three."""
    frames = []
    for f in range(8):
        b = rocks(v, rock, P.STONE[0])
        rng = random.Random(f"ore{v}")
        inner = [p for p, c in b.pixels() if c in rock[1:5]]
        spots = []
        while len(spots) < gems:
            x, y = rng.choice(inner)
            if all(abs(x - a) + abs(y - c) > 4 for a, c in spots) and b.at(x + 1, y + 1) and b.at(x - 1, y):
                spots.append((x, y))
        for i, (x, y) in enumerate(spots):
            for dx, dy, c in NUGGETS[i % 3]:
                if b.at(x + dx, y + dy) in rock:
                    b.dot(x + dx, y + dy, ore[c])
        x, y = spots[f // 3 % len(spots)]
        if f % 3 == 1 and f < 6:
            for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                b.dot(x + dx, y + dy, sparkle)
            for dx, dy in ((2, 0), (-2, 0), (0, 2), (0, -2)):
                b.dot(x + dx, y + dy, P.GOLD[5])
        elif f % 3 != 1 and f < 6:
            b.dot(x, y, sparkle)
        frames.append(finish_rocks(b))
    return frames


CLAY_HEAPS = [  # (centre x, foot y, width, height), back to front
    [(9, 15, 14, 10), (15, 19, 11, 6)],
    [(14, 15, 13, 9), (7, 19, 12, 7)],
    [(11, 16, 18, 10), (5, 20, 8, 4)],
    [(6, 15, 10, 7), (14, 17, 14, 10)],
]


def clay_deposit(v):
    """Slumped banks of banded red clay, dug open on the south side, with a puddle at the foot."""
    b = Brush(22, 24)
    r, w = P.ROOF_RED, P.WOOD
    bands = (w[4], r[3], w[3], r[2], w[3], w[2])
    for n, (cx, foot, width, h) in enumerate(CLAY_HEAPS[v]):
        heap = Brush(22, 24)
        for x in range(cx - width // 2, cx + width // 2 + 1):
            t = (x - cx) / (width / 2 + 0.6)
            top = foot + 2 - h * (1 - abs(t) ** 2.4) ** 0.6 * (0.92 - 0.16 * t) + 0.5 * math.sin(x * 1.3 + v + n)
            for y in range(round(top), foot + 3 - (abs(t) > 0.8)):
                c = bands[int(max(y - foot - 2 + h + math.sin(x * 0.5 + v), 0) / 1.9) % 6]
                if y - top < 2:
                    c = w[5] if t < 0 else w[4] if t < 0.6 else w[3]
                elif t > 0.45:
                    c = r[2] if c in (r[3], w[4]) else w[2] if t < 0.8 else r[1]
                heap.dot(x, y, c)
        outline(heap, r[0])
        b.over(heap)
    b.ground_shadow(12, 20, 10, 2.8)
    px = (4, 17, 16, 5)[v]
    for dx in range(-3, 4):
        b.dot(px + dx, 22, P.SNOW[1] if dx < 1 else P.SNOW[0])
        if abs(dx) < 3:
            b.dot(px + dx, 23, P.SNOW[0])
    return b.image()


FISH_PATHS = [((5, 6), (11, 10)), ((10, 5), (5, 11)), ((7, 9), (12, 6)), ((4, 9), (10, 8))]


def fish(v):
    """Dark backs circling under the surface, a fin now and then, and a widening ring."""
    frames = []
    d, w, s = P.DEEP, P.WATER, P.SNOW
    count = 8
    for f in range(count):
        b = Brush(16, 16)
        turn = 2 * math.pi * f / count
        ring = f % count
        rx, ry = FISH_PATHS[v][1]
        if ring < 5:
            for a in range(28):
                ang = a * 2 * math.pi / 28
                if a % 7 > 1 + ring // 2:
                    b.dot(round(rx + (1.2 + ring * 0.9) * math.cos(ang)), round(ry + (0.6 + ring * 0.55) * math.sin(ang)), w[5] if ring < 3 else w[4])
        for k in range(2):
            a = turn + k * math.pi + v
            swim_x, swim_y = -math.sin(a), math.cos(a)
            x, y = 7.5 + 4.2 * math.cos(a), 7.5 + 3.8 * math.sin(a)
            wag = 0.7 * math.sin(turn * 2 + k)
            for py in range(16):
                for px in range(16):
                    along = (px - x) * swim_x + (py - y) * swim_y
                    side = (py - y) * swim_x - (px - x) * swim_y
                    body = -3 <= along <= 3 and abs(side) <= 1.6 * (1 - (along / 3.6) ** 2)
                    tail = -5 <= along < -2.4 and abs(side - wag) <= (-1.9 - along) * 0.6
                    if body or tail:
                        b.dot(px, py, w[1] if tail or abs(side) > 0.6 else d[1])
            if (f + k * 4) % count < 3:  # a back breaks the surface
                b.dot(round(x), round(y), P.METAL[4]), b.dot(round(x), round(y) - 1, P.METAL[5])
                b.dot(round(x) - 1, round(y), s[5]), b.dot(round(x) + 1, round(y), P.METAL[3])
        frames.append(b.image())
    return frames


# --- assembly ---------------------------------------------------------------------------------------------------------

# Trees stand a little off-centre, each variant its own way, so woods do not line up in rows and columns.
STRAY = [(-3, 1), (2, -3), (3, 2), (-1, -2)]


def add_tile_art(atlas, sprite_id, frames, foot=0, fps=0, stray=(0, 0)):
    """Centre on the tile; `foot` is how far the frame reaches south of it."""
    first = frames[0] if isinstance(frames, list) else frames
    ox, oy = (first.width - TILE) // 2 - stray[0], first.height - TILE - foot - stray[1]
    atlas.add(sprite_id, frames, ox=ox, oy=oy, fps=fps)


def build():
    atlas = Atlas("features")
    for season in SEASONS:
        for v in range(4):
            add_tile_art(atlas, f"f/forest/{season}/v{v}", broadleaf(season, v), foot=1, stray=STRAY[v])
            add_tile_art(atlas, f"f/pine/{season}/v{v}", pine(season, v), foot=1, stray=STRAY[v])
            add_tile_art(atlas, f"f/palm/{season}/v{v}", palm(season, v), foot=1, stray=STRAY[v])
            add_tile_art(atlas, f"f/berries/{season}/v{v}", berries(season, v), foot=2)
            add_tile_art(atlas, f"f/reeds/{season}/v{v}", reeds(season, v), foot=3)
    slate = [P.METAL[0], P.STONE[1], P.STONE[1], P.STONE[2], P.STONE[3], P.STONE[4]]
    warm = [P.EARTH[0], P.EARTH[1], P.STONE[1], P.EARTH[2], P.STONE[3], P.STONE[4]]
    copper = [P.AUTUMN[0], P.AUTUMN[1], P.AUTUMN[2], P.AUTUMN[3], P.AUTUMN[5]]
    for v in range(4):
        add_tile_art(atlas, f"f/stone_deposit/v{v}", stone_deposit(v), foot=3)
        add_tile_art(atlas, f"f/ore_deposit/v{v}", veined(v, slate, copper, P.FIRE[5], 5), foot=3, fps=5)
        add_tile_art(atlas, f"f/gold_deposit/v{v}", veined(v, warm, P.GOLD[:5], P.SNOW[5], 6), foot=3, fps=5)
        add_tile_art(atlas, f"f/clay_deposit/v{v}", clay_deposit(v), foot=2)
        add_tile_art(atlas, f"f/fish/v{v}", fish(v), fps=5)
    for name, (rows, key) in features_places.DECORATIONS.items():
        img = art(rows, key)
        atlas.add(f"d/{name}", img, ox=(img.width - TILE) // 2, oy=(img.height - TILE) // 2)
    for kind, (frames, spent) in features_places.places().items():
        w, h = frames[0].size
        anchor = dict(ox=(w - TILE) // 2, oy=h - TILE - 6)
        smoke = {"smoke": [31, 4]} if kind == "hermit_hut" else {}
        atlas.add(f"poi/{kind}", frames, fps=6 if len(frames) > 1 else 0, **anchor, **smoke)
        atlas.add(f"poi/{kind}/spent", spent, **anchor)
    atlas.save()
