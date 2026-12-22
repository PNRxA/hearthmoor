"""Vignettes for what the wild asks, 96x64, opaque: mud, ash, snow, a dam, and five meetings with beasts that have names."""

import math
import random

import palette as P
from atlas_title import cottage, pine
from ui_kit import Pix
from ui_scenes import F, G, H, ST, W, WD, bands, flame, hill, lantern, light, person
from ui_scenes_more import B, GR, PL, R, TH, V, chamber, crowd, draw, meadow, snowfall, square, winter

E, S, WA, FO, PI = P.EARTH, P.SNOW, P.WATER, P.FOLIAGE, P.PINE


def birch(p, x, y, h, r=0, leaf=P.MEADOW, seed=0):
    p.rect(x, y - h, 3, h, PL[4]), p.rect(x + 2, y - h, 1, h, PL[2])
    for k in range(3, h, 5):
        p.rect(x + (k % 2), y - k, 2, 1, P.INK_SOFT)
    if r:
        crown(p, x + 1, y - h, r, leaf, seed)


def crown(p, cx, cy, r, leaf=P.MEADOW, seed=0):
    rnd = random.Random(seed)
    for dx, dy, q in ((0, 0, r), (-r * 0.6, r * 0.4, r * 0.7), (r * 0.7, r * 0.3, r * 0.65), (0.1 * r, -0.5 * r, 0.7 * r)):
        p.ell(cx + dx, cy + dy, q, q * 0.85, leaf[2]), p.ell(cx + dx - 1, cy + dy - 1, q * 0.8, q * 0.65, leaf[3])
    for _ in range(int(r * r * 0.8)):
        a, d = rnd.random() * 6.3, rnd.random() ** 0.5 * r
        p.dot(round(cx - r * 0.2 + math.cos(a) * d), round(cy - r * 0.2 + math.sin(a) * d * 0.8), leaf[rnd.choice((4, 4, 5, 1))])


def deep_wood(seed=1, night=True, floor=None):
    """Old trunks closing in on a clearing."""
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[0], P.DEEP[1], P.PINE[0], P.PINE[1]] if night else [FO[2], FO[3], P.MEADOW[4], P.MEADOW[5]], 0, 46)
    rnd = random.Random(seed)
    for x in range(-2, W, 6):
        p.rect(x + rnd.randint(-1, 1), 0, rnd.randint(1, 2), 46, PI[0] if night else FO[1])
    fl = floor or ([FO[0], FO[1], FO[2]] if night else [FO[1], FO[2], FO[3]])
    hill(p, 45, 1.4, 12, seed, fl[1], fl[2])
    for _ in range(46):
        x, y = rnd.randrange(W), rnd.randrange(48, H)
        p.line(x, y, x + rnd.randint(-1, 1), y - 2, fl[2]), p.dot(x + 1, y, fl[0])
    for x, w in ((-3, 11), (13, 5), (80, 6), (89, 12)):
        p.rect(x, 0, w, 54, WD[0]), p.rect(x + 1, 0, 1, 53, WD[1] if night else WD[2]), p.poly([(x - 3, 57), (x, 50), (x + w, 50), (x + w + 3, 57)], WD[0])
    for x, y, r in ((6, 2, 12), (28, -3, 10), (52, -5, 11), (74, -2, 11), (92, 4, 12)):
        crown(p, x, y, r, PI if night else FO, seed + x)
    return p


def mud_bill():
    p = square(4)
    rnd = random.Random(4)
    for x in range(W):      # a tide mark on every wall, and mud to the step
        top = 45 + round(1.5 * math.sin(x / 7) + rnd.random())
        p.dot(x, 36, E[2]) if p.px[x, 36] != B[5] else None
        for y in range(top, H):
            n = rnd.random()
            p.dot(x, y, E[2] if n > 0.25 else E[1])
        p.dot(x, top, E[3])
    for x, y, w in ((8, 58, 14), (40, 61, 18), (70, 56, 12)):
        p.ell(x + w // 2, y, w // 2, 1.5, WA[2]), p.rect(x + 3, y - 1, w - 7, 1, WA[4])
    def boat(t):
        t.poly([(22, 45), (54, 43), (48, 55), (28, 56)], WD[3]), t.poly([(22, 45), (54, 43), (52, 46), (25, 48)], WD[1]), t.line(24, 50, 51, 48, WD[4]), t.line(26, 53, 50, 51, WD[2])
        t.line(34, 41, 30, 47, WD[4]), t.line(44, 41, 46, 46, WD[4])
    draw(p, boat)
    def front_door(t):
        t.poly([(62, 30), (75, 33), (72, 58), (59, 55)], B[2]), t.poly([(64, 34), (72, 36), (71, 43), (63, 41)], B[3]), t.poly([(63, 45), (71, 47), (69, 54), (61, 52)], B[3]), t.dot(70, 45, G[4]), t.dot(70, 46, G[3])
    draw(p, front_door)
    person(p, 12, 59, TH, h=23, arm=(6, 4)), person(p, 86, 60, R, h=23, face=-1, hair=P.HAIR[0], skin=P.SKIN[1], arm=(-6, -4))
    draw(p, lambda t: (t.line(19, 40, 24, 58, WD[4]), t.poly([(22, 55), (27, 55), (26, 61), (23, 61)], P.METAL[3])))
    return p


def green_shoots():
    p = Pix(W, H)
    bands(p, [ST[2], ST[3], ST[4], PL[3], P.AUTUMN[4]], 0, 42)
    hill(p, 35, 3, 13, 2, ST[1], ST[2]), hill(p, 44, 2, 15, 4, ST[0], ST[1])
    rnd = random.Random(5)
    for x, h in ((5, 38), (17, 26), (27, 33), (68, 30), (80, 40), (91, 28), (56, 20)):
        lean = rnd.choice((-2, 0, 2))
        p.line(x, 52, x + lean, 52 - h, P.INK, 3), p.line(x - 1, 52, x - 1 + lean, 52 - h, ST[0])
        for k in range(8, h, 7):
            s = rnd.choice((-1, 1))
            p.line(x, 52 - k, x + s * 6, 48 - k, P.INK)
    for _ in range(150):
        p.dot(rnd.randrange(W), rnd.randrange(47, H), rnd.choice((P.INK, ST[1], ST[2])))
    for _ in range(15):     # what one sees when one kneels down
        x, y = rnd.randrange(3, W - 3), rnd.randrange(50, H)
        p.line(x, y, x, y - 3, FO[3]), p.dot(x - 1, y - 3, FO[5]), p.dot(x + 1, y - 4, FO[4])
    light(p, 47, 58, 13, {P.INK: ST[0], ST[0]: ST[1], ST[1]: ST[2]}, 0.4)
    p.line(47, 60, 47, 51, FO[2], 2), p.ell(44, 51, 3, 1.6, FO[4]), p.ell(51, 49, 3, 1.6, FO[5]), p.ell(47, 47, 1.6, 2.4, FO[4])
    person(p, 33, 60, FO, h=23, arm=(7, 3)), person(p, 66, 61, V, h=22, face=-1, hair=P.HAIR[4], skin=P.SKIN[1]), person(p, 81, 59, TH, h=22, face=-1, hair=P.HAIR[5], hood=True)
    draw(p, lambda t: (t.line(25, 36, 23, 60, WD[4], 2), t.ell(72, 52, 3, 2, WD[3]), t.rect(70, 49, 5, 1, WD[4]), t.line(89, 38, 88, 60, WD[4]), t.line(89, 38, 86, 36, WD[4]), t.line(86, 36, 84, 39, WD[4])))
    return p


def cold_hearths():
    p = chamber(ST, 6, windowed=False)
    p.rect(8, 9, 20, 26, P.INK), p.rect(9, 10, 18, 24, P.DEEP[2]), p.rect(9, 24, 18, 10, S[4]), p.rect(9, 23, 18, 1, S[5]), p.rect(17, 10, 2, 24, WD[1]), p.rect(9, 18, 18, 1, WD[1])
    rnd = random.Random(7)
    for _ in range(12):
        p.dot(rnd.randrange(9, 27), rnd.randrange(10, 23), S[5])
    def hearth(t):
        t.rect(48, 14, 40, 44, ST[3]), t.rect(45, 10, 46, 5, ST[4]), t.rect(54, 26, 28, 32, P.INK)
        for y in range(16, 58, 5):
            t.rect(48, y, 40, 1, ST[2])
            for x in range(48 + (y // 5 % 2) * 4, 88, 8):
                if not 53 < x < 82 or y < 26:
                    t.rect(x, y, 1, 4, ST[2])
    draw(p, hearth)
    p.rect(54, 26, 28, 32, WD[0])
    light(p, 68, 57, 15, {WD[0]: P.ROOF_RED[1]}, 0.8)
    draw(p, lambda t: (t.line(58, 56, 78, 52, WD[2], 3), t.line(60, 51, 74, 57, WD[1], 3)))
    flame(p, 66, 54, 15, 5), flame(p, 73, 54, 9, 3), flame(p, 61, 55, 7, 3)
    person(p, 36, 60, R, h=29, hood=True, arm=(12, -1), hair=P.HAIR[0])     # and in goes the chair
    draw(p, lambda t: (t.rect(47, 36, 11, 2, WD[4]), t.rect(47, 38, 2, 9, WD[3]), t.rect(56, 38, 2, 9, WD[2]), t.rect(47, 25, 2, 11, WD[4]), t.rect(47, 28, 5, 2, WD[3]), t.rect(51, 25, 2, 11, WD[3])))
    person(p, 17, 61, B, h=16, hood=True), person(p, 92, 61, V, h=24, face=-1, hood=True, hair=P.HAIR[5])
    light(p, 62, 62, 26, {WD[2]: WD[3], WD[1]: WD[2], ST[1]: ST[2]}, 0.3)
    return p


def dam_across_the_stream():
    p = meadow(12)
    for y in range(34, H):      # the stream, held up, and what gets past
        t = (y - 34) / 30
        cx, hw = 47 + 8 * math.sin(t * 2.4), 7 + 21 * t
        p.rect(round(cx - hw), y, round(2 * hw), 1, WA[2 + (y % 3 == 0)] if y < 50 else WA[3 + (y % 2)]), p.dot(round(cx - hw), y, WA[5]), p.dot(round(cx + hw), y, WA[5])
    rnd = random.Random(9)
    for _ in range(16):
        p.rect(rnd.randrange(34, 62), rnd.randrange(37, 47), 4, 1, WA[5])
    def dam(t):
        t.ell(50, 51, 31, 6, E[1]), t.ell(49, 49, 29, 4, E[2])
        for _ in range(60):
            x, y = rnd.randint(20, 74), rnd.randint(46, 55)
            t.line(x, y, x + rnd.randint(4, 9), y + rnd.randint(-3, 3), rnd.choice((WD[2], WD[3], WD[4], E[3])))
        for x in (30, 43, 58, 69):
            t.line(x, 52, x + 3, 41, WD[3], 2), t.dot(x + 3, 40, WD[5])
    draw(p, dam)
    for x in (36, 49, 63):
        for y in range(48, 60):
            p.dot(x + (y % 2), y, S[4] if y % 3 else WA[5])
    def beaver(t, x, y, s=1):
        t.ell(x, y - 6, 6, 6, WD[2]), t.ell(x - s, y - 7, 4, 4, WD[3]), t.ell(x + 3 * s, y - 13, 4, 3.4, WD[2]), t.ell(x + 2 * s, y - 14, 2.6, 2, WD[3]), t.dot(x + 5 * s, y - 14, P.INK), t.rect(x + 6 * s, y - 12, 2, 2, WD[4]), t.dot(x + 6 * s, y - 10, PL[5])
        t.poly([(x - 5 * s, y - 2), (x - 13 * s, y - 4), (x - 14 * s, y), (x - 6 * s, y + 1)], E[1])
    draw(p, lambda t: (beaver(t, 39, 46), beaver(t, 61, 44, -1), t.line(43, 38, 54, 34, WD[4], 2), t.ell(55, 33, 3, 2, FO[4])))
    person(p, 87, 59, PL, h=25, face=-1, hair=P.HAIR[5], arm=(-6, -7))     # the miller, dictating
    draw(p, lambda t: t.poly([(76, 34), (82, 33), (82, 41), (76, 42)], PL[5]))
    p.rect(77, 36, 4, 1, ST[2]), p.rect(77, 38, 3, 1, ST[2])
    return p


def meet_stag():
    p = deep_wood(3)
    for r, table in ((25, {P.PINE[0]: P.PINE[1], P.PINE[1]: P.PINE[2], P.DEEP[1]: P.PINE[1], FO[1]: FO[2], FO[2]: FO[3]}), (15, {P.PINE[1]: P.PINE[2], P.PINE[2]: P.PINE[3], FO[2]: FO[3], FO[3]: P.MEADOW[4]})):
        light(p, 55, 29, r, table)
    light(p, 54, 57, 24, {FO[1]: FO[2], FO[2]: FO[3]}, 0.35)
    w = [S[1], S[2], S[4], S[5]]
    def stag(t):
        for x, dx in ((44, 0), (50, 1), (62, 0), (67, 1)):
            t.line(x, 44, x + dx, 59, w[1 if dx else 2], 3), t.rect(x + dx - 1, 58, 3, 2, ST[1])
        t.ell(56, 40, 14, 7, w[2]), t.ell(53, 38, 11, 5, w[3]), t.poly([(42, 43), (36, 26), (44, 23), (53, 37)], w[2]), t.poly([(42, 40), (38, 26), (42, 25), (49, 36)], w[3])
        t.poly([(33, 22), (42, 19), (45, 25), (38, 28), (30, 28)], w[2]), t.poly([(34, 22), (41, 20), (41, 24), (32, 26)], w[3]), t.dot(38, 23, P.INK), t.dot(38, 24, P.INK), t.rect(29, 27, 3, 2, P.BLOSSOM[2])
        t.poly([(43, 20), (49, 19), (45, 23)], w[1]), t.ell(70, 36, 2, 3, w[3])
        a = PL[2]
        t.line(39, 19, 33, 9, a, 2), t.line(33, 9, 27, 6, a), t.line(34, 12, 28, 13, a), t.line(35, 14, 38, 7, a), t.line(43, 19, 51, 9, a, 2), t.line(51, 9, 58, 5, a), t.line(49, 12, 57, 13, a), t.line(47, 14, 45, 6, a)
    draw(p, stag)
    for x, y in ((27, 4), (27, 11), (33, 6), (38, 4), (45, 3), (58, 2), (58, 11), (52, 6)):
        p.dot(x, y - 2, G[4]), p.rect(x - 1, y - 1, 3, 2, G[5]), p.dot(x, y, F[4]), p.dot(x, y + 1, G[3])
    for x, y in ((18, 30), (73, 22), (77, 41), (24, 45), (66, 13)):
        p.dot(x, y, P.MEADOW[5])
    person(p, 11, 62, R, h=22, hood=True), person(p, 84, 62, B, h=21, face=-1, hair=P.HAIR[1])
    return p


def meet_moss():
    p = deep_wood(8, night=False)
    b = [E[0], WD[0], WD[1], WD[2], WD[3]]
    def bear(t):
        t.ell(26, 55, 6, 7, b[1]), t.ell(70, 55, 6, 7, b[1]), t.ell(48, 42, 28, 17, b[2]), t.ell(44, 38, 23, 12, b[3]), t.ell(62, 55, 7, 7, b[2]), t.ell(36, 56, 7, 6, b[2])
        t.ell(74, 38, 12, 11, b[2]), t.ell(72, 35, 9, 7, b[3]), t.ell(66, 27, 3.4, 3.4, b[2]), t.ell(80, 27, 3.4, 3.4, b[2]), t.ell(66, 27, 1.6, 1.6, b[4]), t.ell(80, 27, 1.6, 1.6, b[4])
        t.ell(78, 43, 6, 4.6, WD[4]), t.rect(77, 39, 4, 3, P.INK), t.line(74, 46, 81, 46, b[1]), t.dot(71, 35, P.INK), t.dot(72, 35, P.INK), t.dot(80, 35, P.INK), t.dot(81, 35, P.INK), t.line(69, 32, 73, 33, b[1]), t.line(79, 33, 83, 32, b[1])
    draw(p, bear)
    rnd = random.Random(2)
    for _ in range(80):     # moss, thickest along the spine
        a = rnd.uniform(-2.7, -0.5)
        x, y = 47 + 27 * math.cos(a), 42 + 16.5 * math.sin(a) + rnd.random() * 6
        p.rect(round(x), round(y), rnd.randint(1, 4), 1, rnd.choice((P.MEADOW[2], P.MEADOW[3], P.MEADOW[4])))
    draw(p, lambda t: birch(t, 40, 28, 20, 12, P.MEADOW, 5))
    draw(p, lambda t: (t.ell(47, 5, 2.4, 2, B[3]), t.poly([(49, 4), (52, 5), (49, 6)], G[3]), t.dot(47, 4, P.INK)))
    draw(p, lambda t: (t.poly([(34, 15), (39, 15), (38, 18), (35, 18)], WD[3]), t.rect(34, 14, 5, 1, WD[5])))   # somebody was born here
    person(p, 9, 62, TH, h=21, hair=P.HAIR[1]), person(p, 19, 63, FO, h=19, hair=P.HAIR[4], skin=P.SKIN[2])
    for x, y in ((8, 57), (15, 60), (22, 59)):
        p.rect(x, y + 2, 2, 1, E[1])
    return p


def meet_winter():
    p = winter(5, dusk=True)
    p.ell(72, 12, 8, 8, S[4]), p.ell(70, 11, 6, 6, S[5])
    for x, n in ((2, 40), (12, 28), (88, 42), (80, 26)):
        pine(p, x, 52, n, P.INK, PI[0])
    w = [S[0], S[1], S[3], S[5]]
    def she(t):
        t.poly([(29, 58), (24, 50), (12, 52), (10, 57), (20, 60)], w[2])      # tail
        t.poly([(26, 59), (28, 40), (40, 26), (56, 30), (57, 45), (53, 60)], w[2]), t.poly([(30, 57), (32, 41), (41, 29), (50, 31), (46, 47), (40, 58)], w[3])
        t.rect(47, 44, 5, 16, w[2]), t.rect(53, 44, 5, 16, w[1]), t.rect(46, 58, 7, 3, w[3]), t.rect(53, 58, 7, 3, w[2]), t.ell(32, 56, 8, 5, w[3])
        t.ell(51, 24, 9, 8, w[2]), t.ell(49, 22, 7, 6, w[3]), t.poly([(43, 19), (43, 8), (50, 16)], w[2]), t.poly([(53, 16), (58, 8), (59, 19)], w[2]), t.poly([(44, 17), (44, 11), (48, 16)], P.BLOSSOM[3])
        t.poly([(54, 21), (70, 24), (69, 27), (56, 27)], w[3]), t.poly([(55, 28), (66, 31), (63, 33), (54, 31)], w[1]), t.rect(68, 22, 3, 3, P.INK), t.rect(57, 28, 6, 2, P.CLOTH_RED[2]), t.dot(64, 27, PL[5]), t.dot(60, 27, PL[5])    # the yawn
        t.line(51, 20, 55, 21, P.INK), t.dot(53, 22, WA[4])
    draw(p, she)
    person(p, 79, 62, R, h=22, face=-1, hood=True), person(p, 90, 61, B, h=21, face=-1, hood=True)
    draw(p, lambda t: (t.line(70, 38, 73, 62, WD[4], 1), t.poly([(69, 39), (70, 33), (72, 39)], P.METAL[4])))
    snowfall(p, 4, 55)
    return p


def meet_alderman():
    p = meadow(21, flowers=False)
    p.rect(0, 46, W, 18, E[2])
    for y in range(47, H, 4):
        p.rect(0, y, W, 1, E[3]), p.rect(0, y + 2, W, 1, E[1])
        for x in range(2 + y % 3, W, 7):
            if not 16 < x < 78 or y > 59:
                p.line(x, y, x - 2, y - 3, FO[4]), p.line(x, y, x + 2, y - 3, FO[3]), p.rect(x - 1, y, 3, 2, P.BLOSSOM[3]), p.dot(x, y + 1, P.BLOSSOM[1])
    for x in range(0, W, 8):    # the hedge, with a hole of a certain shape
        if not 30 < x < 62:
            crown(p, x, 40, 6, FO, x)
    b = [P.INK_SOFT, E[0], E[1], WD[1], WD[2]]
    def boar(t):
        t.ell(44, 44, 30, 16, b[2]), t.ell(40, 40, 25, 11, b[3]), t.ell(34, 57, 9, 4, b[1]), t.ell(58, 58, 8, 3.4, b[1])
        t.ell(70, 48, 13, 11, b[2]), t.ell(67, 45, 10, 7, b[3]), t.poly([(62, 38), (66, 28), (72, 37)], b[2]), t.poly([(64, 37), (66, 31), (69, 37)], P.BLOSSOM[1])
        t.ell(82, 53, 5, 4.4, WD[4]), t.dot(81, 53, P.INK), t.dot(84, 53, P.INK), t.poly([(76, 55), (73, 48), (79, 53)], PL[5]), t.line(72, 43, 77, 43, b[0]), t.dot(74, 44, G[4]), t.dot(75, 44, P.INK), t.line(72, 45, 76, 45, b[1])
        for i in range(26):
            x = 20 + i * 2
            y = 44 - 16 * math.sqrt(max(0, 1 - ((x - 44) / 30) ** 2))
            t.line(x, y + 1, x - 2, y - 3 - i % 3, ST[0 if i % 2 else 1])
    draw(p, boar)
    for x, y in ((45, 20), (50, 13), (56, 7)):     # asleep
        p.rect(x, y, 4, 1, PL[5]), p.dot(x + 2, y + 1, PL[5]), p.dot(x + 1, y + 2, PL[5]), p.rect(x, y + 3, 4, 1, PL[5])
    person(p, 8, 61, TH, h=22, hair=P.HAIR[5], arm=(6, -8)), person(p, 91, 62, V, h=21, face=-1)
    return p


def meet_fathom():
    p = Pix(W, H)
    bands(p, [B[3], B[4], P.BLOSSOM[4], P.AUTUMN[5], P.AUTUMN[4]], 0, 28)
    p.ell(76, 23, 6, 6, G[5])
    for y in range(26, H):
        for x in range(W):
            n = math.sin(x * 0.35 + y * 1.3) + math.sin(x * 0.11 - y * 0.7)
            p.dot(x, y, WA[4] if n > 1.35 else WA[2] if n < -0.9 else WA[3])
    light(p, 76, 30, 14, {WA[3]: P.AUTUMN[5], WA[4]: PL[5], WA[2]: P.AUTUMN[4]}, 0.5)
    w = [S[1], S[2], S[4], S[5]]
    def aunt(t):
        t.ell(43, 41, 34, 16, w[2]), t.ell(38, 36, 27, 10, w[3]), t.poly([(70, 44), (86, 34), (93, 24), (95, 33), (91, 39), (80, 50)], w[2]), t.poly([(91, 38), (95, 40), (94, 46), (87, 41)], w[1])
        t.ell(38, 51, 28, 5, w[1]), t.line(11, 45, 34, 48, w[0]), t.ell(24, 40, 1.6, 1.6, P.INK), t.dot(23, 39, PL[5]), t.line(21, 36, 26, 36, w[1])
        for i in range(7):
            t.line(18 + i * 6, 50, 14 + i * 6, 54, w[0])
        t.poly([(44, 50), (56, 60), (48, 60), (38, 52)], w[2])
        for i, (x, y) in enumerate(((30, 33), (35, 34), (40, 34), (45, 33), (50, 31), (55, 28))):
            t.ell(x, y, 1.4, 1.4, P.BLOSSOM[4] if i % 2 else PL[5])
    draw(p, aunt)
    for y in range(52, H):
        for x in range(W):
            if (x + y * 3) % 5 and p.px[x, y] not in (WA[2], WA[3], WA[4]) and y > 54 + 2 * math.sin(x / 5):
                p.dot(x, y, WA[3] if (x + y) % 4 else WA[5])
    for k in range(5):
        p.line(33 + k * 3 - 6, 5 + abs(k - 2) * 3, 33, 24, S[5] if k % 2 else WA[5])
    for x, y in ((24, 3), (30, 0), (38, 2), (43, 6), (27, 8)):
        p.dot(x, y, S[5]), p.dot(x + 1, y + 2, WA[5])
    def skiff(t):
        t.poly([(66, 55), (90, 55), (86, 62), (70, 62)], R[2]), t.rect(66, 55, 25, 1, PL[4])
    person(p, 74, 57, B, h=17, face=-1, arm=(-5, -6)), person(p, 83, 57, TH, h=17, face=-1, hair=P.HAIR[4])
    draw(p, skiff)
    for x, y in ((8, 24), (13, 18), (6, 12)):   # humming
        p.line(x + 3, y - 5, x + 3, y, P.INK_SOFT), p.rect(x + 1, y, 3, 2, P.INK_SOFT), p.dot(x + 4, y - 4, P.INK_SOFT)
    return p


SCENES = {f.__name__: f for f in (mud_bill, green_shoots, cold_hearths, dam_across_the_stream, meet_stag, meet_moss, meet_winter, meet_alderman, meet_fathom)}


def add_all(atlas, scale2):
    for name, paint in SCENES.items():
        atlas.add(f"dilemma/{name}", scale2(paint().img))
