"""Atlas `nature`: wild beasts, woods that come and go, and whatever lies on the ground for a while."""

import math
import random

import lib
import nature_beasts
import nature_sites
import palette as P
from buildings_kit import nz
from features_kit import Brush, art, outline
from units_rig import render

SEASONS = ("spring", "summer", "autumn", "winter")


# --- woods ------------------------------------------------------------------------------------------------------------

def stumps(season, v):
    b = Brush(18, 14)
    rng = random.Random(f"stumps{v}")
    spots = [[(5, 8), (12, 11)], [(11, 7), (4, 11)], [(8, 9)], [(4, 7), (13, 8), (8, 12)]][v]
    w = P.WOOD
    for x, y in spots:
        b.draw([".5555.", "545455", "455554", "344433", "233322", ".2222."], x - 3, y - 4, {str(i): w[i] for i in range(6)})
    outline(b, w[0])
    for x, y in spots:
        for _ in range(5):
            b.dot(x + rng.randint(-5, 5), y + rng.randint(1, 3), rng.choice((w[5], w[4], P.EARTH[4])))
        if season == "winter":
            for i in range(-2, 2):
                b.dot(x + i, y - 4, P.SNOW[5])
                b.dot(x + i, y - 3, P.SNOW[4])
    b.ground_shadow(9, 11, 7, 2.2)
    return b.image()


def saplings(season, v):
    b = Brush(18, 18)
    rng = random.Random(f"sap{v}")
    spots = [[(5, 9), (12, 12), (8, 15)], [(11, 8), (5, 12), (13, 15)], [(4, 11), (9, 8), (12, 14)], [(7, 9), (13, 11), (5, 15)]][v]
    leaf = {"spring": P.MEADOW, "summer": P.FOLIAGE, "autumn": P.AUTUMN, "winter": None}[season]
    for i, (x, y) in enumerate(spots):
        h = 6 + (i + v) % 3
        for k in range(3):
            b.dot(x, y - k, P.WOOD[2])
        if leaf is None:
            for k in range(3, h):
                b.dot(x, y - k, P.WOOD[2])
            for dx, k in ((-1, 4), (1, 5), (-2, 5), (2, 6)):
                b.dot(x + dx, y - k, P.WOOD[1])
                b.dot(x + dx, y - k - 1, P.SNOW[5])
            continue
        for k in range(h):
            half = (0, 1, 1, 2, 2, 1, 1, 0, 0)[k]
            for dx in range(-half, half + 1):
                c = leaf[4] if dx < 0 else leaf[3] if dx == 0 else leaf[2]
                b.dot(x + dx, y - h - 1 + k, leaf[5] if rng.random() < 0.12 else c)
    outline(b, P.FOLIAGE[0] if season != "autumn" else P.AUTUMN[0], only=lambda c: c not in P.WOOD and c not in P.SNOW)
    for x, y in spots:
        # a stake and a tie, so that it is plain that somebody cares
        b.dot(x + 3, y, P.WOOD[4])
        b.dot(x + 3, y - 1, P.WOOD[4])
        b.dot(x + 3, y - 2, P.WOOD[5])
        b.ground_shadow(x, y + 1, 3, 1)
    return b.image()


def charred(season, v):
    """Black poles, some still standing, with fireweed in summer and snow in winter."""
    b = Brush(26, 30)
    rng = random.Random(f"char{v}")
    ink, dark, grey = P.INK, P.STONE[0], P.STONE[1]
    spots = [[(9, 24, 17), (17, 27, 10)], [(14, 26, 20)], [(8, 27, 9), (16, 24, 14)], [(12, 25, 12), (19, 27, 7), (6, 26, 6)]][v]
    for x, y, h in spots:
        lean = rng.choice((-0.12, 0, 0.1))
        for k in range(h):
            xx = x + round(k * lean)
            b.dot(xx, y - k, grey if k < h * 0.8 else dark)
            b.dot(xx + 1, y - k, ink)
            if k > h * 0.45 and k % 4 == v % 4:
                s = rng.choice((-1, 1))
                for j in range(1, rng.randint(2, 4)):
                    b.dot(xx + s * j + (s > 0), y - k - j, dark)
        b.dot(x - 1, y, dark)
        b.dot(x + 2, y, ink)
        if season == "winter":
            b.dot(x + round(h * lean), y - h, P.SNOW[5])
            b.dot(x + round(h * lean) + 1, y - h, P.SNOW[4])
    if season in ("spring", "summer"):
        for _ in range(7):
            x, y = rng.randint(4, 21), rng.randint(20, 28)
            b.dot(x, y, P.MEADOW[3])
            b.dot(x, y - 1, P.BLOSSOM[2] if season == "summer" else P.MEADOW[4])
            if season == "summer":
                b.dot(x, y - 2, P.BLOSSOM[3])
    b.ground_shadow(13, 27, 9, 2.4)
    return b.image()


def beaver_dam(f):
    """Sticks, mud and conviction across a stream, with water making its way over the top."""
    b = Brush(28, 20)
    rng = random.Random("dam")
    for y in range(6, 17):
        for x in range(1, 27):
            top = 7 + abs(x - 13.5) * 0.18 + (nz(x, 3) - 0.5) * 1.5
            if top <= y <= 15 - abs(x - 13.5) * 0.12:
                b.dot(x, y, P.EARTH[2 if nz(x, y, 5) > 0.35 else 1])
    for i in range(34):
        x, y = rng.randint(1, 24), rng.randint(7, 15)
        n, s = rng.randint(3, 6), rng.choice((-0.6, -0.3, 0.3, 0.6))
        c = rng.choice((P.WOOD[2], P.WOOD[3], P.WOOD[4], P.EARTH[3]))
        for k in range(n):
            q = (x + k, round(y + k * s))
            if b.at(*q):
                b.dot(*q, P.WOOD[5] if k == n - 1 and i % 3 == 0 else c)
    for x, y in ((5, 6), (13, 5), (20, 7)):     # a few proud ones
        b.line(x, y + 4, x + 2, y - 1, P.WOOD[3])
        b.dot(x + 2, y - 1, P.WOOD[5])
    outline(b, P.EARTH[0])
    for x in (7, 8, 15, 21):
        for y in range(9, 18):
            if (y + f + x) % 4:
                b.dot(x, y, P.WATER[5] if (y + f) % 3 else P.SNOW[4])
    for i in range(9):
        x = (i * 5 + f * 2) % 27
        b.dot(x, 17 + i % 2, P.WATER[5])
    return b.image()


# --- covers -----------------------------------------------------------------------------------------------------------
# Dual-grid cells: 16 masks of corners (NW=1 NE=2 SW=4 SE=8), drawn half a tile off, as the ground is.

def _field(mask, x, y, wobble=0):
    """How far inside the covered corners a pixel of the cell is, about 0..1."""
    fx, fy = (x + 0.5) / 16, (y + 0.5) / 16
    on = [mask >> i & 1 for i in range(4)]
    v = (on[0] * (1 - fx) + on[1] * fx) * (1 - fy) + (on[2] * (1 - fx) + on[3] * fx) * fy
    # Round off, and never let noise open a seam between two cells.
    edge = min(x, 15 - x, y, 15 - y) / 7
    return v + (nz(x // 2, y // 2, mask, wobble) - 0.5) * 0.14 * edge


def flood(mask, v, f):
    b = Brush(16, 16)
    for y in range(16):
        for x in range(16):
            d = _field(mask, x, y, v)
            if d < 0.42:
                continue
            if d < 0.5 and mask != 15:
                b.dot(x, y, P.WATER[5][:3] + (205,) if (x + y + f) % 5 else P.SNOW[4][:3] + (220,))
                continue
            # Brown at heart, blue where the sky lies on it.
            wave = math.sin((x + v * 5) * 0.39 + y * 0.9 + f * math.pi / 2 + (nz(x // 5, y // 3, v) - 0.5) * 2)
            c, a = (P.WATER[1], 215) if d < 0.6 and mask != 15 else (P.WATER[2], 212)
            if wave > 0.93:
                c, a = P.WATER[5], 225
            elif wave > 0.78:
                c, a = P.WATER[3], 220
            elif nz(x // 3, y // 2, v, 9) > 0.84:
                c, a = P.EARTH[3], 205
            b.dot(x, y, c[:3] + (a,))
    if mask == 15 and v == 1:       # something that used to be in a garden
        b.draw([".45.", "3443"], 5 + f // 2, 7, {"3": P.WOOD[2], "4": P.WOOD[4], "5": P.WOOD[5]})
    return b.image()


def silt(mask, v):
    b = Brush(16, 16)
    for y in range(16):
        for x in range(16):
            d = _field(mask, x, y, v)
            n = nz(x, y, v, 21)
            if d < 0.42 or d < 0.56 and n > 0.55:
                continue
            c = P.EARTH[2] if n > 0.22 else P.EARTH[1]
            if (y + int(2 * math.sin(x * 0.5 + v * 2))) % 6 == 0 and n > 0.3:
                c = P.EARTH[3]
            b.dot(x, y, c[:3] + (150 if d < 0.6 else 195,))
    if mask == 15:
        rng = random.Random(f"silt{v}")
        for _ in range(3):      # already something green
            x, y = rng.randint(2, 13), rng.randint(3, 14)
            b.dot(x, y, P.MEADOW[3])
            b.dot(x, y - 1, P.MEADOW[4])
            b.dot(x + 1, y - 1, P.MEADOW[5])
    return b.image()


def ash(mask, v):
    b = Brush(16, 16)
    for y in range(16):
        for x in range(16):
            d = _field(mask, x, y, v)
            n = nz(x, y, v, 31)
            if d < 0.42 or d < 0.58 and n > 0.5:
                continue
            c = P.STONE[1] if n > 0.8 else P.STONE[0] if n > 0.25 else P.INK
            b.dot(x, y, c[:3] + (140 if d < 0.6 else 190,))
    if mask == 15:
        rng = random.Random(f"ash{v}")
        for _ in range(5):
            b.dot(rng.randint(1, 14), rng.randint(1, 14), rng.choice((P.STONE[3], P.STONE[4], P.STONE[2])))
        if v == 2:
            b.draw(["12", "23"], 6, 8, {"1": P.STONE[2], "2": P.STONE[0], "3": P.INK})
    return b.image()


def cracks(v):
    """Dry ground: a net of cracks over a whole tile, that joins up with its neighbours."""
    b = Brush(16, 16)
    rng = random.Random(f"crack{v}")
    ends = {"w": (0, 5), "e": (15, 5), "n": (9, 0), "s": (9, 15)}
    mid = (rng.randint(5, 10), rng.randint(4, 9))
    dark, lit = P.EARTH[1][:3] + (190,), P.SAND[4][:3] + (110,)
    for y in range(16):
        for x in range(16):
            n = nz(x // 2, y // 2, v, 41)
            if n > 0.62:
                b.dot(x, y, P.SAVANNA[4][:3] + (95,))
            elif n < 0.2:
                b.dot(x, y, P.SAVANNA[2][:3] + (80,))
    for (x0, y0) in ends.values():
        x, y = x0, y0
        while (x, y) != mid:
            b.dot(x, y, dark)
            b.dot(x, y + 1, lit)
            if rng.random() < 0.5 and x != mid[0] or y == mid[1]:
                x += (mid[0] > x) - (mid[0] < x)
            else:
                y += (mid[1] > y) - (mid[1] < y)
    x, y = mid
    for _ in range(5):
        b.dot(x, y, dark)
        x, y = x + rng.choice((0, 1, 1)), y + rng.choice((0, 1))
    return b.image()


def drift(mask, v):
    """Blown snow: soft, bright on the windward side."""
    b = Brush(16, 16)
    for y in range(16):
        for x in range(16):
            d = _field(mask, x, y, v)
            if d < 0.45:
                continue
            ridge = math.sin(x * 0.42 + y * 0.75 + v * 1.9 + math.sin(y * 0.4) * 0.8)
            c = P.SNOW[5] if ridge > 0.45 else P.SNOW[4] if ridge > -0.4 else P.SNOW[3]
            if d < 0.53 and mask != 15:
                c = P.SNOW[2]
            b.dot(x, y, c[:3] + (235 if d > 0.55 else 190,))
    return b.image()


def flames(f, big):
    """Fire in a tree: tall tongues that never repeat on neighbouring tiles."""
    w, h = (20, 30) if big else (12, 18)
    b = Brush(w, h)
    fr = P.FIRE
    for k, (cx, reach) in enumerate(((0.5, 1.0), (0.24, 0.62), (0.78, 0.7))):
        top = reach * (h - 4) * (0.82 + 0.18 * math.sin(f * 1.57 + k * 2.1))
        for y in range(int(top)):
            t = y / top
            half = (w * (0.25 if k == 0 else 0.17)) * (1 - t) ** 0.7 * (1 + 0.15 * math.sin(y * 0.9 + f * 1.57 + k))
            # Round at the foot, where it licks around whatever is burning.
            half *= (0.45, 0.72, 0.9)[y] if y < 3 else 1.0
            lean = math.sin(t * 3.2 + f * 1.57 + k * 1.3) * 1.6 * t
            for x in range(math.floor(cx * w + lean - half), math.ceil(cx * w + lean + half)):
                u = abs(x + 0.5 - cx * w - lean) / max(half, 0.6)
                heat = (1 - t) * 1.1 + (1 - u) * 0.75
                c = fr[5] if heat > 1.45 else fr[4] if heat > 1.08 else fr[3] if heat > 0.68 else fr[2] if heat > 0.36 else fr[1]
                old = b.at(x, h - 3 - y)
                if old is None or fr.index(c) > fr.index(old):
                    b.dot(x, h - 3 - y, c)
    rng = random.Random(f"spark{f}{big}")
    for _ in range(4):
        b.dot(rng.randint(1, w - 2), rng.randint(0, h // 2), rng.choice((fr[4], fr[3])))
    return b.image()


def locust(f):
    key = {"b": P.SAVANNA[0], "g": P.MEADOW[2], "w": P.SAVANNA[5], "x": P.INK, "e": P.INK}
    return art([["w..w..", ".wwggx", ".bbbe.", "e....."], ["......", "wwwggx", ".bbbe.", ".e...."]][f], key)


def swarm_shade():
    b = Brush(48, 24)
    for y in range(24):
        for x in range(48):
            if ((x - 24) / 23) ** 2 + ((y - 12) / 11) ** 2 < 0.75 + 0.4 * nz(x // 3, y // 3, 7) and (x + y) % 2:
                b.dot(x, y, P.INK_SOFT[:3] + (70,))
    return b.image()


def flotsam(v):
    rows = [
        ["...44444...", "..4355534..", ".433333334.", "..2222222.."],
        [".KKKKK.", "K45454K", "K33333K", "K45454K", ".KKKKK."],
        ["44444444445", "33333333334", "..22....22."],
    ][v]
    return art(rows, {"2": P.WOOD[1], "3": P.WOOD[2], "4": P.WOOD[4], "5": P.WOOD[5], "K": P.INK})


def build():
    a = lib.Atlas("nature")
    for s in SEASONS:
        for v in range(4):
            a.add(f"f/stumps/{s}/v{v}", stumps(s, v), 1, -2)
            a.add(f"f/saplings/{s}/v{v}", saplings(s, v), 1, 1)
            a.add(f"f/charred/{s}/v{v}", charred(s, v), 5, 14)
    a.add("f/beaver_dam/v0", [beaver_dam(f) for f in range(4)], 6, 3, 5)
    for m in range(1, 16):
        for v in range(4 if m == 15 else 1):
            a.add(f"cover/flood/{m}/{v}", [flood(m, v, f) for f in range(4)], 0, 0, 3)
            a.add(f"cover/silt/{m}/{v}", silt(m, v))
            a.add(f"cover/ash/{m}/{v}", ash(m, v))
            a.add(f"cover/drift/{m}/{v}", drift(m, v))
    for v in range(4):
        a.add(f"cover/cracks/{v}", cracks(v))
    a.add("wild/flames/tree", [flames(f, True) for f in range(4)], 10, 27, 9)
    a.add("wild/flames/low", [flames(f, False) for f in range(4)], 6, 15, 9)
    a.add("wild/locust", [locust(f) for f in range(2)], 2, 1, 14)
    a.add("wild/swarm_shade", swarm_shade(), 24, 12)
    for v in range(3):
        a.add(f"wild/flotsam/{v}", flotsam(v), 5, 3)
    shapes, key = nature_beasts.prints()
    for name, rows in shapes.items():
        a.add(f"wild/prints/{name}", art(rows, key), 3, 3)
    fps = {"idle": 2, "walk": 7}
    for name, sheets in nature_beasts.beasts().items():
        frames, ox, oy = render(sheets)
        for anim, images in frames.items():
            speed = 4 if len(sheets) == 2 else fps[anim.split("/")[0]]
            a.add(f"u/{name}/{anim}", images, ox, oy, speed)
    nature_sites.add_all(a)
    a.save()
