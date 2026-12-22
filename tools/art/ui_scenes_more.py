"""More dilemma vignettes, 96x64, opaque. They share a handful of settings and a cast with `ui_scenes.py`."""

import math
import random

import palette as P
from atlas_title import cottage, pine
from ui_kit import Pix, outline
from ui_scenes import F, G, H, ST, W, WD, bands, flame, hill, lantern, light, person

R, B, GR, V, PL, TH = P.CLOTH_RED, P.ROOF_BLUE, P.GRASS, P.MAGIC, P.PLASTER, P.ROOF_THATCH


# --- settings ------------------------------------------------------------------------------------------------------------

def meadow(seed=1, sky=None, grass=GR, far=P.PINE, flowers=True):
    """Rolling country under a clear sky."""
    p = Pix(W, H)
    bands(p, sky or [B[3], B[4], B[5], P.MEADOW[5]], 0, 42)
    hill(p, 34, 3, 13, seed, far[3], far[4]), hill(p, 40, 2, 11, seed + 2, grass[3], grass[4]), hill(p, 47, 1.5, 15, seed + 4, grass[2], grass[3])
    rnd = random.Random(seed)
    for _ in range(34):
        x, y = rnd.randrange(W), rnd.randrange(50, H)
        p.line(x, y, x, y - 2, grass[4]), p.dot(x + 1, y, grass[1])
        if flowers and rnd.random() < 0.3:
            p.dot(x, y - 3, rnd.choice([R[4], PL[5], G[4]]))
    return p


def winter(seed=1, dusk=False):
    """The same country under snow."""
    s = P.SNOW
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[1], P.DEEP[2], V[1], V[2]] if dusk else [s[0], s[1], s[2], s[3]], 0, 42)
    hill(p, 34, 3, 13, seed, s[1], s[2]), hill(p, 41, 2, 11, seed + 2, s[2], s[4])
    rnd = random.Random(seed)
    for x in range(1, W, 9):
        n = rnd.randint(9, 15)
        pine(p, x, 40 + rnd.randint(-2, 2), n, P.PINE[1], P.PINE[2])
        for j in range(0, n, 4):
            p.dot(x, 40 - n + j, s[5]), p.dot(x - 1, 41 - n + j, s[5])
    hill(p, 47, 1.2, 14, seed + 5, s[3], s[5])
    for _ in range(26):
        p.rect(rnd.randrange(W), rnd.randrange(50, H), rnd.randint(2, 5), 1, s[2])
    return p


def snowfall(p, seed, n=50):
    rnd = random.Random(seed)
    for _ in range(n):
        p.dot(rnd.randrange(W), rnd.randrange(H), P.SNOW[5])


def square(seed=1, sky=None, night=False):
    """A cobbled market square between houses."""
    p = Pix(W, H)
    bands(p, sky or ([P.DEEP[0], P.DEEP[1], V[0], V[1]] if night else [B[3], B[4], B[5], PL[4]]), 0, 40)
    for x, y, w, h, r in ((-3, 42, 22, 15, P.ROOF_RED), (20, 41, 17, 11, TH), (58, 41, 16, 12, B), (76, 42, 23, 16, P.ROOF_RED)):
        cottage(p, x, y, w, h, r, windows=3)
    p.rect(0, 42, W, 22, P.EARTH[3])
    rnd = random.Random(seed)
    for y in range(43, H, 3):
        for x in range((y % 2) * 3, W, 6):
            p.rect(x + rnd.randint(0, 1), y, 4, 1, P.EARTH[4 if rnd.random() < 0.6 else 2])
    return p


def chamber(wall=WD, seed=1, windowed=True):
    """The council chamber: boards, beams and a tall window."""
    p = Pix(W, H, wall[1])
    for x in range(0, W, 8):
        p.rect(x, 0, 1, 46, wall[0]), p.rect(x + 1, 0, 1, 46, wall[2])
    p.rect(0, 0, W, 4, wall[0]), p.rect(0, 4, W, 1, wall[2])
    if windowed:
        p.rect(39, 8, 18, 25, P.INK), p.rect(40, 9, 16, 23, B[4]), p.rect(40, 24, 16, 8, P.MEADOW[4]), p.rect(40, 9, 16, 5, B[5])
        p.rect(47, 9, 2, 23, WD[0]), p.rect(40, 19, 16, 1, WD[0]), p.rect(38, 33, 20, 2, WD[3])
    p.rect(0, 46, W, 18, WD[2]), p.rect(0, 46, W, 1, WD[4])
    for y in range(50, H, 4):
        p.rect(0, y, W, 1, WD[1])
    return p


def table(p, x, y, w, cloth=None):
    t = Pix(W, H)
    c = cloth or WD
    t.rect(x, y, w, 3, c[3]), t.rect(x, y, w, 1, c[min(5, len(c) - 1)])
    if cloth:
        t.rect(x + 1, y + 3, w - 2, 6, cloth[2]), t.rect(x + 1, y + 8, w - 2, 1, cloth[1])
    t.rect(x + 2, y + 3, 3, 10, WD[1]), t.rect(x + w - 5, y + 3, 3, 10, WD[1])
    p.paste(outline(t.img))


def draw(p, paint):
    """Something with an ink outline of its own."""
    t = Pix(W, H)
    paint(t)
    p.paste(outline(t.img))


def crowd(p, places, seed=3):
    rnd = random.Random(seed)
    cloths = [R, B, P.FOLIAGE, TH, V, P.WATER, P.AUTUMN]
    for i, (x, y, h) in enumerate(places):
        person(p, x, y, cloths[(i + seed) % len(cloths)], skin=P.SKIN[rnd.randrange(3)], hair=P.HAIR[rnd.randrange(6)], h=h, face=1 if x < 48 else -1)


# --- tales ---------------------------------------------------------------------------------------------------------------

def foundling(empty=False):
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[1], V[1], P.BLOSSOM[1], P.AUTUMN[3]], 0, 36)
    p.rect(0, 0, 30, 64, ST[1]), p.rect(66, 0, 30, 64, ST[1])
    for y in range(4, 48, 6):
        for x in (*range((y // 6 % 2) * 5, 30, 10), *range(66 + (y // 6 % 2) * 5, 96, 10)):
            p.rect(x, y, 9, 5, ST[2]), p.rect(x, y, 9, 1, ST[3])
    # The door, a crack of light, and the steps.
    p.rect(29, 0, 38, 44, P.INK), p.rect(31, 0, 34, 44, WD[1])
    for x in range(31, 65, 6):
        p.rect(x, 0, 1, 44, WD[0]), p.rect(x + 1, 0, 1, 44, WD[2])
    p.rect(47, 0, 3, 44, P.WINDOW_LIT[1]), p.rect(48, 0, 1, 44, P.WINDOW_LIT[2]), p.rect(41, 24, 3, 3, G[3]), p.rect(53, 24, 3, 3, G[3])
    for j in range(4):
        p.rect(18 - j * 6, 44 + j * 5, 60 + j * 12, 5, ST[3]), p.rect(18 - j * 6, 44 + j * 5, 60 + j * 12, 1, ST[5]), p.rect(18 - j * 6, 48 + j * 5, 60 + j * 12, 1, ST[1])
    light(p, 48, 52, 22, {ST[3]: PL[2], ST[5]: PL[4], ST[1]: PL[1]}, 0.6)
    def basket(t):
        t.ell(48, 47, 12, 6, WD[3])
        for x in range(38, 60, 3):
            t.line(x, 45, x + 1, 52, WD[1]), t.dot(x + 1, 47, WD[5])
        t.rect(36, 43, 25, 2, WD[4]), t.ell(48, 42, 10, 4, PL[5]), t.ell(44, 40, 4, 4, P.SKIN[0][3]), t.ell(54, 43, 7, 3, B[4]), t.line(49, 41, 59, 42, B[5])
        t.dot(43, 40, P.INK), t.dot(46, 40, P.INK), t.dot(44, 42, R[3]), t.rect(43, 36, 2, 1, WD[2])
        t.line(60, 40, 66, 34, WD[4]), t.ell(67, 33, 1.6, 2, WD[4])  # the spoon
    if not empty:
        draw(p, basket)
    lantern(p, 24, 16), lantern(p, 71, 16)
    return p


def foundling_grown():
    p = Pix(W, H)
    p.paste(foundling(empty=True).img.crop((0, 0, 96, 44)))
    p.rect(0, 44, W, 20, ST[3])
    for j in range(4):
        p.rect(18 - j * 6, 44 + j * 5, 60 + j * 12, 1, ST[5]), p.rect(18 - j * 6, 48 + j * 5, 60 + j * 12, 1, ST[1])
    light(p, 48, 50, 24, {ST[3]: PL[2], ST[5]: PL[4], ST[1]: PL[1]}, 0.6)
    person(p, 48, 56, B, hair=P.HAIR[2], h=33, arm=(9, 6))
    person(p, 25, 58, V, hair=P.HAIR[5], h=27, face=1, skin=P.SKIN[1])
    draw(p, lambda t: (t.ell(70, 55, 7, 4, WD[3]), t.rect(63, 52, 15, 1, WD[5]), t.line(58, 36, 62, 30, WD[4]), t.ell(63, 29, 1.6, 2, WD[4])))
    return p


def twin_inventors():
    p = chamber()
    table(p, 28, 45, 40)
    def crank(t):
        t.ell(48, 36, 7, 7, P.METAL[3]), t.ell(48, 36, 4, 4, P.METAL[1]), t.rect(46, 26, 4, 3, P.METAL[4]), t.rect(37, 34, 4, 4, P.METAL[4]), t.rect(55, 34, 4, 4, P.METAL[4])
        t.line(48, 36, 59, 28, G[3], 2), t.rect(58, 25, 3, 5, R[3]), t.rect(42, 43, 13, 2, WD[4])
    draw(p, crank)
    person(p, 17, 59, P.FOLIAGE, h=30, hair=P.HAIR[3], arm=(10, -7)), person(p, 79, 59, P.FOLIAGE, h=30, hair=P.HAIR[4], face=-1, arm=(-11, -6))
    for x, s in ((27, 1), (69, -1)):  # words are had
        for k in range(3):
            p.line(x, 20 - k * 4, x + 4 * s, 18 - k * 5, R[4])
    p.dots([(12, 31), (13, 31), (22, 31), (84, 31), (74, 31)], G[3])
    return p


def rightful_owner():
    p = Pix(W, H, WD[0])
    for y in range(0, 44, 7):
        p.rect(0, y, W, 1, P.INK), p.rect(0, y + 1, W, 1, WD[1])
    p.rect(0, 44, W, 20, P.EARTH[1])
    # The forge glows behind.
    p.ell(84, 34, 12, 13, P.INK), p.ell(84, 35, 10, 11, F[2]), p.ell(84, 38, 7, 8, F[3]), p.ell(84, 41, 4, 5, F[5])
    light(p, 80, 48, 30, {P.EARTH[1]: P.EARTH[3], WD[0]: WD[1], WD[1]: WD[2]}, 0.7)
    def rack(t):
        t.rect(5, 10, 44, 2, WD[3])
        for i, x in enumerate((9, 18, 27, 36, 45)):
            t.rect(x, 12, 2, 14, WD[4])
            if i % 2:
                t.rect(x - 3, 24, 8, 4, P.METAL[3]), t.rect(x - 3, 24, 8, 1, P.METAL[5])
            else:
                t.poly([(x - 3, 24), (x + 4, 24), (x + 1, 32)], P.METAL[4])
            t.dot(x, 26, R[3])
    draw(p, rack)
    person(p, 58, 60, R, skin=P.SKIN[2], hair=P.HAIR[0], h=34, face=-1, arm=(-9, -5))
    person(p, 25, 60, B, hair=P.HAIR[2], h=28, arm=(5, 3))
    draw(p, lambda t: (t.rect(44, 25, 5, 4, P.METAL[4]), t.rect(46, 29, 2, 7, WD[4]), t.dot(46, 27, R[3]), t.dot(47, 27, R[3])))
    return p


def debt_repaid():
    p = square(4)
    p.rect(66, 8, 30, 42, ST[2])
    for y in range(13, 50, 5):
        p.rect(66, y, 30, 1, ST[1])
    p.rect(66, 8, 30, 1, ST[4]), p.ell(82, 32, 10, 12, P.INK), p.rect(72, 32, 21, 18, P.INK), p.rect(74, 33, 17, 17, P.MEADOW[4]), p.ell(82, 33, 8, 9, B[4]), p.rect(74, 40, 17, 10, GR[3])
    person(p, 69, 57, R, h=23, face=-1, arm=(-8, 2)), person(p, 50, 59, B, skin=P.SKIN[1], hair=P.HAIR[0], h=24, face=-1), person(p, 38, 60, TH, h=17, face=-1)
    def sacks(t):
        for x, y in ((8, 54), (18, 55), (13, 47), (27, 57), (56, 45)):
            t.ell(x, y, 5, 5, TH[3]), t.ell(x - 1, y - 1, 3, 3, TH[4]), t.rect(x - 1, y - 7, 3, 3, TH[2]), t.dot(x, y - 5, R[2])
    draw(p, sacks)
    return p


def wedding_oak():
    p = meadow(3, [V[1], P.BLOSSOM[1], P.BLOSSOM[3], P.AUTUMN[5]], far=P.PINE)
    p.rect(44, 14, 9, 38, WD[1]), p.rect(44, 14, 3, 38, WD[2]), p.poly([(44, 46), (38, 53), (59, 53), (53, 46)], WD[1])
    rnd = random.Random(5)
    for i in range(46):
        a, d = i * 2.4, math.sqrt(i / 46)
        x, y, r = 48 + 34 * d * math.cos(a), 11 + 12 * d * math.sin(a), rnd.randint(4, 6)
        p.ell(x, y, r, r * 0.8, P.FOLIAGE[1]), p.ell(x - 1, y - 1, r * 0.6, r * 0.4, P.FOLIAGE[3 if y < 10 else 2])
    for x, y in ((20, 24), (30, 27), (62, 27), (73, 24), (81, 18), (12, 18)):
        p.rect(x, y - 5, 1, 5, P.INK), lantern(p, x, y)
    light(p, 48, 56, 24, {GR[2]: GR[4], GR[3]: GR[5], GR[4]: GR[5]}, 0.35)
    person(p, 41, 58, PL, hair=P.HAIR[3], h=24, arm=(6, 1)), person(p, 54, 58, B, skin=P.SKIN[1], hair=P.HAIR[0], h=25, face=-1, arm=(-6, 1))
    p.dots([(38, 33), (39, 32), (41, 32), (43, 33)], P.BLOSSOM[4])
    crowd(p, [(12, 60, 20), (24, 61, 18), (72, 61, 19), (85, 60, 21)], 2)
    return p


def same_rope():
    from ui_scenes import bandit_toll

    p = bandit_toll()
    # The price has gone up, and somebody has had a sign made.
    def notice(t):
        t.rect(6, 38, 2, 22, WD[3]), t.rect(-2, 28, 24, 13, WD[4]), t.rect(0, 28, 22, 1, WD[5]), t.rect(0, 40, 22, 1, WD[2])
        for x in (4, 11):
            t.ell(x + 1, 34, 2.6, 2.6, G[3]), t.dot(x, 33, G[5])
        t.line(16, 34, 20, 34, P.INK), t.line(18, 32, 18, 36, P.INK)
    draw(p, notice)
    person(p, 47, 60, P.ROOF_RED, h=27, hair=P.HAIR[4], face=-1, arm=(-9, -8))
    p.rect(45, 38, 4, 3, R[2])
    return p


def bear_in_market():
    p = square(6)
    def stall(t):
        t.rect(60, 34, 2, 24, WD[2]), t.rect(90, 34, 2, 24, WD[2]), t.rect(59, 46, 34, 4, WD[4]), t.rect(59, 50, 34, 8, WD[2])
        for i in range(5):
            t.poly([(57 + i * 8, 34), (65 + i * 8, 34), (63 + i * 7, 26), (57 + i * 7, 26)], G[3] if i % 2 else PL[5])
        for x in (64, 71, 78, 85):
            t.rect(x, 41, 5, 5, G[3]), t.rect(x, 41, 5, 1, PL[4]), t.dot(x + 1, 43, G[5])
    draw(p, stall)
    b = [WD[0], WD[1], WD[2], WD[3]]
    def bear(t):
        t.ell(42, 48, 12, 12, b[2]), t.ell(39, 45, 8, 9, b[3]), t.ell(42, 51, 6, 7, b[3]), t.ell(45, 31, 8, 7, b[2]), t.ell(39, 25, 2.4, 2.4, b[2]), t.ell(51, 25, 2.4, 2.4, b[2])
        t.ell(47, 34, 4, 3, WD[4]), t.rect(47, 32, 3, 2, P.INK), t.dot(42, 30, P.INK), t.dot(49, 29, P.INK), t.rect(46, 36, 3, 1, P.INK)
        t.ell(35, 60, 5, 3, b[1]), t.ell(50, 60, 5, 3, b[1]), t.line(50, 42, 57, 41, b[2], 4), t.rect(56, 37, 5, 6, G[3]), t.rect(56, 37, 5, 1, PL[4]), t.dot(57, 40, G[5])
    draw(p, bear)
    p.dots([(47, 38), (48, 39), (47, 41)], G[4])
    person(p, 10, 58, R, h=22, arm=(5, -8)), person(p, 21, 55, P.FOLIAGE, h=19, hair=P.HAIR[4], skin=P.SKIN[1])
    return p


def long_tailed_star():
    p = Pix(W, H)
    bands(p, [P.INK, P.DEEP[0], P.DEEP[1], V[0], V[1]], 0, 46)
    rnd = random.Random(8)
    for _ in range(50):
        p.dot(rnd.randrange(W), rnd.randrange(38), rnd.choice([P.SNOW[2], P.SNOW[4], V[3]]))
    for i in range(46):  # the tail
        t = i / 46
        for k in range(-int(1 + 6 * t), int(2 + 6 * t)):
            if (i + k) % (1 + int(t * 4)) == 0:
                p.dot(30 + i, round(24 - i * 0.42 + k * 0.6), [PL[5], G[5], P.WATER[5], P.WATER[4], V[3], V[2]][min(5, int(t * 6))])
    p.ell(29, 25, 4, 4, G[5]), p.ell(29, 25, 2.4, 2.4, PL[5])
    hill(p, 47, 3, 14, 1, P.DEEP[0], P.DEEP[2])
    for x, w, r in ((4, 14, P.ROOF_RED), (66, 13, B), (82, 13, TH)):
        cottage(p, x, 52, w, 7, r)
    p.rect(0, 53, W, 11, P.INK_SOFT)
    crowd(p, [(27, 60, 18), (36, 61, 17), (60, 61, 17)], 1)
    person(p, 47, 61, V, hair=P.HAIR[5], h=24, face=-1, arm=(-8, -9))
    draw(p, lambda t: (t.line(33, 34, 43, 40, G[2], 2), t.line(33, 34, 36, 35, G[4], 2)))
    return p


def sit_down():
    p = Pix(W, H)
    bands(p, [B[4], B[5], PL[4]], 0, 24)
    for j, (y, c) in enumerate(((14, ST[4]), (24, ST[3]), (34, ST[2]))):  # terraces of a quarry
        for x in range(W):
            top = y + round(2 * math.sin(x / 7 + j * 2)) + (4 if (x // 9 + j) % 3 == 0 else 0)
            p.rect(x, top, 1, H - top, c), p.dot(x, top, ST[5]), p.dot(x, top + 4 + x % 3, ST[max(0, 3 - j)])
    p.rect(0, 48, W, 16, P.EARTH[3])
    rnd = random.Random(9)
    for _ in range(26):
        p.rect(rnd.randrange(W), rnd.randrange(49, H), rnd.randint(1, 3), 1, ST[rnd.randint(2, 4)])
    def sitters(t):
        for x, c, s, h in ((16, R, 0, 2), (34, B, 1, 0), (52, P.FOLIAGE, 0, 4)):
            t.rect(x - 5, 51, 12, 7, ST[3]), t.rect(x - 5, 51, 12, 1, ST[5])
            t.rect(x - 3, 41, 8, 10, c[2]), t.rect(x - 3, 41, 1, 10, c[3]), t.rect(x - 2, 34, 6, 7, P.SKIN[s][2]), t.rect(x - 2, 33, 6, 2, P.HAIR[h])
            t.rect(x + 3, 50, 6, 3, WD[1]), t.rect(x + 7, 52, 3, 7, WD[1]), t.dot(x + 2, 37, P.INK), t.line(x - 2, 44, x + 6, 45, c[3], 2)
    draw(p, sitters)
    draw(p, lambda t: (t.line(66, 61, 74, 44, WD[4], 2), t.poly([(66, 45), (74, 42), (82, 46), (74, 44)], P.METAL[4]), t.rect(61, 39, 9, 11, PL[5]), t.rect(63, 41, 5, 1, P.INK), t.rect(63, 43, 4, 1, P.INK), t.rect(63, 45, 5, 1, P.INK)))
    person(p, 86, 61, V, hair=P.HAIR[5], h=30, face=-1)
    return p


def frost_fair():
    p = winter(3)
    s = P.SNOW
    p.rect(0, 48, W, 16, P.WATER[5])
    for x, y, n in ((4, 52, 16), (40, 50, 22), (66, 57, 20), (18, 60, 24), (74, 51, 12)):
        p.rect(x, y, n, 1, s[5]), p.rect(x + 3, y + 1, n - 8, 1, P.WATER[4])
    def tent(t):
        for x, c in ((5, R), (68, B)):
            for i in range(6):
                t.poly([(x + i * 4, 46), (x + 4 + i * 4, 46), (x + 12, 30)], c[3] if i % 2 else PL[5])
            t.rect(x + 1, 46, 22, 7, c[2]), t.rect(x + 9, 46, 6, 7, P.INK_SOFT), t.rect(x + 12, 26, 1, 5, WD[2]), t.rect(x + 13, 26, 4, 2, G[3])
    draw(p, tent)
    flame(p, 47, 55, 9, 4), p.rect(42, 55, 11, 2, WD[1])
    person(p, 37, 58, P.FOLIAGE, h=20, arm=(6, 2)), person(p, 58, 59, R, h=19, face=-1, hair=P.HAIR[3], arm=(-6, 0))
    # A skater, mid-regret.
    draw(p, lambda t: (t.line(20, 50, 28, 57, B[3], 4), t.line(28, 57, 34, 52, WD[1], 2), t.line(27, 57, 31, 62, WD[1], 2), t.ell(18, 48, 2.6, 2.6, P.SKIN[0][3]), t.rect(15, 45, 6, 2, R[3]), t.line(22, 52, 17, 57, B[4], 2)))
    snowfall(p, 4, 40)
    return p


def low_wells():
    p = meadow(5, [G[5], G[4], P.AUTUMN[5], P.SAVANNA[5]], P.SAVANNA, P.SAND, flowers=False)
    p.ell(16, 11, 7, 7, G[5]), p.ell(16, 11, 5, 5, PL[5])
    rnd = random.Random(2)
    for _ in range(12):  # cracked ground
        x, y = rnd.randrange(W), rnd.randrange(52, H)
        p.line(x, y, x + 5, y + 1, P.SAVANNA[1]), p.line(x + 5, y + 1, x + 7, y - 1, P.SAVANNA[1])
    def well(t):
        t.ell(56, 50, 14, 5, ST[4]), t.rect(42, 50, 29, 10, ST[3]), t.ell(56, 60, 14, 3, ST[2]), t.ell(56, 50, 11, 3, P.INK)
        for x in range(43, 70, 6):
            t.rect(x, 53 + x % 2 * 3, 4, 1, ST[1])
        t.rect(42, 24, 3, 26, WD[3]), t.rect(68, 24, 3, 26, WD[2]), t.rect(42, 28, 29, 2, WD[4])
        for j in range(8):
            t.rect(56 - 5 - j * 2, 14 + j, 11 + j * 4, 1, P.ROOF_RED[2 + j % 2])
        t.line(56, 30, 56, 38, TH[3]), t.rect(52, 38, 9, 7, WD[3]), t.rect(52, 40, 9, 1, P.METAL[3])
    draw(p, well)
    p.dots([(56, 47), (56, 49)], P.WATER[5])
    person(p, 28, 60, B, h=25, hair=P.HAIR[1], arm=(8, -2)), person(p, 84, 60, TH, h=22, face=-1, skin=P.SKIN[2], hair=P.HAIR[0])
    draw(p, lambda t: (t.rect(15, 54, 8, 7, WD[3]), t.rect(15, 54, 8, 1, WD[5])))
    return p


def goat(t, x, y, c=PL):
    """Facing east, hooves on y."""
    t.ell(x, y - 9, 8, 5, c[4]), t.ell(x - 2, y - 11, 5, 2.4, c[5])
    for dx in (-6, -3, 4, 6):
        t.rect(x + dx, y - 5, 2, 5, c[3]), t.rect(x + dx, y - 1, 2, 1, P.INK)
    t.rect(x + 5, y - 17, 4, 8, c[4]), t.ell(x + 9, y - 17, 4, 3, c[4]), t.dot(x + 10, y - 18, P.INK), t.rect(x + 12, y - 16, 2, 2, c[2]), t.rect(x + 9, y - 13, 2, 4, c[5])
    t.line(x + 6, y - 20, x + 3, y - 25, P.STONE[2], 2), t.rect(x + 4, y - 18, 3, 1, c[3]), t.line(x - 8, y - 11, x - 10, y - 14, c[5])


def goat_border():
    p = meadow(2)
    # Two boundary stones and a rope between them, chewed through.
    draw(p, lambda t: [(t.rect(x, 38, 7, 20, ST[3]), t.rect(x, 38, 2, 20, ST[4]), t.rect(x, 37, 7, 2, ST[5]), t.rect(x + 2, 43, 3, 5, c)) for x, c in ((18, R[3]), (74, B[4]))])
    p.line(25, 43, 32, 50, TH[4]), p.line(74, 43, 67, 50, TH[4])
    draw(p, lambda t: goat(t, 47, 58))
    p.rect(61, 42, 4, 3, WD[4]), p.rect(64, 43, 3, 1, WD[5])
    person(p, 8, 60, R, h=24, arm=(6, -5)), person(p, 88, 60, B, h=25, face=-1, hair=P.HAIR[5], arm=(-7, -6))
    draw(p, lambda t: (t.rect(78, 32, 6, 5, PL[5]), t.rect(79, 34, 4, 1, P.INK)))
    return p


def gift_that_eats():
    p = square(7)
    e = [ST[1], ST[2], ST[3], ST[4]]
    def elephant(t):
        t.ell(56, 34, 21, 17, e[2]), t.ell(52, 30, 15, 11, e[3])
        for x in (40, 49, 63, 71):
            t.rect(x, 44, 7, 16, e[1 if x in (49, 63) else 2]), t.rect(x, 59, 7, 1, PL[4])
        t.ell(31, 28, 12, 12, e[2]), t.ell(29, 25, 7, 7, e[3]), t.ell(40, 28, 7, 10, e[1]), t.ell(41, 28, 5, 8, P.BLOSSOM[2])
        t.line(22, 32, 16, 46, e[2], 6), t.line(16, 46, 20, 54, e[2], 5), t.rect(18, 52, 6, 4, e[3])
        t.line(25, 39, 18, 41, PL[5], 2), t.dot(26, 25, P.INK), t.rect(25, 23, 4, 1, e[0])
        # Somebody's idea of tasteful.
        t.rect(45, 17, 24, 13, R[2]), t.rect(45, 28, 24, 2, G[3]), t.rect(45, 17, 24, 1, G[4]), t.rect(20, 14, 20, 3, G[3]), t.ell(30, 13, 3, 3, R[3]), t.dot(30, 12, G[5])
        for x in range(46, 69, 4):
            t.rect(x, 30, 1, 3, G[4])
        t.line(77, 30, 81, 42, e[1], 2)
    draw(p, elephant)
    draw(p, lambda t: (t.rect(4, 50, 14, 10, TH[3]), t.rect(4, 50, 14, 1, TH[5]), t.rect(8, 50, 1, 10, WD[1]), t.rect(14, 50, 1, 10, WD[1])))
    person(p, 87, 61, V, h=22, face=-1, hair=P.HAIR[5], arm=(-6, -7))
    return p


def prisoner():
    p = meadow(6, [P.BLOSSOM[2], P.BLOSSOM[4], P.AUTUMN[5], P.MEADOW[5]])
    def cart(t):
        t.rect(26, 40, 46, 9, WD[3]), t.rect(26, 40, 46, 1, WD[5]), t.rect(26, 44, 46, 1, WD[1])
        t.ell(49, 37, 23, 9, TH[3]), t.ell(45, 34, 16, 6, TH[4])
        for x, y in ((30, 36), (38, 31), (52, 30), (61, 34), (66, 38), (44, 38)):
            t.line(x, y, x + 4, y - 2, TH[5]), t.line(x + 2, y + 2, x + 5, y + 3, TH[2])
        for x in (34, 64):
            t.ell(x, 52, 8, 8, WD[2]), t.ell(x, 52, 5.4, 5.4, GR[2]), t.rect(x - 7, 52, 15, 1, WD[3]), t.rect(x, 45, 1, 15, WD[3]), t.ell(x, 52, 1.6, 1.6, WD[4])
        t.line(72, 43, 90, 50, WD[3], 2)
        # Boots at one end, a helmet over the other.
        t.line(56, 32, 68, 34, B[2], 4), t.rect(67, 31, 4, 6, WD[0]), t.rect(41, 27, 15, 7, B[3]), t.rect(41, 27, 15, 1, B[4]), t.ell(36, 28, 5, 4.4, P.METAL[3]), t.ell(35, 26, 3, 2.4, P.METAL[5]), t.rect(33, 31, 7, 2, P.SKIN[0][2])
    draw(p, cart)
    for x, y in ((26, 20), (30, 15), (35, 10)):  # snoring
        p.rect(x, y, 4, 1, PL[5]), p.line(x + 3, y + 1, x, y + 3, PL[5]), p.rect(x, y + 4, 4, 1, PL[5])
    person(p, 13, 60, R, h=26, skin=P.SKIN[1], arm=(8, -2)), person(p, 85, 60, R, h=25, face=-1, hair=P.HAIR[3])
    draw(p, lambda t: (t.line(22, 26, 22, 60, WD[3]), t.poly([(20, 26), (22, 20), (25, 26)], P.METAL[4]), t.line(78, 28, 78, 60, WD[3]), t.poly([(76, 28), (78, 22), (81, 28)], P.METAL[4])))
    return p


def long_list():
    p = square(8, [ST[1], ST[2], ST[3], PL[2]])
    def board(t):
        t.rect(38, 12, 24, 34, WD[2]), t.rect(38, 12, 24, 1, WD[4]), t.rect(40, 14, 20, 29, PL[4]), t.rect(40, 14, 20, 1, PL[5])
        t.rect(39, 46, 3, 12, WD[1]), t.rect(58, 46, 3, 12, WD[1]), t.rect(47, 9, 6, 4, P.INK), t.rect(49, 7, 2, 3, P.INK)
        for j in range(12):
            t.rect(42, 17 + j * 2, 7 - j % 3, 1, ST[1]), t.rect(52, 17 + j * 2, 5 + (j * 5) % 3 - 1, 1, ST[1])
    draw(p, board)
    for x, y in ((40, 60), (48, 61), (57, 60)):
        p.rect(x, y, 3, 2, PL[5]), p.dot(x + 1, y - 1, F[4]), p.dot(x + 1, y - 2, F[5])
    dark = [P.INK, P.INK_SOFT, ST[0], ST[1]]
    for x, y, h, f in ((9, 58, 23, 1), (20, 60, 20, 1), (29, 58, 24, 1), (70, 59, 23, -1), (80, 60, 15, -1), (89, 58, 24, -1)):
        person(p, x, y, dark, h=h, face=f, hood=x % 2 == 0, skin=P.SKIN[x % 3], hair=P.HAIR[x % 5])
    rnd = random.Random(3)
    for _ in range(40):
        x, y = rnd.randrange(W), rnd.randrange(H - 4)
        p.line(x, y, x - 1, y + 3, ST[4])
    return p


def two_chairs():
    p = chamber(B, 2)
    def chairs(t):
        for x, c in ((8, R), (68, P.FOLIAGE)):
            t.rect(x, 18, 20, 30, WD[2]), t.rect(x + 2, 20, 16, 22, c[2]), t.rect(x + 2, 20, 1, 22, c[3]), t.rect(x, 16, 3, 3, G[4]), t.rect(x + 17, 16, 3, 3, G[4])
            t.rect(x - 1, 42, 22, 7, c[1]), t.rect(x - 1, 42, 22, 1, c[3]), t.rect(x, 49, 3, 10, WD[1]), t.rect(x + 17, 49, 3, 10, WD[1])
    draw(p, chairs)
    # Backs turned, arms folded.
    person(p, 27, 60, R, h=32, face=-1, hair=P.HAIR[5]), person(p, 68, 60, P.FOLIAGE, h=32, face=1, skin=P.SKIN[1], hair=P.HAIR[0])
    draw(p, lambda t: (t.rect(22, 41, 9, 3, R[3]), t.rect(65, 41, 9, 3, P.FOLIAGE[4])))
    draw(p, lambda t: (t.rect(43, 50, 12, 8, PL[4]), t.line(43, 50, 49, 54, PL[2]), t.line(54, 50, 49, 54, PL[2]), t.rect(48, 53, 2, 2, R[3])))
    return p


def missing_silver():
    p = chamber(WD, 4)
    table(p, 18, 44, 60, P.PINE)
    def things(t):
        t.poly([(22, 42), (36, 39), (49, 42), (36, 45)], PL[4]), t.line(36, 39, 36, 44, PL[2])
        for x in range(25, 34, 2):
            t.dot(x, 42, ST[1]), t.dot(x + 14, 42, ST[1])
        for x, n in ((54, 3), (60, 1), (70, 5)):
            for j in range(n):
                t.rect(x, 43 - j * 2, 5, 1, P.METAL[5]), t.rect(x, 44 - j * 2, 5, 1, P.METAL[3])
    draw(p, things)
    c = P.AUTUMN
    def cat(t):
        t.ell(66, 34, 6, 7, c[3]), t.ell(66, 26, 5, 4, c[3]), t.poly([(61, 24), (62, 18), (65, 22)], c[3]), t.poly([(67, 22), (70, 18), (71, 24)], c[3]), t.line(72, 38, 79, 32, c[3], 2)
        t.dot(64, 26, P.INK), t.dot(68, 26, P.INK), t.dot(66, 28, P.BLOSSOM[3])
        for y in (31, 34, 37):
            t.rect(63, y, 3, 1, c[2])
        t.rect(61, 40, 3, 2, PL[5]), t.rect(67, 40, 3, 2, PL[5])
    draw(p, cat)
    person(p, 12, 61, V, h=33, hair=P.HAIR[1], arm=(9, -4))
    p.dots([(74, 36), (76, 38), (78, 41), (82, 60), (86, 58)], P.METAL[5])
    lantern(p, 88, 14), p.rect(88, 4, 1, 9, P.INK)
    return p


def millers_thumb():
    p = Pix(W, H, PL[2])
    for x in range(0, W, 11):
        p.rect(x, 0, 2, 46, WD[1])
    p.rect(0, 0, W, 3, WD[0]), p.rect(0, 46, W, 18, WD[2])
    for y in range(49, H, 4):
        p.rect(0, y, W, 1, WD[1])
    draw(p, lambda t: (t.ell(82, 30, 13, 13, ST[4]), t.ell(82, 30, 10, 10, ST[3]), t.ell(82, 30, 2.4, 2.4, WD[1]), [t.line(82, 30, 82 + round(10 * math.cos(a)), 30 + round(10 * math.sin(a)), ST[2]) for a in (0.3, 1.3, 2.4, 3.4, 4.5, 5.5)]))
    table(p, 20, 48, 44)
    def scales(t):
        t.rect(41, 22, 2, 25, G[2]), t.rect(37, 46, 10, 2, G[3]), t.line(26, 21, 58, 27, G[4], 2), t.ell(42, 22, 1.6, 1.6, G[5])
        t.line(27, 22, 23, 33, G[1]), t.line(27, 22, 31, 33, G[1]), t.rect(21, 33, 12, 2, G[3]), t.rect(24, 28, 6, 5, PL[5])
        t.line(57, 27, 53, 39, G[1]), t.line(57, 27, 61, 39, G[1]), t.rect(51, 39, 12, 2, G[3]), t.rect(53, 33, 6, 6, TH[4])
    draw(p, scales)
    person(p, 73, 61, PL, h=35, face=-1, hair=P.HAIR[2], arm=(-9, 7))
    draw(p, lambda t: (t.ell(63, 37, 3, 2, P.SKIN[0][3]), t.rect(59, 37, 4, 2, P.SKIN[0][3])))
    person(p, 10, 61, B, h=26, hair=P.HAIR[4])
    draw(p, lambda t: [(t.ell(x, 57, 5, 5, TH[4]), t.rect(x - 1, 50, 3, 3, TH[2])) for x in (28, 38)])
    return p


def singing_well():
    p = square(9, night=True)
    p.ell(78, 10, 6, 6, PL[5]), p.ell(80, 9, 4, 4, PL[4])
    light(p, 47, 54, 20, {P.EARTH[3]: P.WATER[3], P.EARTH[4]: P.WATER[4], P.EARTH[2]: P.WATER[2]}, 0.45)
    def well(t):
        t.ell(47, 46, 12, 4, ST[4]), t.rect(35, 46, 25, 10, ST[3]), t.ell(47, 56, 12, 3, ST[2]), t.ell(47, 46, 9, 2.4, P.WATER[5])
        for x in range(36, 58, 6):
            t.rect(x, 49 + x % 4, 4, 1, ST[1])
        t.rect(35, 24, 2, 22, WD[2]), t.rect(58, 24, 2, 22, WD[2])
        for j in range(7):
            t.rect(47 - 5 - j * 2, 17 + j, 11 + j * 4, 1, B[1 + j % 2])
    draw(p, well)
    for x, y, c in ((40, 40, P.WATER[5]), (50, 34, G[4]), (28, 25, P.WATER[5]), (66, 28, G[4]), (60, 12, P.WATER[5]), (33, 10, G[4])):
        p.rect(x, y, 3, 2, c), p.rect(x + 2, y - 5, 1, 6, c), p.rect(x + 3, y - 5, 1, 2, c)
    person(p, 17, 60, R, h=20, hair=P.HAIR[3]), person(p, 77, 60, PL, h=23, face=-1, hair=P.HAIR[5], arm=(-5, -6))
    draw(p, lambda t: (t.rect(9, 50, 5, 1, WD[4]), t.rect(9, 51, 1, 8, WD[3]), t.rect(13, 51, 1, 8, WD[3]), t.rect(9, 42, 1, 8, WD[3])))
    return p


def wolf(t, x, y, f=1):
    c = [ST[0], ST[1], ST[2], ST[3]]
    t.ell(x, y - 8, 9, 4, c[2]), t.ell(x + 2 * f, y - 10, 6, 2, c[3])
    for dx in (-7, -4, 4, 6):
        t.rect(x + dx, y - 6, 2, 6, c[1])
    t.ell(x + 9 * f, y - 12, 4, 3, c[2]), t.rect(min(x + 11 * f, x + 14 * f), y - 12, 4, 2, c[1]), t.poly([(x + 6 * f, y - 14), (x + 7 * f, y - 19), (x + 10 * f, y - 14)], c[2])
    t.dot(x + 10 * f, y - 13, G[5]), t.line(x - 9 * f, y - 9, x - 14 * f, y - 5, c[2], 2)


def wolves():
    p = winter(7, dusk=True)
    rnd = random.Random(12)
    for x in (2, 11, 19, 78, 87, 94):
        pine(p, x, 50, rnd.randint(24, 34), P.INK, P.PINE[0])
    for x, y in ((8, 38), (24, 42), (72, 40), (88, 37), (35, 41), (81, 45)):  # more every night
        p.dot(x, y, G[5]), p.dot(x + 3, y, G[5])
    draw(p, lambda t: (wolf(t, 26, 60), wolf(t, 74, 57, -1)))
    def gate(t):
        for x in range(40, 60, 4):
            t.rect(x, 38, 3, 20, WD[2]), t.rect(x, 38, 1, 20, WD[3]), t.dot(x + 1, 36, WD[3]), t.dot(x + 1, 37, WD[3])
        t.rect(39, 44, 22, 2, WD[1])
    draw(p, gate)
    p.rect(49, 24, 1, 13, WD[1]), lantern(p, 49, 24), light(p, 49, 58, 13, {P.SNOW[3]: P.WINDOW_LIT[2], P.SNOW[2]: P.WINDOW_LIT[1], P.SNOW[5]: PL[5]}, 0.5)
    snowfall(p, 9, 35)
    return p


def pamphlets():
    p = square(10)
    def press(t):
        t.rect(8, 16, 4, 42, WD[2]), t.rect(34, 16, 4, 42, WD[2]), t.rect(6, 14, 34, 4, WD[4]), t.rect(8, 46, 30, 4, WD[4]), t.rect(21, 18, 4, 14, P.METAL[3]), t.rect(13, 32, 20, 4, P.METAL[2])
        t.rect(14, 43, 18, 3, PL[5]), t.line(24, 24, 44, 20, P.METAL[4], 2)
    draw(p, press)
    rnd = random.Random(4)
    for x, y in ((50, 12), (62, 22), (74, 9), (86, 18), (56, 33), (80, 31), (46, 47), (90, 40)):
        s = rnd.choice([-1, 1])
        draw(p, lambda t, x=x, y=y, s=s: (t.poly([(x, y), (x + 6, y + s), (x + 6, y + 7 + s), (x, y + 7)], PL[5]), t.rect(x + 1, y + 2, 3, 2, V[2]), t.rect(x + 1, y + 5, 4, 1, ST[2])))
    person(p, 49, 60, B, h=24, hair=P.HAIR[4], arm=(-6, -6)), person(p, 67, 60, R, h=25, face=-1, skin=P.SKIN[1], hair=P.HAIR[0])
    person(p, 84, 61, V, h=26, face=-1, hair=P.HAIR[5])
    draw(p, lambda t: (t.rect(77, 33, 15, 2, V[1]), t.rect(80, 26, 9, 7, V[2]), t.rect(80, 31, 9, 1, G[3]), t.line(88, 27, 93, 20, PL[5], 2)))  # the hat
    return p


def painters_bill():
    p = chamber(P.PINE, 3, windowed=False)
    def picture(t):
        t.rect(28, 5, 34, 38, G[2]), t.rect(28, 5, 34, 1, G[4]), t.rect(28, 5, 1, 38, G[4]), t.rect(31, 8, 28, 32, B[1]), t.ell(45, 22, 9, 10, P.SKIN[0][2]), t.ell(42, 20, 5, 7, P.SKIN[0][3])
        t.rect(33, 33, 24, 7, R[2]), t.rect(41, 31, 9, 4, PL[5]), t.poly([(35, 14), (38, 9), (42, 12), (45, 8), (49, 12), (53, 9), (55, 14)], G[4]), t.rect(35, 14, 21, 2, G[3])
        t.dot(41, 20, P.INK), t.dot(50, 20, P.INK), t.rect(39, 18, 4, 1, WD[1]), t.rect(48, 18, 4, 1, WD[1]), t.rect(42, 29, 7, 1, R[1])
        t.ell(46, 24, 3.4, 3.4, P.SKIN[0][1]), t.ell(45, 23, 2.4, 2.4, R[4]), t.poly([(44, 18), (47, 18), (49, 26), (43, 26)], P.SKIN[0][2])  # the nose
    draw(p, picture)
    person(p, 76, 60, V, h=31, face=-1, hair=P.HAIR[0], arm=(-9, -6))
    draw(p, lambda t: (t.rect(70, 27, 12, 3, R[2]), t.ell(74, 27, 5, 2, R[3]), t.poly([(60, 38), (69, 36), (69, 56), (62, 58)], PL[5]), [t.rect(62, 41 + j * 3, 5, 1, ST[1]) for j in range(4)], t.rect(62, 53, 5, 2, R[3])))
    person(p, 15, 60, B, h=30, hair=P.HAIR[2], arm=(5, -11))
    draw(p, lambda t: (t.poly([(11, 30), (13, 25), (15, 28), (17, 25), (19, 30)], G[4])))
    return p


# --- festivals -------------------------------------------------------------------------------------------------------------

def dancers(p, places):
    for i, (x, y, f) in enumerate(places):
        person(p, x, y, [R, B, TH, V, P.FOLIAGE][i % 5], h=21, face=f, skin=P.SKIN[i % 3], hair=P.HAIR[(i * 2 + 1) % 5], arm=(7 * f, -5))


def blossom_fair():
    p = meadow(8, [B[4], B[5], P.BLOSSOM[5], P.BLOSSOM[4]])
    c = P.BLOSSOM
    rnd = random.Random(7)
    for x0, y0 in ((13, 52), (82, 51)):
        p.line(x0, y0, x0 + 1, 26, WD[1], 4), p.line(x0 - 1, y0, x0, 26, WD[2])
        for i in range(24):
            a, d = i * 2.4, math.sqrt(i / 24)
            x, y, r = x0 + 18 * d * math.cos(a), 17 + 12 * d * math.sin(a), rnd.randint(3, 5)
            p.ell(x, y, r, r * 0.8, c[2 if y > 20 else 3]), p.ell(x - 1, y - 1, r * 0.6, r * 0.4, c[4 if y > 16 else 5])
    # The pole and its ribbons.
    draw(p, lambda t: (t.rect(47, 8, 2, 48, WD[4]), t.ell(48, 8, 5, 2.4, P.FOLIAGE[3]), t.dot(45, 8, R[4]), t.dot(50, 8, G[4])))
    for x1, col in ((26, R[3]), (36, G[4]), (60, B[3]), (70, V[3])):
        for i in range(30):
            t = i / 29
            p.dot(round(48 + (x1 - 48) * t), round(10 + 30 * t + 5 * math.sin(t * 3.1)), col)
    dancers(p, [(29, 59, -1), (39, 61, 1), (58, 61, -1), (68, 59, 1)])
    for _ in range(44):
        p.dot(rnd.randrange(W), rnd.randrange(24, H), c[rnd.randint(3, 5)])
    return p


def midsummer_fires():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[1], V[1], P.BLOSSOM[1], P.AUTUMN[2], P.AUTUMN[4]], 0, 40)
    rnd = random.Random(3)
    for _ in range(26):
        p.dot(rnd.randrange(W), rnd.randrange(22), PL[5])
    hill(p, 34, 5, 11, 0, P.DEEP[1], P.DEEP[3]), hill(p, 42, 3, 13, 2, P.PINE[0], P.PINE[1])
    for x, y in ((6, 33), (24, 30), (70, 29), (90, 35)):  # one on every hill
        flame(p, x, y, 6, 2), p.dot(x, y - 8, F[4])
    p.rect(0, 50, W, 14, P.PINE[1])
    light(p, 48, 56, 40, {P.PINE[1]: P.FOLIAGE[1], P.PINE[0]: P.PINE[1]}, 0.5), light(p, 48, 56, 26, {P.FOLIAGE[1]: P.AUTUMN[1]}, 0.4), light(p, 48, 56, 16, {P.AUTUMN[1]: P.AUTUMN[2]}, 0.4)
    draw(p, lambda t: [t.line(48 - k * 3, 58, 48 + k * 3, 48, WD[2 + k % 2], 2) for k in (-3, -2, -1, 1, 2, 3)])
    for dx, n in ((-5, 18), (0, 32), (5, 22), (2, 27)):
        flame(p, 48 + dx, 56, n, 5)
    for _ in range(30):
        p.dot(rnd.randrange(30, 68), rnd.randrange(8, 34), F[rnd.randint(3, 5)])
    dancers(p, [(17, 60, 1), (29, 62, -1), (67, 62, 1), (80, 60, -1)])
    return p


def harvest_home():
    p = square(11, [V[1], P.BLOSSOM[2], P.AUTUMN[4], P.AUTUMN[5]])
    # Lanterns overhead, one long table below, the scarecrow at its head.
    for x in range(W):
        t = (x % 32) / 32
        y = round(5 + 24 * t * (1 - t))
        p.dot(x, y, P.INK)
        if x % 8 == 4:
            p.rect(x - 1, y + 1, 3, 4, [R[3], G[4], P.AUTUMN[3], P.FOLIAGE[4]][x // 8 % 4]), p.dot(x - 1, y + 2, PL[5])
    crowd(p, [(20, 52, 20), (33, 52, 19), (46, 52, 21), (59, 52, 18), (72, 52, 20)], 4)
    def scarecrow(t):
        t.rect(87, 24, 3, 34, WD[3]), t.rect(78, 32, 18, 2, WD[4]), t.poly([(81, 32), (95, 32), (94, 46), (83, 46)], P.ROOF_RED[2]), t.ell(88, 25, 4, 5, TH[4]), t.dot(86, 24, P.INK), t.dot(90, 24, P.INK), t.rect(86, 27, 5, 1, WD[1])
        t.poly([(83, 20), (85, 15), (87, 18), (88, 14), (90, 18), (92, 15), (93, 20)], G[4])
        for x in (77, 79, 94):
            t.line(x, 34, x, 38, TH[4])
    draw(p, scarecrow)
    table(p, 3, 50, 78, PL)
    def food(t):
        t.ell(14, 47, 5, 4, P.AUTUMN[3]), t.rect(13, 42, 2, 2, P.FOLIAGE[2]), t.ell(30, 48, 5, 2.4, WD[4]), t.ell(30, 46, 3, 2, P.AUTUMN[2]), t.rect(41, 43, 4, 7, G[3]), t.rect(41, 43, 4, 1, PL[5])
        t.ell(54, 48, 5, 2, TH[3]), t.rect(51, 47, 6, 1, TH[5]), t.ell(68, 47, 4, 3, P.FOLIAGE[4]), t.ell(63, 48, 2, 2, R[3])
    draw(p, food)
    return p


def winter_lights():
    p = winter(5, dusk=True)
    s = P.SNOW
    for x, w, h, r in ((-2, 24, 17, B), (24, 18, 13, P.ROOF_RED), (57, 17, 14, P.PINE), (75, 24, 18, B)):
        cottage(p, x, 50, w, h, r, windows=3)
        rh = max(4, w // 3)
        for j in range(rh - 1):
            p.rect(x - 1 + rh - 1 - j, 50 - h - rh + j, w + 2 - 2 * (rh - 1 - j), 1, s[4 if j % 2 else 5])
        for i, wx in enumerate(range(x + 3, x + w - 3, 5)):  # a light in every window
            p.rect(wx, 40, 3, 4, P.WINDOW_LIT[1]), p.dot(wx + 1, 41, P.WINDOW_LIT[2]), p.rect(wx, 44, 3, 1, s[5])
    p.rect(0, 51, W, 13, s[3])
    light(p, 48, 56, 34, {s[3]: P.WINDOW_LIT[2], s[2]: P.WINDOW_LIT[1]}, 0.3)
    def tree(t):
        for j in range(30):
            half = (j % 8) * 0.7 + j * 0.24
            t.rect(round(48 - half), 24 + j, round(half * 2) + 1, 1, P.PINE[2 if j % 8 < 5 else 1])
        t.rect(47, 54, 3, 4, WD[1])
    draw(p, tree)
    for i in range(20):
        y = 28 + i * 25 // 20
        p.rect(48 + round(math.sin(i * 1.7) * (y - 24) * 0.26), y, 2, 2, [F[4], R[3], G[5], B[4]][i % 4])
    p.dots([(48, 20), (47, 21), (48, 21), (49, 21), (46, 22), (48, 22), (50, 22), (48, 23)], G[5])
    crowd(p, [(20, 61, 20), (31, 62, 17), (66, 62, 19), (77, 61, 21)], 5)
    snowfall(p, 6, 60)
    return p


SCENES = {f.__name__: f for f in (
    foundling, foundling_grown, twin_inventors, rightful_owner, debt_repaid, wedding_oak, same_rope, bear_in_market, long_tailed_star, sit_down, frost_fair,
    low_wells, goat_border, gift_that_eats, prisoner, long_list, two_chairs, missing_silver, millers_thumb, singing_well, wolves, pamphlets, painters_bill,
    blossom_fair, midsummer_fires, harvest_home, winter_lights)}


def add_all(atlas, scale2):
    for name, scene in SCENES.items():
        atlas.add(f"dilemma/{name}", scale2(scene().img))
