"""Vignettes for expeditions, `scene/<id>`, 96x64 and opaque: what a party finds in front of it, one for each scene."""

import math
import random
import re
from pathlib import Path

import palette as P
from atlas_title import cottage, pine
from ui_kit import Pix
from ui_scenes import F, G, H, ST, W, WD, bands, flame, hill, lantern, light, person
from ui_scenes_more import crowd, draw, meadow, winter

R, B, GR, V, PL, TH, S, E, WA, FO = (P.CLOTH_RED, P.ROOF_BLUE, P.GRASS, P.MAGIC, P.PLASTER, P.ROOF_THATCH, P.SNOW, P.EARTH, P.WATER,
                                     P.FOLIAGE)
NIGHT = [P.DEEP[0], P.DEEP[0], P.DEEP[1], V[0], V[1]]


# --- things that turn up again and again --------------------------------------------------------------------------------

def donkey(t, x, y, f=1, pack=True, sit=False):
    c = [ST[0], ST[1], ST[2], ST[3]]
    if sit:
        t.ell(x, y - 5, 8, 5, c[2]), t.ell(x + 4 * f, y - 9, 5, 5, c[2]), t.rect(x + 5 * f, y - 4, 2, 4, c[1])
        x, y = x + 1 * f, y + 1
    else:
        t.ell(x, y - 10, 8, 4, c[2]), t.ell(x - f, y - 12, 6, 2, c[3])
        for dx in (-6, -3, 4, 6):
            t.rect(x + dx, y - 8, 2, 8, c[1])
    t.poly([(x + 5 * f, y - 10), (x + 9 * f, y - 19), (x + 12 * f, y - 17), (x + 9 * f, y - 9)], c[2])
    t.ell(x + 12 * f, y - 16, 4, 2.4, c[2]), t.ell(x + 15 * f, y - 15, 1.8, 1.8, PL[3])
    t.line(x + 9 * f, y - 18, x + 8 * f, y - 24, c[2], 2), t.dot(x + 12 * f, y - 17, P.INK)
    if pack:
        t.rect(x - 5, y - 18, 8, 6, R[2]), t.rect(x - 5, y - 18, 8, 1, R[4]), t.rect(x - 2, y - 18, 1, 6, G[3])


def party(p, x, y, f=1, lit=False, n=3):
    """The travellers, seen a little from behind: a captain, a scholar and somebody with a staff."""
    who = [(0, 0, R, P.HAIR[1], 22), (11, 2, B, P.HAIR[3], 21), (21, -1, FO, P.HAIR[4], 22)][:n]
    for i, (dx, dy, cloth, hair, h) in enumerate(who):
        person(p, x + dx * f, y + dy, cloth, skin=P.SKIN[i % 3], hair=hair, h=h, face=f, hood=i == 2, arm=(5 * f, 2 - i) if i != 1 else None)
    if n > 2:
        sx = x + 26 * f
        p.line(sx, y - 21, sx, y - 1, WD[3])
    if lit:
        lantern(p, x + 6 * f, y - 11)


def stones(p, y0, y1, x0=0, x1=W, c=ST, seed=1, base=1):
    """Courses of old masonry."""
    rnd = random.Random(seed)
    p.rect(x0, y0, x1 - x0, y1 - y0, c[base])
    for j, y in enumerate(range(y0, y1, 5)):
        p.rect(x0, y, x1 - x0, 1, c[base - 1])
        for x in range(x0 + (j % 2) * 5, x1, 10):
            p.rect(x, y, 1, min(5, y1 - y), c[base - 1])
            if rnd.random() < 0.35:
                p.rect(x + 2, y + 1, min(6, max(0, x1 - x - 2)), 1, c[base + 1])


def rock(p, x0, x1, top, bottom, c, seed):
    """A ragged wall of a cave between two heights that depend on x."""
    rnd = random.Random(seed)
    for x in range(x0, x1):
        a, b = round(top(x)), round(bottom(x))
        p.rect(x, a, 1, b - a, c[1])
    for _ in range((x1 - x0) * 2):
        x = rnd.randrange(x0, x1)
        a, b = round(top(x)), round(bottom(x))
        if b - a > 4:
            y = rnd.randint(a, b - 3)
            p.line(x, y, min(x1 - 1, x + 3), y + rnd.randint(-1, 1), c[rnd.choice((0, 2, 2))])


def sea(p, y0, c=WA, seed=2):
    p.rect(0, y0, W, H - y0, c[2]), p.rect(0, y0, W, 1, c[4])
    rnd = random.Random(seed)
    for _ in range((H - y0) * 3):
        y = rnd.randrange(y0 + 1, H)
        p.rect(rnd.randrange(W), y, rnd.randint(2, 4 + (y - y0) // 6), 1, c[rnd.choice((1, 3, 3, 4))])


def boat(t, x, y, k=12, f=1):
    for j in range(5):
        t.rect(x - k + j, y + j, 2 * k - 2 * j, 1, WD[3 if j == 0 else 2 if j < 3 else 1])
    t.rect(x - 1, y - 24, 2, 24, WD[1])
    t.poly([(x + 2 * f, y - 23), (x + 2 * f, y - 5), (x + 12 * f, y - 6)], PL[4]), t.line(x + 2 * f, y - 14, x + 7 * f, y - 14, R[2])


def road(p, x0, x1, y0, c=E, wide=16):
    for y in range(y0, H):
        t = (y - y0) / (H - y0)
        cx, half = x0 + (x1 - x0) * t ** 0.8, 1.5 + wide * t
        p.rect(round(cx - half), y, round(2 * half), 1, c[4]), p.dot(round(cx - half), y, c[5]), p.rect(round(cx + half) - 1, y, 2, 1, c[2])


def grey(p):
    """Takes the colour out of everything there is."""
    ramp = [P.INK, P.INK_SOFT, ST[0], ST[1], ST[2], ST[3], ST[4], ST[5]]
    for y in range(H):
        for x in range(W):
            r, g, b = p.px[x, y][:3]
            v = (r * 3 + g * 5 + b * 2) / 2550
            p.dot(x, y, ramp[min(7, int(v * 8))])


# --- on the way ----------------------------------------------------------------------------------------------------------

def river_in_flood():
    p = meadow(5, sky=[ST[1], ST[2], ST[3], ST[4]], flowers=False)
    for y in range(38, H):
        for x in range(W):
            edge = 26 + (y - 38) * 0.5 + 3 * math.sin(y / 3)
            if edge < x < 78 + 4 * math.sin(y / 4):
                n = math.sin(x * 0.3 + y * 1.4) + math.sin(x * 0.12 - y * 0.9)
                p.dot(x, y, E[4] if n > 1.3 else E[1] if n < -1.1 else E[2] if n < 0.3 else E[3])
    def tree(t):
        t.line(42, 54, 74, 42, WD[1], 5), t.line(43, 52, 74, 40, WD[3], 2)
        for a, b in ((60, 36), (68, 33), (76, 36), (52, 41)):
            t.line(a - 3, b + 10, a, b, WD[2], 2), t.ell(a, b, 3, 2, FO[3])
        for a, b in ((37, 50), (36, 56), (40, 60)):
            t.line(43, 54, a, b, WD[1], 2)
    draw(p, tree)
    for x, y in ((40, 58), (52, 53), (64, 48), (70, 51), (47, 47)):
        p.rect(x, y, 5, 1, PL[4]), p.dot(x + 2, y + 1, PL[5])
    draw(p, lambda t: donkey(t, 12, 61, 1, sit=True))
    person(p, 27, 55, R, h=21, arm=(6, 3))
    for i in range(40):
        x, y = (i * 37) % W, (i * 23) % 50
        p.line(x, y, x - 1, y + 3, ST[4])
    return p


def toll_bridge():
    p = meadow(3)
    sea(p, 48, WA, 4)
    def bridge(t):
        for x in range(8, 96):
            y = round(46 - 9 * math.sin(math.pi * (x - 8) / 92))
            t.rect(x, y, 1, 7, ST[3]), t.dot(x, y, ST[5]), t.dot(x, y + 6, ST[2])
        for x in (14, 34, 78):
            t.rect(x, 46, 8, 17, ST[2]), t.rect(x, 46, 1, 17, ST[4])
        for x in range(12, 94, 9):
            y = round(46 - 9 * math.sin(math.pi * (x - 8) / 92))
            t.rect(x, y - 5, 2, 5, ST[4])
    draw(p, bridge)
    def stool(t):
        t.rect(60, 30, 9, 2, WD[4]), t.line(61, 32, 60, 37, WD[2], 2), t.line(67, 32, 69, 37, WD[2], 2)
        t.rect(72, 33, 5, 5, P.METAL[4]), t.rect(72, 33, 5, 1, P.METAL[5])
        t.poly([(60, 30), (68, 30), (67, 18), (61, 18)], TH[2]), t.rect(57, 28, 6, 3, TH[1]), t.rect(56, 30, 2, 7, TH[1])
        t.ell(64, 13, 3.4, 4, P.SKIN[0][2]), t.poly([(60, 14), (66, 15), (62, 24)], P.HAIR[5]), t.ell(64, 9, 5, 1.6, WD[2]), t.rect(62, 6, 5, 3, WD[2])
    draw(p, stool)
    p.dot(61, 12, P.INK)
    person(p, 36, 40, R, h=21, arm=(6, 2)), person(p, 24, 43, B, h=20)
    return p


def fog_on_the_moor():
    p = Pix(W, H)
    bands(p, [ST[2], ST[3], ST[4], ST[4], ST[5]], 0, H)
    hill(p, 44, 3, 10, 2, ST[3], ST[4]), hill(p, 52, 2, 8, 4, P.MARSH[3], P.MARSH[4])
    for x, y in ((14, 50), (76, 47), (88, 52)):
        p.rect(x, y - 13, 4, 13, ST[2]), p.rect(x, y - 13, 1, 13, ST[3])
    def bell(t):
        t.rect(60, 18, 2, 32, ST[2]), t.rect(74, 18, 2, 32, ST[2]), t.rect(58, 17, 20, 2, ST[2]), t.ell(68, 24, 4, 4, ST[2]), t.rect(63, 25, 10, 3, ST[2])
    bell(p)
    party(p, 24, 60, lit=True)
    light(p, 31, 52, 11, {ST[4]: G[5], ST[5]: G[5], P.MARSH[3]: P.MARSH[5], ST[3]: G[4]})
    rnd = random.Random(2)
    for _ in range(26):
        x, y, n = rnd.randrange(-10, W), rnd.randrange(26, H), rnd.randint(14, 34)
        for i in range(n):
            if (x + i + y) % 2:
                p.dot(x + i, y, ST[5])
    return p


def strangers_fire():
    p = Pix(W, H)
    bands(p, NIGHT, 0, 44)
    for x, y in ((8, 6), (30, 12), (70, 5), (86, 15), (52, 8)):
        p.dot(x, y, PL[5])
    rnd = random.Random(5)
    for x in range(0, W, 7):
        pine(p, x, 46 + rnd.randint(-2, 2), rnd.randint(18, 32), P.INK, P.PINE[0])
    p.rect(0, 45, W, 19, P.PINE[1])
    light(p, 48, 53, 34, {P.PINE[1]: E[2], P.PINE[0]: P.PINE[2]}, 0.45), light(p, 48, 54, 20, {E[2]: E[4]}, 0.4)
    def camp(t):
        for x in (40, 45, 50, 55):
            t.ell(x, 57, 3, 2, ST[2])
        t.line(38, 58, 47, 32, WD[2], 2), t.line(58, 58, 48, 32, WD[2], 2)
        t.rect(48, 34, 1, 6, ST[1]), t.ell(48, 44, 6, 4.4, P.METAL[1]), t.rect(42, 40, 13, 2, P.METAL[2])
        t.line(54, 40, 58, 33, WD[4])
        t.rect(70, 53, 16, 5, WD[2]), t.ell(70, 55.5, 2, 2.6, WD[4]), t.rect(14, 54, 15, 5, WD[2]), t.ell(29, 56.5, 2, 2.6, WD[4])
    flame(p, 46, 56, 11, 4), flame(p, 51, 56, 9, 3)
    draw(p, camp)
    for x, y in ((46, 36), (50, 32), (47, 28), (52, 25)):
        p.rect(x, y, 2, 2, ST[3])
    return p


def cart_in_the_ditch():
    p = meadow(8)
    road(p, 60, 78, 42, wide=26)
    p.poly([(0, 56), (44, 50), (60, 63), (0, 63)], E[1]), p.line(0, 56, 44, 50, E[3])
    def cart(t):
        t.poly([(12, 40), (40, 33), (45, 47), (17, 55)], WD[3]), t.poly([(12, 40), (40, 33), (41, 36), (13, 43)], WD[4])
        for i in range(1, 4):
            t.line(12 + i * 7, 39 - i * 2, 17 + i * 7, 54 - i * 2, WD[1])
        t.ell(22, 34, 8, 8, WD[1]), t.ell(22, 34, 6, 6, WD[4]), t.ell(22, 34, 5, 5, E[2])
        for a in range(0, 180, 45):
            c, s = 6 * math.cos(math.radians(a + 20)), 6 * math.sin(math.radians(a + 20))
            t.line(round(22 - c), round(34 - s), round(22 + c), round(34 + s), WD[3])
        t.ell(22, 34, 1.6, 1.6, G[3])
        t.ell(50, 55, 4, 3, TH[3]), t.ell(56, 58, 3.4, 3, P.AUTUMN[3]), t.ell(38, 58, 3.4, 3, P.AUTUMN[3]), t.ell(46, 60, 3, 2.4, P.AUTUMN[2])
    draw(p, cart)
    draw(p, lambda t: donkey(t, 82, 54, -1, pack=False))
    person(p, 60, 56, TH, hair=P.HAIR[2], h=16, arm=(6, -4), legs=False)
    for x in (30, 32, 14):
        p.line(x, 24, x + 2, 22, PL[5])
    return p


def wolves_at_dusk():
    p = winter(4, dusk=True)
    p.rect(0, 46, W, 18, P.PINE[1])
    rnd = random.Random(6)
    for x in list(range(0, 32, 6)) + list(range(66, 100, 6)):
        pine(p, x, 50 + rnd.randint(-2, 3), rnd.randint(28, 42), P.INK, P.PINE[0])
    light(p, 48, 58, 26, {P.PINE[1]: E[3], P.INK: P.PINE[0]}, 0.5)
    for i, (x, y) in enumerate(((6, 40), (15, 45), (24, 38), (70, 42), (80, 37), (88, 45), (36, 34), (60, 33), (10, 51), (84, 53), (45, 31))):
        p.dot(x, y, G[5]), p.dot(x + 1, y, G[4]), p.dot(x + 4, y, G[5]), p.dot(x + 5, y, G[4])
    flame(p, 48, 59, 14, 5)
    draw(p, lambda t: (t.rect(41, 59, 15, 3, WD[2]), t.rect(41, 59, 15, 1, WD[4])))
    person(p, 34, 61, R, h=22, face=-1, arm=(-7, -5)), p.line(26, 32, 26, 44, WD[3]), flame(p, 26, 34, 6, 2)
    person(p, 63, 61, FO, h=20, hood=True)
    return p


# --- the fallen hall --------------------------------------------------------------------------------------------------------

def hall_of_echoes():
    p = Pix(W, H, ST[0])
    stones(p, 0, 46, c=ST, seed=3)
    for x in (4, 24, 66, 86):
        p.rect(x, 0, 7, 48, ST[2]), p.rect(x, 0, 2, 48, ST[3]), p.rect(x + 5, 0, 2, 48, ST[1]), p.rect(x - 1, 45, 9, 3, ST[3])
    p.poly([(36, 0), (60, 0), (56, 12), (50, 7), (43, 14)], B[4]), p.poly([(40, 0), (56, 0), (52, 6), (46, 4)], B[5])
    for i in range(46):
        for x in range(41 - i // 4, 54 + i // 5):
            if (x + i) % 3 == 0 and i > 10:
                c = p.px[x, i]
                p.dot(x, i, {ST[1]: ST[3], ST[0]: ST[2], ST[2]: ST[4]}.get(c, c))
    p.rect(0, 47, W, 17, ST[1]), p.rect(0, 47, W, 1, ST[3])
    for i in range(24):
        p.rect((i * 29) % W, 50 + (i * 7) % 13, 5, 1, ST[2])
    for r in (6, 11, 16):       # what was said, coming back
        for a in range(-60, 61, 4):
            x, y = 66 - r * math.cos(math.radians(a)), 36 + r * math.sin(math.radians(a))
            p.dot(round(x), round(y), P.WINDOW_LIT[2])
    party(p, 22, 60)
    draw(p, lambda t: (t.poly([(68, 56), (76, 50), (84, 55), (82, 60), (70, 61)], ST[3]), t.poly([(68, 56), (76, 50), (78, 54)], ST[4])))
    return p


def table_still_laid():
    p = Pix(W, H, V[0])
    stones(p, 0, 34, c=[P.INK, P.INK_SOFT, ST[0], ST[1]], seed=4)
    for x in (14, 45, 76):
        p.rect(x, 4, 8, 20, P.INK), p.rect(x + 1, 5, 6, 18, V[2]), p.rect(x + 4, 5, 1, 18, P.INK), p.rect(x + 1, 13, 6, 1, P.INK)
    def setting(t):
        t.rect(38, 13, 2, 18, WD[1]), t.rect(56, 13, 2, 18, WD[1]), t.rect(38, 11, 20, 14, R[1]), t.rect(40, 13, 16, 11, R[2]), t.dots([(38, 9), (57, 9), (38, 10), (57, 10)], G[3])
        t.poly([(34, 30), (62, 30), (95, 63), (0, 63)], PL[2]), t.poly([(34, 30), (48, 30), (48, 63), (0, 63)], PL[3])
    draw(p, setting)
    for i in range(5):
        y = 33 + i * i + i * 3
        half = 13 + (y - 30)
        for x in (48 - half + 5, 48 + half - 8 - i // 2):
            k = 1 + i // 2
            p.ell(x + k, y, 2 + k, 1 + k * 0.5, P.METAL[3]), p.ell(x + k, y, 1 + k, 0.6 + k * 0.4, PL[4])
            p.rect(x + (5 + k if x < 48 else -4 - k), y - 3 - k, 2 + k // 2, 3 + k, G[2]), p.rect(x + (5 + k if x < 48 else -4 - k), y - 3 - k, 2 + k // 2, 1, G[4])
    def candles(t):
        for x, y, n in ((47, 40, 6), (46, 52, 9)):
            t.rect(x, y - n, 3, n, PL[4]), t.rect(x - 2, y, 7, 2, G[2])
    draw(p, candles)
    rnd = random.Random(3)
    for _ in range(70):
        x, y = rnd.randrange(W), rnd.randrange(30, H)
        if p.px[x, y] in (PL[3], PL[2]):
            p.rect(x, y, 2, 1, PL[1])
    for x0, x1 in ((40, 24), (56, 74)):        # cobwebs
        for i in range(12):
            p.dot(round(x0 + (x1 - x0) * i / 12), round(11 - 8 * i / 12 + 3 * math.sin(math.pi * i / 12)), ST[3])
    return p


# --- the cave ---------------------------------------------------------------------------------------------------------------

def narrow_place():
    p = Pix(W, H, P.INK)
    rock(p, 0, 46, lambda x: 0, lambda x: H, E, 1), rock(p, 51, W, lambda x: 0, lambda x: H, E, 2)
    for y in range(H):
        l, r = round(41 + 3 * math.sin(y / 5) - y * 0.05), round(52 + 2.4 * math.sin(y / 4 + 1) + y * 0.05)
        p.rect(l, y, r - l, 1, P.INK), p.rect(l - 2, y, 2, 1, E[3]), p.rect(r, y, 1, 1, E[0])
    light(p, 42, 40, 26, {E[1]: E[3], E[2]: E[4], E[0]: E[2]})
    person(p, 46, 54, R, h=22, arm=(4, -4)), lantern(p, 51, 34)
    person(p, 24, 61, B, h=22, hair=P.HAIR[3], arm=(7, 1))
    p.line(32, 50, 42, 47, TH[4])
    for y in (14, 20, 26):      # breath
        for i in range(12):
            p.dot(48 + i, y + round(1.5 * math.sin(i / 2)), B[4] if i % 3 else B[5])
    return p


def something_breathing():
    p = Pix(W, H, P.INK)
    rock(p, 0, W, lambda x: 0, lambda x: 9 + 6 * abs(math.sin(x / 9)), E, 3)
    p.rect(0, 50, W, 14, E[0])
    for i in range(50):
        p.rect((i * 31) % W, 51 + (i * 11) % 12, 4, 1, E[1])
    for i in range(60):      # what they came for
        x = 18 + (i * 17) % 56
        p.rect(x, 53 + (i * 5) % 5, 2, 1, G[2 + i % 3])
    def beast(t):
        t.ell(56, 39, 34, 17, FO[1]), t.ell(52, 34, 27, 11, FO[2]), t.ell(28, 48, 13, 7, FO[1]), t.ell(26, 46, 10, 4.4, FO[2])
        t.ell(76, 53, 13, 4, FO[1]), t.ell(17, 49, 3, 2.4, FO[2]), t.line(24, 46, 30, 45, P.INK), t.line(30, 45, 33, 46, P.INK), t.dot(16, 48, P.INK)
        for i in range(9):
            x = 30 + i * 6
            y = 39 - 17 * math.sqrt(max(0, 1 - ((x - 56) / 34) ** 2))
            t.poly([(x - 2, y + 2), (x + 1, y - 4), (x + 3, y + 2)], P.AUTUMN[2])
        t.poly([(33, 41), (38, 34), (37, 43)], PL[4])
        for i in range(14):
            t.rect(38 + (i * 13) % 46, 32 + (i * 7) % 18, 3, 1, FO[3])
    draw(p, beast)
    for i, (x, y) in enumerate(((11, 45), (7, 42), (4, 38))):
        p.ell(x, y, 2 + i * 0.6, 1.4 + i * 0.4, ST[2])
    person(p, 8, 62, B, h=17, arm=(7, 1), hood=True)
    light(p, 16, 56, 12, {E[0]: E[2], E[1]: E[3], FO[1]: FO[2], FO[2]: FO[3]})
    return p


# --- the wreck --------------------------------------------------------------------------------------------------------------

def slanting_deck():
    p = Pix(W, H)
    bands(p, [ST[1], ST[2], ST[3], WA[4], WA[5]], 0, 40)
    sea(p, 34)
    def deck(t):
        t.poly([(0, 26), (96, 50), (96, 63), (0, 63)], WD[2])
        for i in range(1, 6):
            t.line(0, 26 + i * 7, 96, 50 + i * 7, WD[1])
        t.line(0, 26, 96, 50, WD[4])
        for i in range(0, 96, 9):
            y = 26 + i / 4
            t.rect(i, round(y - 9), 2, 9, WD[3])
        t.line(0, 17, 96, 41, WD[4], 2)
        t.poly([(56, 40), (62, 41), (74, 0), (68, 0)], WD[2]), t.line(57, 40, 69, 0, WD[4])
    draw(p, deck)
    for x, y in ((66, 12), (30, 0)):       # these hang straight
        p.line(x, 0, x, y + 8, P.INK), lantern(p, x, y + 8)
    light(p, 66, 24, 12, {WD[2]: WD[4], WD[1]: WD[3]})
    def round_things(t):
        t.ell(86, 54, 6, 6, WD[3]), t.ell(86, 54, 4, 4, WD[2]), t.ell(76, 57, 4, 4, ST[2]), t.ell(74, 56, 1.4, 1.4, ST[4]), t.ell(91, 45, 3, 3, ST[2]), t.ell(67, 60, 2.4, 2.4, P.AUTUMN[3])
    draw(p, round_things)
    person(p, 20, 46, R, h=21, arm=(6, -6)), person(p, 38, 57, B, h=20, arm=(-7, -2))
    p.line(26, 33, 32, 44, TH[4])
    return p


def captains_cabin():
    p = Pix(W, H, WD[1])
    for y in range(0, H, 7):
        p.rect(0, y, W, 1, WD[0]), p.rect(0, y + 1, W, 1, WD[2])
    p.rect(18, 6, 60, 23, P.INK), p.rect(20, 8, 56, 19, WA[3]), p.rect(20, 19, 56, 8, WA[1])
    for i in range(20):
        p.rect(20 + (i * 13) % 52, 20 + i % 7, 4, 1, WA[2])
    for x in (33, 47, 61):
        p.rect(x, 7, 2, 21, WD[0])
    p.rect(20, 16, 56, 1, WD[0])
    p.poly([(66, 11), (72, 14), (68, 18), (75, 24), (62, 22)], P.INK)        # a hand, or weed
    def desk(t):
        t.rect(12, 43, 72, 5, WD[3]), t.rect(12, 43, 72, 1, WD[5]), t.rect(16, 48, 64, 16, WD[2])
        for x in (18, 40, 62):
            t.rect(x, 50, 16, 10, WD[1]), t.rect(x + 7, 54, 3, 2, G[3])
        t.poly([(34, 42), (48, 40), (48, 33), (36, 34)], PL[4]), t.poly([(62, 42), (48, 40), (48, 33), (60, 34)], PL[5])
        t.ell(74, 40, 4, 4, G[2]), t.rect(70, 42, 9, 1, G[3]), t.rect(20, 36, 4, 7, P.METAL[2]), t.line(22, 37, 28, 27, PL[5])
    draw(p, desk)
    for i in range(4):
        p.line(38, 35 + i * 2, 46, 34 + i * 2, ST[1]), p.line(51, 34 + i * 2, 58, 35 + i * 2, ST[1]) if i < 2 else None
    p.rect(55, 39, 1, 3, B[0]), p.dot(56, 43, B[1]), p.dot(56, 45, B[1])
    p.line(48, 0, 48, 2, P.INK), lantern(p, 48, 3)
    light(p, 48, 30, 26, {WD[1]: WD[2], WD[2]: WD[3], WD[0]: WD[1]})
    for i in range(14):
        p.dot(9 + (i * 23) % 80, 44 + (i * 7) % 18, WA[4])
    return p


# --- the shrine ------------------------------------------------------------------------------------------------------------

def hundred_steps():
    p = Pix(W, H)
    bands(p, [B[3], B[4], P.BLOSSOM[4], P.AUTUMN[5]], 0, 50)
    hill(p, 44, 3, 12, 2, P.PINE[3], P.PINE[4])
    for x in range(W):
        y = round(H - 50 * math.exp(-((x - 58) / 26) ** 2))
        p.rect(x, y, 1, H - y, GR[2]), p.dot(x, y, GR[4])
    for i in range(16):
        y = 62 - i * 3
        half = 13 - i * 0.62
        cx = 40 + i * 1.25
        p.rect(round(cx - half), y, round(half * 2), 2, ST[4]), p.rect(round(cx - half), y, round(half * 2), 1, ST[5]), p.rect(round(cx - half), y + 2, round(half * 2), 1, ST[2])
    def temple(t):
        t.rect(51, 8, 2, 8, ST[4]), t.rect(66, 8, 2, 8, ST[4]), t.poly([(47, 8), (59, 1), (72, 8)], P.ROOF_RED[2]), t.line(47, 8, 59, 1, P.ROOF_RED[4])
    draw(p, temple)
    p.rect(57, 10, 5, 6, P.WINDOW_LIT[1]), p.rect(58, 10, 3, 6, P.WINDOW_LIT[2])
    draw(p, lambda t: (t.line(68, 36, 72, 54, WD[3], 2), t.poly([(69, 53), (75, 52), (77, 60), (70, 61)], TH[3]), t.line(70, 54, 72, 60, TH[1])))
    person(p, 29, 62, R, h=20), person(p, 16, 63, FO, h=20, hood=True)
    for x, y in ((82, 12), (87, 10), (10, 14)):
        p.dot(x, y, P.INK_SOFT), p.dot(x + 1, y + 1, P.INK_SOFT), p.dot(x + 2, y, P.INK_SOFT)
    return p


def the_keeper():
    p = Pix(W, H, PL[1])
    stones(p, 0, 46, c=[PL[0], PL[1], PL[2]], seed=5)
    p.rect(36, 4, 24, 28, P.INK), p.rect(38, 6, 20, 26, B[5]), p.rect(38, 22, 20, 10, GR[4]), p.rect(38, 21, 20, 2, P.PINE[4]), p.rect(47, 6, 2, 26, PL[0])
    p.rect(0, 46, W, 18, WD[2]), p.rect(0, 46, W, 1, WD[4])
    for y in range(50, H, 4):
        p.rect(0, y, W, 1, WD[1])
    def chair(t, x, f):
        t.rect(x, 49, 11, 2, WD[4]), t.rect(x, 51, 2, 9, WD[3]), t.rect(x + 9, 51, 2, 9, WD[3]), t.rect(x if f > 0 else x + 9, 36, 2, 13, WD[3]), t.rect(x if f > 0 else x + 4, 38, 7, 2, WD[3])
    draw(p, lambda t: chair(t, 70, -1))
    def keeper(t):
        chair(t, 13, 1)
        t.poly([(15, 50), (26, 50), (30, 60), (14, 60)], V[2]), t.poly([(16, 38), (24, 38), (27, 50), (15, 50)], V[3]), t.rect(24, 44, 6, 2, V[4]), t.rect(30, 44, 2, 2, P.SKIN[1][3])
        t.ell(20, 33, 4.4, 4.6, P.SKIN[1][2]), t.ell(19, 29, 5, 3, S[4]), t.ell(14, 30, 2.4, 2.4, S[5])
    draw(p, keeper)
    p.dot(23, 33, P.INK), p.line(22, 36, 24, 35, P.INK)
    def tea(t):
        t.rect(36, 46, 24, 2, WD[5]), t.rect(39, 48, 2, 12, WD[3]), t.rect(55, 48, 2, 12, WD[3])
        t.ell(48, 42, 4, 3.4, B[3]), t.line(51, 42, 54, 40, B[3]), t.rect(47, 38, 2, 1, B[5])
        for x in (38, 55):
            t.rect(x, 43, 3, 3, PL[5])
    draw(p, tea)
    person(p, 88, 62, R, h=21, face=-1)
    for x, y in ((47, 35), (49, 33), (47, 31)):
        p.dot(x, y, PL[5])
    light(p, 48, 52, 18, {WD[2]: WD[3], WD[1]: WD[2]}, 0.4)
    return p


# --- the tower -------------------------------------------------------------------------------------------------------------

def wrong_stairs():
    p = Pix(W, H, ST[0])
    stones(p, 0, H, c=ST, seed=6)
    for x in range(W):
        d = abs(x - 48) / 48
        if d > 0.55:
            for y in range(H):
                p.dot(x, y, {ST[1]: ST[0], ST[2]: ST[1], ST[0]: P.INK_SOFT}.get(p.px[x, y], p.px[x, y])) if (x + y) % 2 or d > 0.8 else None
    p.ell(48, -2, 22, 9, P.WINDOW_LIT[1]), p.ell(48, -3, 15, 6, P.WINDOW_LIT[2])
    def stairs(t):
        gone = {5, 6, 13, 14}
        for i in range(19):
            if i in gone:
                continue
            x, y = 6 + i * 4.6, 58 - i * 2.9
            t.rect(round(x), round(y), 6, 3, ST[4]), t.rect(round(x), round(y), 6, 1, ST[5]), t.rect(round(x), round(y) + 3, 4, 2, ST[2])
    draw(p, stairs)
    person(p, 24, 47, R, h=20, arm=(6, -6)), person(p, 9, 58, B, h=20, hood=True)
    p.line(30, 30, 47, 24, TH[4]), p.line(47, 24, 47, 27, P.METAL[4])
    for i in range(16):
        p.dot(32 + (i * 7) % 12, 47 + i, ST[3] if i % 3 else ST[4])
    return p


def room_at_the_top():
    p = Pix(W, H, WD[1])
    p.rect(0, 0, W, 5, WD[0])
    for x in range(2, W, 19):
        p.rect(x, 6, 15, 27, P.INK), p.rect(x + 1, 7, 13, 25, V[2])
        for y in range(7, 32):
            for i in range(13):
                q = y + 3 * math.sin((x + i) / 9)
                p.dot(x + 1 + i, y, V[4] if q < 12 else P.BLOSSOM[3] if q < 18 else P.BLOSSOM[4] if q < 21 else WA[4] if q < 25 else WA[3])
        p.rect(x + 7, 7, 1, 25, WD[0])
    p.ell(59, 14, 3, 3, PL[5]), p.ell(69, 11, 2, 2, G[5])
    p.rect(0, 36, W, 28, WD[2])
    for r, c in ((40, WD[3]), (31, WD[2]), (24, WD[3])):
        p.ell(48, 58, r, r * 0.44, c)
    def game(t):
        t.ell(48, 47, 23, 7, WD[4]), t.ell(48, 46, 21, 5.6, WD[5]), t.rect(45, 53, 7, 10, WD[2])
        t.poly([(36, 43), (58, 43), (62, 49), (33, 49)], PL[4])
        t.rect(8, 44, 11, 3, R[2]), t.rect(9, 47, 2, 10, WD[2]), t.rect(16, 47, 2, 10, WD[2]), t.rect(77, 44, 11, 3, R[2]), t.rect(78, 47, 2, 10, WD[2]), t.rect(86, 47, 2, 10, WD[2])
    draw(p, game)
    for j in range(3):
        for i in range(6):
            if (i + j) % 2:
                p.rect(36 + i * 4 - j, 43 + j * 2, 4, 2, WD[1])
    def pieces(t):
        for x, y, c in ((40, 40, P.INK_SOFT), (45, 42, PL[5]), (51, 40, PL[5]), (55, 43, P.INK_SOFT), (48, 44, R[3])):
            t.rect(x, y, 2, 4, c), t.dot(x, y - 1, c)
    draw(p, pieces)
    return p


# --- the barrow -------------------------------------------------------------------------------------------------------------

def door_with_no_handle():
    p = meadow(6, sky=[V[1], V[2], P.BLOSSOM[2], P.BLOSSOM[3]], grass=P.MEADOW)
    for x in range(W):
        y = round(H - 52 * max(0, 1 - ((x - 50) / 54) ** 2) ** 0.6)
        p.rect(x, y, 1, H - y, GR[1]), p.dot(x, y, GR[3]), p.dot(x, y + 1, GR[2])
    for i in range(50):
        x, y = (i * 37) % W, 20 + (i * 13) % 42
        if p.px[x, y] == GR[1]:
            p.line(x, y, x, y - 2, GR[3])
    def door(t):
        t.rect(33, 27, 6, 37, ST[3]), t.rect(33, 27, 2, 37, ST[4]), t.rect(63, 27, 6, 37, ST[3]), t.rect(63, 27, 2, 37, ST[4]), t.poly([(29, 27), (32, 18), (70, 17), (73, 27)], ST[4]), t.line(32, 18, 70, 17, ST[5])
        t.rect(40, 29, 22, 35, ST[2]), t.rect(40, 29, 22, 1, ST[1])
    draw(p, door)
    for x0, n in ((36, 6), (47, 3), (55, 5)):   # three words
        for i in range(n):
            p.line(x0 + i * 2, 21, x0 + i * 2 + (i % 2), 24, ST[1])
    for x in (47, 49, 51):
        p.dot(x, 20, R[2]), p.dot(x, 25, R[2])
    for i in range(9):
        a = i * 0.7
        p.dot(round(51 + (1 + i * 0.8) * math.cos(a)), round(43 + (1 + i * 0.8) * math.sin(a)), ST[4])
    person(p, 24, 62, B, h=22, arm=(7, -4), hair=P.HAIR[3]), person(p, 12, 63, R, h=21), person(p, 80, 62, FO, h=21, face=-1, hood=True)
    return p


def guest_of_honour():
    p = Pix(W, H, P.INK)
    stones(p, 0, 44, c=[P.INK, P.INK_SOFT, ST[0]], seed=8)
    p.rect(0, 44, W, 20, ST[0])
    for y in range(47, H, 4):
        p.rect(0, y, W, 1, P.INK_SOFT)
    def slab(t):
        t.rect(16, 46, 66, 12, ST[2]), t.rect(14, 43, 70, 4, ST[4]), t.rect(14, 43, 70, 1, ST[5])
        for x in range(20, 80, 10):
            t.rect(x, 49, 6, 6, ST[1]), t.dot(x + 2, 51, G[2])
        t.poly([(26, 43), (28, 36), (60, 35), (76, 39), (78, 43)], R[1]), t.line(28, 36, 60, 35, R[3]), t.rect(74, 36, 4, 7, WD[2])
        t.ell(23, 38, 4, 4, PL[4]), t.poly([(17, 41), (17, 33), (19, 36), (20, 31), (22, 35)], G[3])
        t.line(30, 34, 66, 36, P.METAL[4], 2), t.rect(33, 31, 2, 7, G[3])
        t.line(44, 37, 50, 30, R[2], 3), t.rect(49, 26, 3, 4, PL[4]), t.rect(47, 25, 7, 2, PL[4])
    draw(p, slab)
    p.dot(22, 37, P.INK), p.dot(24, 37, P.INK)
    def lids(t):
        for i, (x, y) in enumerate(((4, 60), (7, 54), (86, 60), (90, 52), (60, 61))):
            t.ell(x, y, 6, 2, [G[2], WD[3], P.METAL[3]][i % 3]), t.rect(x - 1, y - 3, 2, 2, G[4])
    draw(p, lids)
    p.line(68, 0, 68, 8, P.INK), lantern(p, 68, 9)
    light(p, 62, 24, 28, {P.INK_SOFT: ST[0], ST[0]: ST[1], P.INK: P.INK_SOFT, R[1]: R[2]})
    person(p, 88, 58, B, h=21, face=-1, arm=(-7, 0))
    return p


# --- by sea -----------------------------------------------------------------------------------------------------------------

def nothing_in_any_direction():
    p = Pix(W, H)
    bands(p, [B[3], B[4], B[4], B[5], PL[5]], 0, 34)
    p.ell(74, 10, 4, 4, G[5]), p.ell(74, 10, 2.4, 2.4, PL[5])
    sea(p, 34, WA, 7)
    draw(p, lambda t: boat(t, 44, 46, 15))
    person(p, 36, 46, R, h=13, legs=False, face=-1, arm=(-4, -3)), person(p, 54, 46, B, h=13, legs=False)
    p.rect(26, 52, 36, 1, WA[5]), p.rect(32, 54, 22, 1, WA[4])
    def gull(t):
        t.line(12, 14, 16, 17, PL[5], 2), t.line(16, 17, 21, 13, PL[5], 2), t.rect(16, 17, 3, 2, ST[4])
    draw(p, gull)
    return p


def island_that_moved():
    p = Pix(W, H)
    bands(p, [P.BLOSSOM[2], P.BLOSSOM[3], P.BLOSSOM[4], P.AUTUMN[5]], 0, 36)
    sea(p, 36, WA, 5)
    def isle(t):
        t.ell(52, 40, 36, 14, GR[2]), t.ell(48, 36, 28, 9, GR[3]), t.ell(20, 45, 12, 5, P.SAND[3])
        t.rect(60, 27, 4, 16, WA[5]), t.rect(61, 27, 1, 16, PL[5])
        for x, y, r in ((36, 24, 6), (46, 20, 7), (72, 26, 6)):
            t.rect(x - 1, y, 2, 9, WD[2]), t.ell(x, y - 1, r, r * 0.7, FO[3]), t.ell(x - 1, y - 3, r * 0.6, r * 0.4, FO[4])
    draw(p, isle)
    p.rect(0, 47, W, 17, WA[2])
    for i in range(36):
        p.rect((i * 29) % W, 48 + (i * 7) % 15, 5, 1, WA[3 + i % 2])
    p.ell(86, 47, 5, 3, GR[2]), p.dot(88, 46, P.INK), p.dot(87, 46, G[5]), p.rect(80, 50, 14, 1, WA[5])      # an eye, just at the waterline
    for y in (30, 25, 21):
        p.ell(90 + (30 - y) // 6, y, 2.4, 1.6, PL[5])
    draw(p, lambda t: boat(t, 14, 55, 9))
    return p


def glass_beach():
    p = Pix(W, H)
    bands(p, [B[4], B[5], PL[4], P.BLOSSOM[4]], 0, 26)
    sea(p, 24, WA, 3)
    for x in range(W):
        y = round(36 + 5 * math.sin(x / 20 + 1))
        p.rect(x, y, 1, H - y, P.SAND[4]), p.dot(x, y, PL[5]), p.dot(x, y + 1, WA[5])
    rnd = random.Random(9)
    for _ in range(190):
        x, y = rnd.randrange(W), rnd.randrange(43, H)
        p.dot(x, y, rnd.choice([WA[4], FO[4], B[4], V[4], G[4], PL[5], P.AUTUMN[3]]))
    def bottles(t):
        for x, y, c in ((16, 56, FO), (36, 60, WA), (62, 57, B), (82, 60, FO), (74, 48, V)):
            t.rect(x, y - 3, 9, 5, c[3]), t.rect(x + 9, y - 2, 3, 3, c[3]), t.rect(x + 12, y - 2, 2, 3, WD[3]), t.rect(x, y - 3, 9, 1, c[5]), t.rect(x + 2, y - 1, 5, 2, PL[4])
    draw(p, bottles)
    person(p, 50, 56, B, h=20, arm=(6, 5), hair=P.HAIR[4]), p.rect(57, 44, 5, 4, PL[5]), p.line(58, 45, 60, 45, ST[1])
    draw(p, lambda t: boat(t, 18, 34, 9))
    return p


# --- by land ----------------------------------------------------------------------------------------------------------------

def last_milestone():
    p = meadow(9, sky=[B[2], B[3], B[4], P.AUTUMN[5]])
    road(p, 60, 62, 38, wide=20)
    def stone(t):
        t.poly([(22, 62), (22, 32), (26, 26), (38, 26), (42, 32), (42, 62)], ST[3]), t.poly([(22, 62), (22, 32), (26, 26), (28, 26), (25, 33), (25, 62)], ST[5])
        t.ell(26, 60, 6, 3, FO[3]), t.ell(39, 61, 5, 2.4, FO[3]), t.ell(39, 29, 3, 2, P.MARSH[4])
    draw(p, stone)
    for i, rows in enumerate((("#.#", "#.#", "###", "#.#", "#.#"), ("###", "#..", "##.", "#..", "###"), ("##.", "#.#", "##.", "#.#", "#.#"), ("###", "#..", "##.", "#..", "###"))):
        for j, row in enumerate(rows):
            for k, ch in enumerate(row):
                if ch == "#":
                    p.dot(25 + i * 4 + k, 36 + j, ST[0])
    party(p, 84, 61, -1, n=2)
    draw(p, lambda t: donkey(t, 58, 60, -1))
    return p


def walking_market():
    p = Pix(W, H)
    bands(p, [P.AUTUMN[3], P.AUTUMN[4], P.AUTUMN[5], PL[5]], 0, 40)
    hill(p, 38, 2, 14, 1, P.SAVANNA[3], P.SAVANNA[4]), p.rect(0, 50, W, 14, P.SAVANNA[2])
    def stall(t, x, y, w, c):
        for i, dx in enumerate((2, w // 3, 2 * w // 3, w - 3)):
            k = 2 if i % 2 else -2
            t.line(x + dx, y, x + dx + k, y + 7, WD[2], 2), t.line(x + dx + k, y + 7, x + dx + k * 2, y + 13, WD[2], 2), t.rect(x + dx + k * 2 - 1, y + 13, 4, 2, WD[1])
        t.rect(x, y - 6, w, 7, WD[3]), t.rect(x, y - 6, w, 1, WD[5])
        t.rect(x + 1, y - 19, 1, 13, WD[2]), t.rect(x + w - 2, y - 19, 1, 13, WD[2])
        for i in range(w + 4):
            t.rect(x - 2 + i, y - 22 + abs(i - w // 2) // 6, 1, 6, c[3] if i // 4 % 2 else PL[5])
        for i in range(4):
            t.ell(x + 4 + i * (w - 6) // 4, y - 8, 2, 2, [P.AUTUMN[3], R[3], FO[4], G[3]][i])
    draw(p, lambda t: (stall(t, 66, 38, 24, B), stall(t, 36, 41, 26, FO)))
    draw(p, lambda t: stall(t, 2, 46, 28, R))
    person(p, 38, 63, V, h=17), person(p, 72, 62, TH, h=17, hair=P.HAIR[5])
    for i in range(10):
        p.rect((i * 11) % W, 60 + i % 4, 4, 1, P.SAVANNA[4])
    return p


def city_of_doors():
    p = Pix(W, H)
    bands(p, [P.DEEP[1], V[1], V[2], P.BLOSSOM[2], P.BLOSSOM[3]], 0, 34)
    p.rect(0, 34, W, 30, P.SAND[3])
    for y in range(36, H, 4):
        p.rect((y * 7) % 20, y, 60, 1, P.SAND[4])
    cl = [R, B, FO, TH, V, WA, P.AUTUMN]
    def door(t, x, y, h, c, ajar=False):
        w = h // 2
        t.rect(x, y - h, w + 4, h, WD[2]), t.rect(x, y - h, 1, h, WD[4]), t.rect(x, y - h, w + 4, 1, WD[4])
        t.rect(x + 2, y - h + 2, w, h - 2, P.WINDOW_LIT[1] if ajar else c[2])
        if ajar:
            t.rect(x + 2, y - h + 2, max(2, w // 3), h - 2, c[2]), t.rect(x + 2 + w // 2, y - h + 3, w // 3, h - 3, P.WINDOW_LIT[2])
        elif h > 12:
            t.rect(x + 3, y - h + 4, w - 2, h // 3, c[3]), t.rect(x + 3, y - h // 2 + 1, w - 2, h // 3, c[1]), t.rect(x + w - 1, y - h // 2, 1, 2, G[4])
    def far(t):
        for i in range(9):
            door(t, i * 11 - 2, 37, 8, cl[i % 7])
    def mid(t):
        for i in range(5):
            door(t, i * 20 + 3, 47, 18, cl[(i * 3 + 1) % 7], i == 3)
    def near(t):
        for i, x in enumerate((2, 34, 74)):
            door(t, x, 62, 32, cl[(i * 2 + 4) % 7])
    draw(p, far), draw(p, mid), draw(p, near)
    for x, y in ((76, 26), (80, 22), (84, 27)):       # music
        p.line(x + 2, y - 5, x + 2, y, P.INK), p.rect(x, y, 3, 2, P.INK), p.dot(x + 3, y - 4, P.INK)
    person(p, 62, 61, R, h=19, hair=P.HAIR[1])
    return p


# --- to the first fire -----------------------------------------------------------------------------------------------------

def grey_country():
    p = meadow(2, flowers=False)
    road(p, 44, 40, 42)
    for x, y in ((74, 48), (88, 44)):
        p.line(x, y, x, y - 18, WD[1]), p.line(x, y - 10, x - 6, y - 17, WD[1]), p.line(x, y - 12, x + 6, y - 20, WD[1])
    party(p, 26, 60)
    draw(p, lambda t: donkey(t, 10, 62, 1))
    grey(p)
    p.rect(32, 44, 1, 2, R[2]), p.dot(24, 46, R[2])       # nearly
    return p


def bridge_of_smoke():
    p = Pix(W, H)
    bands(p, [P.INK, P.DEEP[0], V[0], V[1], P.AUTUMN[1], P.AUTUMN[2]], 0, H)
    for x, y in ((10, 6), (24, 12), (66, 4), (80, 10), (45, 9), (90, 20)):
        p.dot(x, y, PL[5])
    def cliff(t):
        t.poly([(0, 38), (22, 38), (19, 50), (14, 63), (0, 63)], ST[1]), t.line(0, 38, 22, 38, ST[3]), t.poly([(96, 32), (78, 33), (82, 46), (88, 63), (96, 63)], ST[1]), t.line(78, 33, 96, 32, ST[3])
    draw(p, cliff)
    rnd = random.Random(4)
    for x in range(20, 82):
        y = 38 - 7 * math.sin(math.pi * (x - 20) / 62) - (x - 20) * 0.08
        for _ in range(4):
            dy = rnd.uniform(-2, 7)
            p.rect(x, round(y + dy), 2, 1, ST[5 if dy < 1 else 4 if dy < 4 else 3])
    for x in range(22, 80):
        y = round(38 - 7 * math.sin(math.pi * (x - 20) / 62) - (x - 20) * 0.08)
        p.dot(x, y + 1, ST[2]) if x % 5 else None
    for x, y, n in ((28, 50, 9), (48, 46, 12), (68, 44, 10)):
        for i in range(n):
            if i % 2:
                p.dot(x + round(2 * math.sin(i)), y + i, ST[3])
    person(p, 44, 31, R, h=18, arm=(5, -3)), person(p, 13, 39, B, h=18), person(p, 5, 40, FO, h=18, hood=True)
    p.ell(88, 27, 5, 4, F[2]), p.ell(88, 27, 3, 2.4, F[4])
    return p


def those_who_went_before():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], V[0], V[1], P.AUTUMN[1], P.AUTUMN[3]], 0, 38)
    hill(p, 36, 2, 16, 1, V[0], V[1]), p.rect(0, 42, W, 22, E[1])
    road(p, 80, 62, 40, wide=20)
    def old(t, x, y, c, hat):
        t.poly([(x - 4, y), (x + 5, y), (x + 3, y - 10), (x - 2, y - 10)], c[2]), t.line(x - 2, y - 10, x - 4, y, c[3]), t.rect(x + 2, y - 4, 7, 3, c[1]), t.rect(x + 8, y - 4, 2, 4, WD[1])
        t.ell(x + 1, y - 13, 2.6, 3, P.SKIN[(x // 7) % 3][2])
        if hat == 0:
            t.ell(x + 1, y - 16, 5, 1.4, WD[2]), t.rect(x - 1, y - 19, 4, 3, WD[2])
        elif hat == 1:
            t.ell(x + 1, y - 15, 3, 2.4, P.METAL[3]), t.rect(x + 1, y - 20, 1, 4, R[2])
        elif hat == 2:
            t.ell(x, y - 14, 3, 3, PL[4])
        else:
            t.poly([(x - 2, y - 15), (x + 1, y - 21), (x + 4, y - 15)], V[2])
        t.ell(x - 8, y - 3, 3, 3.4, TH[1]), t.rect(x - 10, y - 5, 5, 1, TH[3])
    draw(p, lambda t: (old(t, 58, 49, FO, 3), old(t, 36, 49, V, 1), old(t, 13, 50, WA, 2)))
    draw(p, lambda t: (old(t, 48, 61, TH, 0), old(t, 24, 62, R, 1)))
    party(p, 84, 62, 1, n=1)
    light(p, 80, 38, 16, {P.AUTUMN[3]: P.AUTUMN[5], E[4]: E[5], V[0]: P.AUTUMN[2]})
    return p


def the_first_fire():
    p = Pix(W, H)
    bands(p, [P.INK, P.INK, P.DEEP[0], P.DEEP[0], V[0]], 0, 48)
    rnd = random.Random(11)
    for _ in range(60):
        x, y = rnd.randrange(W), rnd.randrange(40)
        p.dot(x, y, rnd.choice([PL[5], S[2], V[3], V[2]]))
    for x in range(W):
        y = round(46 + 2 * math.sin(x / 13))
        p.rect(x, y, 1, H - y, V[0]), p.dot(x, y, V[1])
    light(p, 48, 54, 40, {V[0]: E[1], V[1]: E[3]}, 0.42), light(p, 48, 54, 27, {E[1]: E[3]}, 0.4), light(p, 48, 54, 14, {E[3]: F[4]}, 0.4)
    flame(p, 48, 54, 17, 5)
    def three(t):
        t.ell(38, 55, 4, 5, P.INK_SOFT), t.ell(58, 55, 4, 5, P.INK_SOFT), t.ell(48, 59, 5, 3, P.INK_SOFT)
        for x, y in ((40, 52), (56, 52), (48, 57)):
            t.ell(x, y, 1.4, 1, F[2])
    draw(p, three)
    def sitting(t, x, y, c, hair, f):
        t.poly([(x - 5, y), (x + 5, y), (x + 3, y - 11), (x - 3, y - 11)], c[2]), t.line(x + 3 * f, y - 11, x + 5 * f, y, F[3]), t.rect(min(x, x + 7 * f), y - 4, 8, 3, c[1])
        t.ell(x, y - 14, 3, 3.2, P.SKIN[1][2]), t.ell(x - f, y - 16, 3, 2, hair), t.dot(x + 2 * f, y - 14, F[4])
    draw(p, lambda t: (sitting(t, 16, 58, R, P.HAIR[1], 1), sitting(t, 80, 58, B, P.HAIR[3], -1), sitting(t, 72, 51, FO, P.HAIR[4], -1)))
    for x, y in ((46, 33), (52, 28), (44, 24), (50, 19), (47, 13)):
        p.dot(x, y, F[4]), p.dot(x + 1, y + 2, F[3])
    return p


def other_lanterns():
    p = Pix(W, H)
    bands(p, NIGHT, 0, 44)
    p.ell(48, 8, 4, 4, PL[5])
    hill(p, 38, 3, 12, 2, P.PINE[0], P.PINE[1]), p.rect(0, 45, W, 19, P.PINE[1])
    def ruin(t):
        t.rect(34, 24, 6, 22, ST[1]), t.rect(56, 20, 6, 26, ST[1]), t.rect(34, 24, 2, 22, ST[2]), t.rect(56, 20, 2, 26, ST[2]), t.rect(32, 20, 26, 5, ST[2])
    draw(p, ruin)
    light(p, 22, 54, 20, {P.PINE[1]: E[3], P.PINE[0]: P.PINE[2]}, 0.6), light(p, 74, 54, 20, {P.PINE[1]: E[3], P.PINE[0]: P.PINE[2]}, 0.6)
    party(p, 10, 61, 1, lit=True, n=2)
    person(p, 84, 61, V, h=22, face=-1, hair=P.HAIR[0]), person(p, 72, 62, G, h=21, face=-1, skin=P.SKIN[2], hood=True, arm=(-6, 2))
    lantern(p, 66, 51), lantern(p, 21, 50)
    draw(p, lambda t: donkey(t, 92, 58, -1))
    return p


SCENES = {f.__name__: f for f in (
    river_in_flood, toll_bridge, fog_on_the_moor, strangers_fire, cart_in_the_ditch, wolves_at_dusk, hall_of_echoes, table_still_laid, narrow_place,
    something_breathing, slanting_deck, captains_cabin, hundred_steps, the_keeper, wrong_stairs, room_at_the_top, door_with_no_handle, guest_of_honour,
    nothing_in_any_direction, island_that_moved, glass_beach, last_milestone, walking_market, city_of_doors, grey_country, bridge_of_smoke,
    those_who_went_before, the_first_fire, other_lanterns)}


def ids():
    """Every scene in the content tables."""
    text = (Path(__file__).resolve().parents[2] / "crates" / "content" / "src" / "heroes" / "scenes.rs").read_text()
    return re.findall(r'\w+ = "(\w+)",', re.search(r"    Scene (?:in .*?)?\{(.*?)\n    \}", text, re.S)[1])


def add_all(atlas, scale2):
    for name, paint in SCENES.items():
        atlas.add(f"scene/{name}", scale2(paint().img))
