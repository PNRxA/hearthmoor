"""Vignettes for the scenario cards, `scenario/<id>`, 96x64 and opaque like the dilemmas, and the portrait of the adviser who
leads the guided first game."""

import math
import random

import palette as P
from atlas_title import cottage, pine
from ui_governors import HAIR, bun, spectacles
from ui_kit import Pix, outline
from ui_portraits import backdrop, face, finish, shoulders, spans
from ui_scenes import F, G, H, ST, W, WD, bands, flame, hill, lantern, light, person
from ui_scenes_more import crowd, draw, meadow, snowfall, winter

R, B, GR, V, PL, TH, S = P.CLOTH_RED, P.ROOF_BLUE, P.GRASS, P.MAGIC, P.PLASTER, P.ROOF_THATCH, P.SNOW


def long_winter():
    """A cottage up to its eaves, and somebody who has given the snowman a crown."""
    p = winter(4, dusk=True)
    cottage(p, 8, 50, 30, 16, P.ROOF_RED, windows=3)
    for j in range(9):  # a roof made of snow
        p.rect(7 + 9 - j, 25 + j, 32 - 2 * (9 - j), 1, S[5 if j < 3 else 4])
    p.rect(6, 34, 34, 2, S[5]), p.rect(6, 36, 34, 1, S[2])
    for x, n in ((8, 4), (12, 6), (17, 3), (24, 5), (30, 7), (36, 4)):
        p.line(x, 36, x, 36 + n, S[4]), p.dot(x, 37 + n, S[3])
    p.rect(28, 17, 5, 9, ST[2]), p.rect(28, 17, 5, 1, S[5]), p.rect(28, 18, 1, 8, ST[3])
    for i, (x, y, r) in enumerate(((31, 13, 2), (34, 9, 3), (39, 5, 3.6), (46, 3, 3))):
        p.ell(x, y, r, r * 0.8, ST[3 + i % 2])
    for x in (13, 27):
        p.rect(x, 40, 5, 5, P.INK), p.rect(x + 1, 41, 3, 4, P.WINDOW_LIT[1]), p.dot(x + 2, 42, P.WINDOW_LIT[2])
    # Drifts, nearer and higher towards the edges.
    for x in range(W):
        y = round(47 + 3.2 * math.sin(x / 9 + 2) + (3 if 40 < x < 60 else 0) - (4 if x < 6 else 0))
        p.rect(x, y, 1, H - y, S[3]), p.dot(x, y, S[5]), p.dot(x, y + 1, S[4])
    light(p, 22, 52, 20, {S[3]: P.WINDOW_LIT[2], S[4]: P.WINDOW_LIT[2]}, 0.35)
    def snowman(t):
        t.ell(76, 54, 7, 6, S[4]), t.ell(74.5, 52.5, 4, 3, S[5]), t.ell(76, 44, 5, 5, S[4]), t.ell(75, 43, 3, 3, S[5]), t.ell(76, 36, 4, 4, S[4]), t.ell(75, 35, 2, 2, S[5])
        t.rect(72, 29, 9, 3, G[3]), t.dots([(72, 28), (76, 27), (80, 28)], G[4]), t.dots([(74, 30), (78, 30)], R[2])
        t.rect(70, 39, 12, 2, R[2]), t.rect(78, 41, 2, 6, R[2]), t.rect(78, 46, 2, 1, R[4])
    draw(p, snowman)
    p.dots([(74, 35), (78, 35)], P.INK), p.rect(76, 37, 4, 1, F[3]), p.dots([(76, 44), (76, 47)], P.INK)
    p.line(69, 43, 61, 38, WD[1]), p.line(62, 38, 60, 35, WD[1]), p.line(82, 44, 88, 39, WD[1])
    person(p, 54, 59, B, hair=P.HAIR[3], h=20, hood=True, arm=(6, -3))
    p.line(62, 38, 58, 60, WD[3]), p.rect(56, 57, 5, 5, P.METAL[3]), p.rect(56, 57, 5, 1, P.METAL[5])
    snowfall(p, 9, 80)
    return p


def _ship(p, x, y, k, sail, flag):
    """A round-bellied trader seen from the side, with `k` as its half length."""
    def paint(t):
        for j in range(k // 2 + 2):
            half = k - j * j // max(2, k // 3)
            t.rect(x - half, y + j, half * 2, 1, WD[3 if j == 0 else 2 if j < 3 else 1])
        t.rect(x - k - 1, y - 2, 4, 3, WD[3]), t.rect(x + k - 3, y - 4, 5, 5, WD[2]), t.rect(x + k - 3, y - 4, 5, 1, WD[4])
        t.rect(x, y - k - 6, 1, k + 6, WD[1])
        for j in range(k):
            half = 5 + (k - abs(j - k // 2)) * k // (k + 8)
            c = sail[3] if (j // 3) % 2 else PL[5]
            t.rect(x - half + 1 + (j * (k - j)) // (k + 2), y - k - 3 + j, half * 2, 1, c)
        t.poly([(x, y - k - 9), (x - 7, y - k - 7), (x, y - k - 5)], flag[3])
    draw(p, paint)
    p.rect(x - k - 2, y + k // 2 + 1, k * 2 + 5, 1, P.WATER[5])


def golden_isles():
    p = Pix(W, H)
    bands(p, [B[3], B[4], B[5], P.PLASTER[5]], 0, 30)
    p.ell(74, 10, 5, 5, G[5])
    for x, w, n in ((6, 26, 7), (60, 34, 9)):
        for i in range(w):
            h = round(n * math.sin(math.pi * i / w) ** 0.8)
            p.rect(x + i, 28 - h, 1, h, P.FOLIAGE[3 if i < w // 2 else 2]), p.dot(x + i, 28 - h, P.FOLIAGE[4]), p.dot(x + i, 27, P.SAND[4])
    p.rect(0, 28, W, 36, P.WATER[3]), p.rect(0, 28, W, 1, P.WATER[5])
    rnd = random.Random(3)
    for _ in range(80):
        x, y = rnd.randrange(W), rnd.randrange(30, H)
        p.rect(x, y, rnd.randint(2, 4 + (y - 28) // 8), 1, P.WATER[rnd.choice([2, 4, 4])])
    _ship(p, 63, 32, 8, V, V)
    _ship(p, 34, 38, 13, R, G)
    # The quay, and what it is all about.
    p.rect(52, 54, 44, 10, WD[2]), p.rect(52, 53, 44, 1, P.INK), p.rect(52, 54, 44, 1, WD[4])
    for x in range(56, 96, 8):
        p.rect(x, 55, 1, 9, WD[1])
    for x in (54, 72, 90):
        p.rect(x, 59, 3, 5, WD[0])
    def chest(t):
        t.rect(66, 43, 22, 11, WD[2]), t.rect(66, 43, 22, 1, WD[4]), t.rect(66, 48, 22, 1, WD[1])
        t.poly([(66, 42), (69, 32), (91, 32), (88, 42)], WD[1]), t.line(69, 32, 91, 32, WD[3])
        for x in (68, 84):
            t.rect(x, 43, 2, 11, G[2]), t.dot(x, 43, G[4])
        t.rect(75, 45, 4, 4, G[3]), t.dot(76, 47, P.INK)
        t.poly([(67, 43), (72, 38), (78, 36), (84, 38), (88, 43)], G[3])
    draw(p, chest)
    for _ in range(34):
        x = rnd.randint(69, 86)
        p.dot(x, rnd.randint(37 + abs(x - 78) // 3, 42), G[rnd.choice([2, 4, 5])])
    p.dots([(62, 53), (63, 53), (59, 52), (60, 52), (92, 53)], G[4])
    def gull(t):
        t.ell(83, 29, 3.4, 2.2, PL[5]), t.ell(80, 26, 1.8, 1.6, PL[5]), t.rect(84, 28, 4, 1, ST[3]), t.rect(76, 26, 3, 1, F[3]), t.rect(83, 31, 1, 2, F[2])
    draw(p, gull)
    p.dot(80, 26, P.INK)
    return p


def high_walls():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], V[0], V[1], P.BLOSSOM[1], P.AUTUMN[2], P.AUTUMN[3]], 0, 36)
    hill(p, 30, 4, 12, 1, P.PINE[0], P.PINE[1]), hill(p, 36, 2, 9, 3, P.EARTH[0], P.EARTH[1])
    rnd = random.Random(8)
    # A great many torches on the road down from the hills.
    for i in range(34):
        t = i / 33
        x, y = 8 + t * 74 + 8 * math.sin(t * 7), 30 + t * t * 13 + rnd.randint(-1, 1)
        p.rect(round(x), round(y) + 1, 1, 2, P.INK), p.dot(round(x), round(y), F[rnd.choice([3, 4, 5])]), p.dot(round(x), round(y) - 1, F[2])
    p.rect(0, 46, W, 18, ST[2])
    for y in range(46, H, 5):
        p.rect(0, y, W, 1, ST[1])
        for x in range((y // 5 % 2) * 5, W, 10):
            p.rect(x, y, 1, 5, ST[1]), p.rect(x + 1, y + 1, 4, 1, ST[3])
    p.rect(0, 45, W, 1, P.INK)
    for x in range(-3, W, 12):
        p.rect(x, 39, 8, 7, ST[2]), p.rect(x, 39, 8, 1, ST[4]), p.rect(x, 39, 1, 7, ST[3]), p.rect(x + 7, 40, 1, 6, ST[1])
        p.rect(x, 38, 8, 1, P.INK), p.rect(x - 1, 39, 1, 7, P.INK), p.rect(x + 8, 39, 1, 7, P.INK)
    # The garrison: one who knows what they are doing, one who does not, and a cook.
    person(p, 25, 56, P.FOLIAGE, hair=P.HAIR[4], h=25, face=1, hood=True, arm=(8, -4))
    p.line(35, 25, 38, 31, WD[3]), p.line(38, 31, 36, 39, WD[3]), p.line(35, 25, 36, 39, PL[4])
    person(p, 49, 56, B, skin=P.SKIN[1], hair=P.HAIR[0], h=23, face=1, arm=(5, 0))
    p.ell(49, 32, 3.4, 2, P.METAL[3]), p.rect(46, 33, 7, 1, P.METAL[2]), p.line(55, 18, 55, 50, WD[3]), p.poly([(55, 13), (53, 19), (57, 19)], P.METAL[4])
    person(p, 73, 56, PL, hair=P.HAIR[5], h=21, face=-1, arm=(-6, -5))
    def ladle(t):
        t.line(66, 37, 66, 28, P.METAL[3]), t.ell(65, 27, 2.4, 1.6, P.METAL[4]), t.rect(70, 31, 7, 3, PL[5]), t.ell(73.5, 30, 4, 2.4, PL[5])
    draw(p, ladle)
    p.rect(0, 57, W, 7, ST[1]), p.rect(0, 57, W, 1, ST[4])
    for x in range(4, W, 11):
        p.rect(x, 58, 1, 6, ST[0])
    p.line(89, 57, 89, 12, WD[2]), p.line(90, 57, 90, 12, WD[1])
    for i in range(16):
        y = 13 + round(math.sin(i * 0.5) * 1.6)
        p.rect(88 - i, y, 1, 9 - i // 4, R[3 if i % 7 < 4 else 2])
    for x in (7, 92):
        flame(p, x, 44, 7, 2.4), p.rect(x - 1, 45, 3, 6, WD[1])
    return p


def ploughless():
    """The plough hangs over the door, and nobody looks at it."""
    p = meadow(6)
    p.rect(0, 50, W, 14, P.WATER[3]), p.rect(0, 49, W, 1, P.WATER[5])
    rnd = random.Random(5)
    for _ in range(40):
        p.rect(rnd.randrange(W), rnd.randrange(51, H), rnd.randint(2, 6), 1, P.WATER[rnd.choice([2, 4])])
    hill(p, 60, 1.5, 9, 2, GR[2], GR[3])
    cottage(p, 50, 47, 40, 21, TH, windows=4)
    p.rect(62, 32, 16, 15, WD[1]), p.rect(61, 31, 18, 1, P.INK), p.rect(63, 33, 14, 14, WD[2]), p.rect(70, 33, 1, 14, WD[0]), p.dot(75, 40, G[4])
    def plough(t):
        t.line(56, 26, 74, 23, WD[4], 2), t.line(74, 23, 84, 18, WD[3], 2), t.line(75, 24, 85, 24, WD[3], 2), t.poly([(58, 26), (66, 25), (57, 33)], P.METAL[4]), t.line(58, 27, 57, 32, P.METAL[5])
    draw(p, plough)
    p.line(70, 17, 66, 24, PL[2]), p.line(70, 17, 76, 22, PL[2]), p.dot(70, 16, P.METAL[4])
    # Grandmother, the oath, and a turnip that knows what it did.
    person(p, 44, 59, V, hair=P.HAIR[5], h=20, face=-1, arm=(-8, -1))
    p.line(49, 42, 49, 59, WD[3])
    def turnip(t):
        t.ell(27, 54, 4.6, 4.4, P.BLOSSOM[4]), t.ell(27, 52, 4.6, 2.4, V[3]), t.line(27, 58, 27, 61, P.BLOSSOM[4])
        for dx in (-4, 0, 4):
            t.line(27, 49, 27 + dx, 42, P.FOLIAGE[4], 2)
    draw(p, turnip)
    p.dots([(25, 54), (29, 54)], P.INK), p.rect(26, 57, 3, 1, P.INK)
    person(p, 9, 58, R, skin=P.SKIN[1], hair=P.HAIR[1], h=19, face=1, arm=(5, -4))
    p.line(14, 41, 22, 30, WD[3]), p.line(22, 30, 22, 50, PL[5])
    return p


def two_hearths():
    p = Pix(W, H)
    bands(p, [ST[2], ST[3], ST[4], P.PLASTER[4]], 0, 34)
    hill(p, 30, 3, 14, 0, P.PINE[2], P.PINE[3]), hill(p, 36, 2, 12, 2, GR[2], GR[3])
    rnd = random.Random(7)
    for x in (3, 9, 88, 94):
        pine(p, x, 38, 13, P.PINE[1], P.PINE[3])
    cottage(p, 7, 47, 26, 15, P.ROOF_RED, windows=3)
    p.rect(24, 18, 4, 8, ST[2]), p.rect(24, 18, 4, 1, ST[4])
    for i, (x, y) in enumerate(((26, 14), (28, 10), (32, 7))):
        p.ell(x, y, 2 + i * 0.6, 2, PL[4])
    p.rect(0, 47, 50, 17, GR[3]), p.rect(0, 47, 50, 1, GR[4])
    # The wet half.
    p.rect(50, 44, 46, 20, P.WATER[2])
    cottage(p, 60, 53, 28, 17, B, windows=3)
    p.rect(50, 47, 46, 17, P.WATER[2])
    for y, x0 in ((45, 51), (46, 50), (47, 49), (50, 47), (54, 45), (58, 42), (62, 38)):
        p.rect(x0, y, 62, 4, P.WATER[2])
    for _ in range(60):
        x, y = rnd.randrange(44, W), rnd.randrange(47, H)
        p.rect(x, y, rnd.randint(2, 6), 1, P.WATER[rnd.choice([1, 3, 3, 4])])
    p.rect(58, 47, 32, 1, P.WATER[5])
    p.rect(82, 22, 4, 7, ST[2]), p.rect(82, 22, 4, 1, ST[4]), p.ell(84, 18, 2, 1.6, ST[4]), p.ell(87, 14, 2.4, 1.6, ST[4])
    # Bread by boat.
    def boat(t):
        t.poly([(52, 53), (80, 53), (75, 60), (57, 60)], WD[2]), t.line(52, 53, 80, 53, WD[4]), t.line(56, 57, 77, 57, WD[1])
        t.ell(74, 52, 3, 2, TH[3]), t.ell(74, 50, 2.6, 2, TH[4])
    person(p, 64, 55, B, hair=P.HAIR[3], h=19, face=-1, arm=(-8, 0), legs=False)
    draw(p, boat)
    p.line(68, 38, 72, 62, WD[3])
    person(p, 42, 59, R, skin=P.SKIN[2], hair=P.HAIR[0], h=22, face=1, arm=(7, -1))
    def loaf(t):
        t.ell(52, 44, 4.4, 2.6, P.AUTUMN[3]), t.rect(49, 43, 1, 2, P.AUTUMN[5]), t.rect(52, 42, 1, 2, P.AUTUMN[5]), t.rect(55, 43, 1, 2, P.AUTUMN[5])
    draw(p, loaf)
    def dog(t):
        t.ell(26, 55, 4, 2.4, WD[4]), t.ell(30, 52, 2, 2, WD[4]), t.rect(23, 56, 1, 4, WD[3]), t.rect(28, 56, 1, 4, WD[3]), t.line(22, 54, 20, 50, WD[4])
    draw(p, dog)
    p.dot(31, 52, P.INK)
    return p


def last_ember():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[0], P.DEEP[1], V[0], V[1]], 0, 42)
    rnd = random.Random(12)
    for _ in range(40):
        p.dot(rnd.randrange(W), rnd.randrange(30), rnd.choice([B[4], PL[4], PL[5]]))
    p.ell(80, 10, 5, 5, PL[4]), p.ell(82, 9, 4.4, 4.4, P.DEEP[0])
    hill(p, 38, 3, 15, 1, P.DEEP[1], V[0])
    p.rect(0, 46, W, 18, P.EARTH[0])
    for _ in range(50):
        p.rect(rnd.randrange(W), rnd.randrange(47, H), rnd.randint(1, 5), 1, rnd.choice([P.EARTH[1], P.INK_SOFT]))
    # The hall, or as much of it as nobody wanted.
    def hall(t):
        t.poly([(4, 48), (4, 22), (9, 26), (13, 17), (19, 24), (24, 14), (30, 20), (30, 48)], ST[1])
        t.poly([(66, 48), (66, 30), (71, 24), (76, 32), (82, 27), (90, 36), (90, 48)], ST[1])
        t.rect(12, 32, 7, 16, P.INK), t.ell(15, 32, 3.4, 4, P.INK)
        t.line(30, 22, 60, 38, WD[0], 3), t.line(40, 48, 52, 24, WD[0], 3), t.line(66, 32, 50, 30, WD[0], 2)
    draw(p, hall)
    for x, y in ((6, 28), (22, 22), (26, 34), (8, 42), (24, 44), (69, 34), (78, 38), (86, 42), (72, 44)):
        p.rect(x, y, 5, 1, ST[2]), p.rect(x + 1, y + 3, 4, 1, ST[0])
    for x, y in ((34, 25), (45, 31), (43, 41), (55, 35), (24, 15), (71, 25), (49, 28)):
        p.dot(x, y, F[3]), p.dot(x + 1, y, F[2])
    light(p, 50, 56, 27, {P.EARTH[0]: P.EARTH[2], P.EARTH[1]: P.EARTH[3], ST[1]: ST[2], ST[2]: P.EARTH[4], WD[0]: WD[1], P.INK_SOFT: P.EARTH[1]}, 0.75)
    light(p, 50, 57, 14, {P.EARTH[2]: P.AUTUMN[2], P.EARTH[3]: P.AUTUMN[3]}, 0.4)
    p.line(43, 59, 57, 56, WD[2], 2), p.line(44, 56, 57, 60, WD[1], 2)
    flame(p, 50, 57, 15, 4.4)
    person(p, 33, 60, P.EARTH, hair=P.HAIR[1], h=18, face=1, hood=True, arm=(7, 1))
    person(p, 68, 60, P.STONE, skin=P.SKIN[1], hair=P.HAIR[5], h=19, face=-1, arm=(-7, 1))
    # The crown, for now, is holding down the map.
    def crown(t):
        t.rect(77, 55, 9, 4, G[3]), t.dots([(77, 54), (81, 53), (85, 54), (77, 53), (85, 53)], G[4]), t.dots([(79, 57), (83, 57)], R[3])
    draw(p, crown)
    for i in range(9):
        p.dot(50 + round(math.sin(i * 2.1) * (3 + i)), 41 - i * 4, F[4 if i < 4 else 3])
    return p


def first_hearth():
    p = meadow(2, sky=[B[4], B[5], PL[5], P.WINDOW_LIT[2]])
    p.ell(20, 30, 8, 8, P.WINDOW_LIT[2]), p.ell(20, 30, 6, 6, PL[5])
    hill(p, 34, 3, 13, 2, P.PINE[3], P.PINE[4]), hill(p, 41, 2, 11, 4, GR[3], GR[4]), hill(p, 48, 1.4, 15, 6, GR[2], GR[3])
    for x in (4, 12, 90):
        pine(p, x, 44, 14, P.PINE[2], P.PINE[4])
    cottage(p, 50, 50, 34, 18, P.ROOF_RED, windows=4)
    p.rect(74, 18, 5, 9, ST[3]), p.rect(74, 18, 5, 1, ST[5])
    for i, (x, y, r) in enumerate(((76, 14, 2), (79, 10, 2.6), (84, 7, 3))):
        p.ell(x, y, r, r * 0.8, PL[5])
    p.poly([(60, 50), (72, 50), (60, 64), (30, 64)], P.EARTH[4]), p.line(60, 50, 30, 63, P.EARTH[3])
    rnd = random.Random(9)
    for _ in range(16):
        x, y = rnd.randrange(W), rnd.randrange(52, H)
        if p.get(x, y) != P.EARTH[4]:
            p.dots([(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)], rnd.choice([R[4], PL[5], V[4]])), p.dot(x, y, G[4])
    # The adviser points, the new ruler looks the other way.
    person(p, 25, 60, V, hair=P.HAIR[5], h=24, face=1, arm=(10, -7))
    def hat(t):
        t.rect(19, 36, 13, 2, V[1]), t.rect(22, 32, 7, 4, V[2]), t.rect(22, 35, 7, 1, G[3]), t.rect(25, 28, 2, 4, PL[5])
    draw(p, hat)
    p.dots([(25, 27), (26, 26), (26, 27)], F[4])
    p.line(19, 42, 19, 60, WD[3])
    person(p, 44, 61, B, skin=P.SKIN[1], hair=P.HAIR[0], h=21, face=-1)
    p.rect(41, 38, 7, 2, G[4]), p.dots([(41, 37), (44, 36), (47, 37)], G[4]), p.dot(44, 38, R[3])
    crowd(p, [(80, 61, 15)], 4)
    return p


SCENES = {f.__name__: f for f in (long_winter, golden_isles, high_walls, ploughless, two_hearths, last_ember, first_hearth)}


def adviser():
    """Mistress Quill: a good hat, a candle on it for reading, and an expression that has seen your accounts."""
    p, sk, h = Pix(48, 48), P.SKIN[0], HAIR["white"]
    shoulders(p, V, 38, 19)
    p.line(24, 40, 24, 47, V[1])
    p.ell(23.5, 20, 11, 10, h[1])
    face(p, sk, "long", eye=B[2], brow=h[0], tilt=1, mouth="smirk")
    p.rect(13, 15, 3, 13, h[2]), p.rect(32, 15, 3, 13, h[1]), p.rect(13, 15, 1, 13, h[3])
    p.line(17, 27, 18, 30, sk[1]), p.line(30, 27, 29, 30, sk[1])
    spectacles(p)
    # The hat, with a week's worth of notes in the band.
    p.poly([(5, 14), (12, 10), (36, 10), (43, 13), (38, 15), (24, 13), (10, 16)], V[1]), p.line(6, 14, 14, 11, V[3])
    p.poly([(14, 12), (16, 5), (31, 4), (34, 11)], V[2]), p.line(16, 6, 30, 5, V[3]), p.poly([(29, 4), (34, 11), (30, 11)], V[1])
    p.rect(14, 10, 21, 2, G[3]), p.rect(14, 11, 21, 1, G[2])
    p.poly([(29, 11), (31, 3), (36, 4), (34, 11)], PL[5]), p.line(32, 5, 34, 5, ST[3]), p.line(31, 7, 34, 7, ST[3])
    p.rect(20, 0, 4, 5, PL[5]), p.rect(23, 0, 1, 5, PL[3]), p.rect(19, 4, 6, 1, G[3])
    # Collar, pen and a brooch in the shape of a full stop.
    for x in range(15, 34, 4):
        p.ell(x, 38 + abs(x - 24) // 6, 2.4, 2, PL[5]), p.dot(x + 1, 39, PL[3])
    p.ell(24, 43, 2, 2, G[4]), p.dot(24, 43, R[2])
    p.line(38, 46, 45, 26, PL[5], 2), p.line(39, 46, 45, 28, PL[3]), p.line(37, 47, 38, 44, WD[1])
    return finish(backdrop(P.EARTH[1], P.EARTH[0], P.EARTH[2], 77, "domes"), p)


def add_all(atlas, scale2):
    for name, scene in SCENES.items():
        atlas.add(f"scenario/{name}", scale2(scene().img))
    atlas.add("portrait/adviser", scale2(adviser().img))
