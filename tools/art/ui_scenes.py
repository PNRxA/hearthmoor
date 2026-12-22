"""Dilemma vignettes, 96x64, opaque: small storybook paintings, one per choice put to the ruler."""

import math
import random

import palette as P
from atlas_title import BAYER, bough, cottage, pine, tower, window
from ui_kit import Pix, outline

W, H = 96, 64
WD, G, F, ST = P.WOOD, P.GOLD, P.FIRE, P.STONE


def bands(p, colors, y0=0, y1=H):
    """A sky in dithered steps, top to bottom."""
    n = len(colors)
    for y in range(y0, y1):
        t = (y - y0) / (y1 - y0) * n
        for x in range(W):
            i = min(n - 1, int(t))
            if i + 1 < n and t - i > 0.5 + (BAYER[y % 4][x % 4] + 0.5) / 32:
                i += 1
            p.dot(x, y, colors[i])


def hill(p, base, amp, period, phase, body, crest):
    for x in range(W):
        y = round(base + amp * math.sin(x / period + phase))
        p.rect(x, y, 1, H - y, body)
        p.dot(x, y, crest)


def light(p, cx, cy, r, table, squash=1.0):
    """Swaps colours inside a dithered pool of light."""
    for y in range(H):
        for x in range(W):
            if math.hypot(x - cx, (y - cy) / squash) + BAYER[y % 4][x % 4] * 0.25 < r:
                c = p.px[x, y]
                p.dot(x, y, table.get(c, c))


def person(p, x, y, cloth, skin=P.SKIN[0], hair=P.HAIR[1], h=22, face=1, hood=False, arm=None, legs=True):
    """A standing figure with feet at (x, y). `arm` is an offset (dx, dy) the near hand reaches to from the shoulder."""
    t = Pix(W, H)
    top = y - h
    body = top + 7
    foot = y - (3 if legs else 0)
    if legs:
        t.rect(x - 2, foot, 2, 3, WD[0]), t.rect(x + 1, foot, 2, 3, WD[0])
        t.rect(x - 2 + (face < 0) * -1, y - 1, 3, 1, WD[1]), t.rect(x + 1 + (face < 0) * -1, y - 1, 3, 1, WD[1])
    for j in range(body, foot):
        hw = 3 + (j - body) * 3 // max(1, foot - body)
        t.rect(x - hw, j, 2 * hw + 1, 1, cloth[2])
        t.dot(x - hw, j, cloth[3]), t.rect(x + hw - 1, j, 2, 1, cloth[1])
    t.rect(x - 3, body + (foot - body) // 2, 7, 1, WD[1])
    t.rect(x - 2, top + 1, 5, 6, skin[2]), t.rect(x + (1 if face > 0 else -2), top + 1, 2, 6, skin[3] if face < 0 else skin[2])
    t.dot(x + face, top + 3, P.INK), t.dot(x + 2 * face + (face > 0) - (face < 0), top + 4, skin[2])
    if hood:
        t.rect(x - 3, top - 1, 7, 2, cloth[2]), t.rect(x - 3 if face > 0 else x + 1, top, 3, 8, cloth[2]), t.rect(x - 2, top - 2, 5, 1, cloth[3])
        t.rect(x - 3, top + 7, 7, 1, cloth[1])
    else:
        t.rect(x - 2, top - 1, 5, 2, hair), t.rect(x - 3 if face > 0 else x + 2, top, 2, 5, hair)
    if arm:
        dx, dy = arm
        t.line(x + face, body + 2, x + dx, body + 2 + dy, cloth[3], 2)
        t.rect(x + dx, body + 2 + dy, 2, 2, skin[3])
    p.paste(outline(t.img))


def lantern(p, x, y):
    p.rect(x - 1, y - 1, 3, 1, P.INK), p.rect(x - 1, y, 3, 4, P.WINDOW_LIT[1]), p.dot(x, y + 1, P.WINDOW_LIT[2]), p.rect(x - 1, y + 4, 3, 1, P.INK)


def flame(p, x, y, h, w):
    """A ragged tongue rooted at (x, y)."""
    for scale, c in ((1, F[2]), (0.72, F[3]), (0.45, F[4]), (0.22, F[5])):
        n = int(h * scale)
        for j in range(n):
            t = j / max(1, n)
            half = w * scale * (1 - t) ** 0.8
            bend = math.sin(j * 0.55 + x) * 1.4 * t
            for i in range(-int(half + 1), int(half + 1) + 1):
                if abs(i - bend) <= half:
                    p.dot(x + i, y - j, c)


def refugees():
    p = Pix(W, H)
    bands(p, [ST[1], ST[2], ST[2], ST[3], P.PLASTER[1], P.PLASTER[2]], 0, 44)
    hill(p, 36, 3, 14, 1, P.PINE[1], P.PINE[2])
    rnd = random.Random(1)
    for x in range(2, 56, 6):
        pine(p, x, 38 + rnd.randint(-1, 2), rnd.randint(7, 12), P.PINE[0], P.PINE[2])
    p.rect(0, 46, W, 18, P.EARTH[2])
    for _ in range(60):
        x, y = rnd.randrange(W), rnd.randrange(47, H)
        p.rect(x, y, rnd.randint(2, 5), 1, rnd.choice([P.EARTH[1], P.EARTH[3], P.EARTH[1]]))
    # The town wall and its open gate, warm inside.
    p.rect(60, 14, 36, 36, ST[2])
    for y in range(18, 50, 5):
        p.rect(60, y, 36, 1, ST[1])
        for x in range(60 + (y // 5 % 2) * 4, 96, 8):
            p.rect(x, y - 4, 1, 4, ST[1])
    p.rect(60, 14, 36, 1, ST[4]), p.rect(60, 14, 1, 36, ST[4]), p.rect(59, 14, 1, 36, P.INK)
    for x in range(59, 96, 7):
        p.rect(x, 9, 5, 5, ST[2]), p.rect(x, 9, 5, 1, ST[4]), p.rect(x + 4, 9, 1, 5, ST[1]), p.rect(x, 8, 5, 1, P.INK), p.rect(x - 1, 9, 1, 5, P.INK), p.rect(x + 5, 9, 1, 5, P.INK), p.rect(x + 6, 13, 1, 1, P.INK)
    p.ell(79, 33, 10, 11, P.INK), p.rect(69, 33, 21, 17, P.INK)
    p.ell(79, 33, 8.6, 9.6, G[1]), p.rect(71, 33, 17, 17, G[1])
    p.ell(79, 35, 6, 8, G[2]), p.rect(74, 35, 11, 15, G[2]), p.rect(77, 36, 5, 14, G[3])
    for x in range(71, 88, 4):
        p.rect(x, 24, 1, 6 + abs(x - 79) // 3, P.INK)
    for x in (66, 92):
        lantern(p, x, 26)
    light(p, 79, 52, 20, {P.EARTH[2]: P.EARTH[4], P.EARTH[1]: P.EARTH[3], P.EARTH[3]: P.EARTH[5]}, 0.45)
    # Three generations, with everything they own.
    person(p, 55, 57, P.CLOTH_RED, h=23, hood=True)
    person(p, 40, 59, P.ROOF_BLUE, skin=P.SKIN[1], hair=P.HAIR[0], h=24)
    person(p, 29, 59, P.ROOF_THATCH, h=15, hair=P.HAIR[2])
    person(p, 14, 58, P.PINE, hair=P.HAIR[5], h=21, hood=True, arm=(6, 3))
    p.line(21, 40, 21, 58, WD[3]), p.line(22, 40, 22, 58, WD[1])
    t = Pix(W, H)
    t.ell(33, 44, 4, 5, P.PLASTER[2]), t.ell(32, 43, 2.4, 3, P.PLASTER[3]), t.rect(31, 39, 5, 1, WD[2])
    t.ell(48, 45, 3, 4, WD[2]), t.dot(47, 43, WD[4])
    p.paste(outline(t.img))
    for _ in range(46):  # thin rain
        x, y = rnd.randrange(W), rnd.randrange(H - 6)
        p.line(x, y, x - 1, y + 3, ST[4])
    return p


def harvest_festival():
    p = Pix(W, H)
    bands(p, [P.MAGIC[1], P.BLOSSOM[1], P.BLOSSOM[2], P.AUTUMN[3], P.AUTUMN[4]], 0, 42)
    hill(p, 36, 3, 11, 0, P.AUTUMN[1], P.AUTUMN[2])
    cottage(p, 6, 41, 17, 8, P.ROOF_RED), cottage(p, 70, 40, 19, 9, P.ROOF_THATCH, windows=3)
    p.rect(0, 41, W, 23, P.EARTH[3])
    rnd = random.Random(2)
    for _ in range(70):
        p.rect(rnd.randrange(W), rnd.randrange(42, H), rnd.randint(1, 4), 1, rnd.choice([P.EARTH[2], P.EARTH[4]]))
    light(p, 48, 52, 26, {P.EARTH[3]: P.EARTH[4], P.EARTH[2]: P.EARTH[3], P.EARTH[4]: P.EARTH[5]}, 0.4)
    # Strings of lanterns.
    for x0, x1, dip in ((3, 48, 9), (48, 93, 9)):
        for x in range(x0, x1 + 1):
            t = (x - x0) / (x1 - x0)
            y = round(8 + dip * 4 * t * (1 - t))
            p.dot(x, y, P.INK)
            if (x - x0) % 9 == 4:
                p.rect(x - 1, y + 1, 3, 4, [P.CLOTH_RED[3], G[4], P.FOLIAGE[4]][x // 9 % 3]), p.dot(x - 1, y + 2, P.PLASTER[5])
    for x in (2, 48, 93):
        p.rect(x - 1, 6, 2, 38, WD[1]), p.dot(x - 1, 6, WD[3])
    # Dancers, a fiddler and the feast.
    person(p, 40, 58, P.ROOF_BLUE, h=22, arm=(7, -4)), person(p, 56, 58, P.CLOTH_RED, skin=P.SKIN[2], hair=P.HAIR[0], h=21, face=-1, arm=(-8, -4))
    person(p, 25, 55, P.FOLIAGE, h=20, hair=P.HAIR[4], arm=(5, 0))
    t = Pix(W, H)
    t.ell(30, 43, 2.2, 1.6, WD[3]), t.line(31, 41, 35, 39, WD[1]), t.line(27, 40, 33, 46, P.PLASTER[4])
    t.rect(68, 48, 26, 3, WD[3]), t.rect(68, 48, 26, 1, WD[5]), t.rect(70, 51, 3, 9, WD[1]), t.rect(89, 51, 3, 9, WD[1])
    t.ell(74, 45, 4, 3, P.AUTUMN[3]), t.rect(73, 41, 2, 2, P.FOLIAGE[2]), t.line(72, 43, 72, 47, P.AUTUMN[2]), t.line(76, 43, 76, 47, P.AUTUMN[2])
    t.ell(83, 46, 4, 2, P.ROOF_THATCH[3]), t.rect(81, 45, 4, 1, P.ROOF_THATCH[4]), t.rect(89, 44, 4, 4, G[3]), t.rect(89, 43, 4, 1, P.PLASTER[5])
    t.rect(2, 48, 14, 12, P.ROOF_THATCH[3]), t.rect(2, 48, 14, 1, P.ROOF_THATCH[5]), t.rect(5, 48, 1, 12, WD[1]), t.rect(12, 48, 1, 12, WD[1])
    for x, y in ((3, 51), (8, 53), (9, 57), (14, 50), (7, 50), (3, 56), (14, 56)):
        t.rect(x, y, 2, 1, P.ROOF_THATCH[2])
    p.paste(outline(t.img))
    return p


def plague():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.DEEP[0], P.MAGIC[0], P.PINE[1], P.PINE[2]], 0, 46)
    p.ell(18, 11, 6, 6, P.MARSH[5]), p.ell(16, 10, 4, 4, P.PLASTER[4])
    # Leaning houses, shutters closed, marked doors.
    for x, w, h, roof in ((-4, 28, 28, P.ROOF_BLUE), (68, 32, 32, P.MAGIC)):
        y = 50
        p.rect(x, y - h, w, h, P.PLASTER[0]), p.rect(x + w - 3, y - h, 3, h, P.INK_SOFT), p.rect(x, y - h, 1, h, P.PLASTER[1])
        for bx in range(x, x + w, 9):
            p.rect(bx, y - h, 2, h, WD[0])
        p.rect(x, y - h + 13, w, 2, WD[0])
        for j in range(10):
            p.rect(x - 3 + j, y - h - j, w + 6 - 2 * j, 1, roof[1] if j % 3 else roof[0])
        p.rect(x - 3, y - h + 1, w + 6, 1, P.INK)
    for x, y in ((11, 38), (80, 37)):
        p.rect(x - 1, y - 1, 9, 14, P.INK), p.rect(x, y, 7, 13, WD[1]), p.rect(x + 3, y, 1, 13, WD[0])
        for i in range(5):
            p.dot(x + 1 + i, y + 3 + i, P.CLOTH_RED[3]), p.dot(x + 5 - i, y + 3 + i, P.CLOTH_RED[3]), p.dot(x + 2 + i, y + 3 + i, P.CLOTH_RED[2])
    window(p, 14, 26, 4, 4), p.rect(16, 26, 1, 4, WD[0]), p.rect(84, 23, 5, 5, P.INK), p.rect(75, 23, 4, 5, P.INK)
    p.rect(0, 50, W, 14, ST[0])
    rnd = random.Random(3)
    for y in range(51, H, 3):
        for x in range((y % 2) * 3, W, 6):
            p.rect(x + rnd.randint(0, 1), y, 4, 2, ST[1])
    light(p, 62, 54, 17, {ST[0]: P.EARTH[1], ST[1]: P.EARTH[3], P.PLASTER[0]: P.PLASTER[1], P.PINE[2]: P.PINE[3]}, 0.7)
    # The doctor: broad hat, long beak, lantern held out.
    t = Pix(W, H)
    black = [P.INK, P.INK_SOFT, ST[0], ST[1]]
    t.poly([(41, 26), (52, 26), (57, 58), (36, 58)], black[1])
    t.poly([(41, 26), (44, 26), (42, 58), (36, 58)], black[3])
    t.line(48, 30, 50, 57, black[2])
    t.ell(47, 21, 4, 5, WD[2]), t.poly([(49, 19), (60, 26), (49, 25)], WD[2]), t.line(50, 20, 60, 26, WD[4])
    t.rect(47, 19, 3, 3, G[2]), t.dot(48, 20, G[5]), t.dot(47, 19, G[4])
    t.rect(38, 14, 18, 2, black[2]), t.rect(38, 14, 18, 1, black[3]), t.rect(42, 8, 9, 6, black[2]), t.rect(42, 8, 1, 6, black[3]), t.rect(42, 12, 9, 1, P.CLOTH_RED[1])
    t.line(48, 31, 60, 37, black[3], 3), t.rect(60, 38, 3, 2, WD[1])
    p.paste(outline(t.img))
    p.rect(62, 40, 1, 3, P.INK), lantern(p, 62, 43)
    for cx, cy, r in ((8, 58, 12), (30, 61, 14), (74, 60, 14), (92, 57, 9)):  # creeping mist
        for x in range(cx - r, cx + r + 1):
            for y in range(cy - 3, cy + 3):
                if 0 <= x < W and y < H and ((x - cx) / r) ** 2 + ((y - cy) / 3) ** 2 < 1 and (x + y) % 2:
                    p.dot(x, y, P.MARSH[4])
    return p


def wandering_scholar():
    p = Pix(W, H)
    bands(p, [P.ROOF_BLUE[3], P.ROOF_BLUE[4], P.BLOSSOM[4], P.AUTUMN[5], P.AUTUMN[4]], 0, 40)
    p.ell(70, 27, 8, 8, P.PLASTER[5])
    hill(p, 30, 4, 12, 2, P.MAGIC[2], P.MAGIC[3]), hill(p, 35, 3, 9, 4, P.PINE[3], P.PINE[4])
    tower(p, 80, 37, 6, 13, P.ROOF_RED), cottage(p, 67, 38, 11, 5, P.ROOF_RED, chimney=False), cottage(p, 86, 39, 11, 5, P.ROOF_BLUE, chimney=False)
    hill(p, 41, 2, 13, 1, P.GRASS[2], P.GRASS[4])
    rnd = random.Random(4)
    for y in range(41, H):  # the road
        t = (y - 41) / 23
        cx, hw = 72 - 34 * t ** 0.8 + 5 * math.sin(t * 5), 2 + 15 * t
        p.rect(round(cx - hw), y, round(2 * hw), 1, P.EARTH[4]), p.dot(round(cx - hw), y, P.EARTH[5]), p.rect(round(cx + hw) - 1, y, 2, 1, P.EARTH[2])
    for _ in range(24):
        x, y = rnd.randrange(W), rnd.randrange(44, H)
        if p.px[x, y] == P.GRASS[2]:
            p.line(x, y, x, y - 2, P.GRASS[4]), p.dot(x + 1, y, P.GRASS[1])
            if rnd.random() < 0.4:
                p.dot(x, y - 3, rnd.choice([P.CLOTH_RED[4], P.PLASTER[5], G[4]]))
    # The traveller, bent under a tower of books and scrolls.
    t = Pix(W, H)
    t.rect(20, 25, 12, 20, WD[2]), t.rect(20, 25, 1, 20, WD[4])
    for i, c in enumerate((P.CLOTH_RED, P.ROOF_BLUE, P.FOLIAGE, P.ROOF_THATCH, P.MAGIC)):
        t.rect(21 - i % 2, 26 + i * 4, 11, 3, c[2]), t.rect(21 - i % 2, 26 + i * 4, 11, 1, c[3]), t.rect(22, 27 + i * 4, 1, 1, G[4])
    for x, y in ((22, 20), (26, 18), (30, 21)):
        t.rect(x, y, 3, 6, P.PLASTER[4]), t.rect(x + 2, y, 1, 6, P.PLASTER[2]), t.rect(x, y + 3, 3, 1, P.CLOTH_RED[2])
    robe = P.WATER
    t.poly([(33, 29), (42, 29), (46, 58), (29, 58)], robe[2]), t.poly([(33, 29), (35, 29), (33, 58), (29, 58)], robe[3]), t.poly([(41, 32), (43, 32), (46, 58), (42, 58)], robe[1])
    t.rect(32, 43, 12, 2, WD[1]), t.line(33, 30, 36, 42, WD[3])
    t.rect(35, 19, 8, 9, P.SKIN[1][2]), t.rect(41, 21, 2, 6, P.SKIN[1][3]), t.dot(41, 22, P.INK), t.dot(43, 24, P.SKIN[1][2])
    t.poly([(38, 26), (44, 26), (44, 32), (42, 38), (39, 32)], P.PLASTER[4]), t.line(43, 28, 42, 36, P.PLASTER[2])
    t.rect(30, 18, 18, 2, P.ROOF_THATCH[3]), t.rect(30, 18, 18, 1, P.ROOF_THATCH[4]), t.poly([(35, 17), (39, 12), (42, 17)], P.ROOF_THATCH[3]), t.line(35, 17, 39, 12, P.ROOF_THATCH[4])
    t.line(38, 33, 50, 38, robe[3], 3), t.rect(50, 38, 3, 3, P.SKIN[1][3])
    t.line(52, 22, 52, 59, WD[3]), t.line(53, 22, 53, 59, WD[1]), t.ell(52.5, 21, 2, 2, G[3])
    t.rect(30, 58, 5, 2, WD[1]), t.rect(40, 58, 6, 2, WD[1])
    p.paste(outline(t.img))
    return p


def merchant_offer():
    p = Pix(W, H)
    # Inside a striped tent.
    for x in range(W):
        c = P.CLOTH_RED if ((x + (48 - x) // 6) // 8) % 2 else P.ROOF_THATCH
        p.rect(x, 0, 1, H, c[1])
        p.rect(x, 0, 1, 10 + abs(x - 48) // 7, c[0])
    p.rect(0, 48, W, 16, WD[0])
    for y in range(50, H, 4):
        p.rect(0, y, W, 1, WD[1])
    light(p, 30, 26, 22, {P.CLOTH_RED[1]: P.CLOTH_RED[2], P.ROOF_THATCH[1]: P.ROOF_THATCH[3], P.CLOTH_RED[0]: P.CLOTH_RED[1], P.ROOF_THATCH[0]: P.ROOF_THATCH[1]})
    p.rect(30, 0, 1, 14, P.INK)
    t = Pix(W, H)
    t.rect(27, 14, 7, 1, G[2]), t.rect(28, 15, 5, 7, P.WINDOW_LIT[1]), t.rect(29, 16, 3, 4, P.WINDOW_LIT[2]), t.rect(27, 22, 7, 1, G[2])
    # Shelves of curios.
    t.rect(4, 32, 20, 2, WD[2]), t.rect(4, 32, 20, 1, WD[4])
    t.ell(8, 28, 2.6, 3, P.WATER[3]), t.rect(7, 23, 3, 2, P.WATER[2]), t.dot(7, 27, P.WATER[5]), t.rect(13, 25, 4, 7, P.MAGIC[2]), t.rect(13, 25, 1, 7, P.MAGIC[3]), t.rect(18, 26, 4, 6, P.FOLIAGE[2]), t.rect(18, 27, 4, 1, G[3])
    # The merchant.
    silk = P.MAGIC
    t.ell(63, 47, 15, 14, silk[2]), t.ell(60, 45, 11, 11, silk[2]), t.rect(48, 47, 31, 17, silk[2])
    t.poly([(52, 38), (57, 35), (55, 60), (48, 60)], silk[3]), t.rect(74, 42, 4, 20, silk[1])
    t.poly([(59, 34), (68, 34), (66, 60), (61, 60)], P.PLASTER[4]), t.rect(65, 36, 2, 24, P.PLASTER[2]), t.rect(50, 50, 27, 3, G[3]), t.rect(50, 52, 27, 1, G[1])
    sk = P.SKIN[1]
    t.ell(63, 26, 7.5, 8, sk[2]), t.ell(61, 24, 5, 5, sk[3]), t.rect(68, 22, 2, 9, sk[1])
    for x in (59, 65):
        t.rect(x, 24, 3, 1, P.INK), t.rect(x, 25, 2, 1, P.PLASTER[5]), t.dot(x + 1, 25, P.INK), t.rect(x - 1, 22, 4, 1, P.HAIR[0])
    t.rect(62, 25, 2, 4, sk[3]), t.rect(62, 28, 3, 1, sk[1]), t.rect(57, 29, 13, 1, P.HAIR[0]), t.dot(56, 28, P.HAIR[0]), t.dot(70, 28, P.HAIR[0]), t.rect(60, 31, 6, 1, P.PLASTER[5]), t.rect(61, 34, 4, 3, P.HAIR[0])
    t.ell(63, 16, 9, 4.6, P.WATER[3]), t.line(55, 17, 66, 12, P.WATER[4]), t.line(57, 19, 71, 14, P.WATER[2]), t.line(62, 20, 72, 17, P.WATER[2]), t.ell(62, 17, 1.6, 1.8, P.CLOTH_RED[3]), t.dot(62, 16, P.CLOTH_RED[5])
    t.line(52, 42, 42, 44, silk[3], 4), t.ell(41, 44, 3, 2.4, sk[3])
    for x, y in ((39, 43), (41, 42), (43, 43)):
        t.dot(x, y, G[4])
    # The crate, no questions asked.
    t.line(20, 46, 15, 30 + 6, WD[3], 2), t.rect(11, 34, 8, 4, P.METAL[3]), t.rect(11, 34, 8, 1, P.METAL[5])
    t.line(27, 46, 31, 34, WD[3], 2), t.poly([(29, 32), (36, 34), (35, 39), (30, 36)], P.METAL[3]), t.line(29, 32, 36, 34, P.METAL[5])
    t.rect(23, 34, 2, 12, P.METAL[4]), t.rect(24, 34, 1, 12, P.METAL[2])
    p.paste(outline(t.img))
    t = Pix(W, H)
    t.rect(10, 45, 28, 15, WD[3]), t.rect(10, 45, 28, 1, WD[5]), t.rect(10, 50, 28, 1, WD[1]), t.rect(10, 55, 28, 1, WD[1])
    t.rect(10, 45, 3, 15, WD[4]), t.rect(35, 45, 3, 15, WD[2]), t.line(13, 58, 34, 47, WD[2], 2)
    p.paste(outline(t.img))
    return p


def fire():
    p = Pix(W, H)
    bands(p, [P.DEEP[0], P.FIRE[0], P.FIRE[0], P.FIRE[1], P.FIRE[1], P.FIRE[2]], 0, 46)
    rnd = random.Random(6)
    for cx, cy, r in ((66, 6, 11), (52, 3, 9), (80, 10, 9), (38, 0, 8), (60, 16, 7)):  # smoke
        p.ell(cx, cy, r, r * 0.7, P.INK_SOFT)
        p.ell(cx - 2, cy + 2, r * 0.6, r * 0.35, P.FIRE[0])
    cottage(p, 2, 45, 22, 11, P.ROOF_BLUE, windows=3)
    p.rect(0, 45, W, 19, WD[0])
    light(p, 62, 50, 42, {WD[0]: WD[1]}, 0.6), light(p, 62, 48, 28, {WD[1]: WD[2]}, 0.5), light(p, 62, 47, 18, {WD[2]: P.AUTUMN[2]}, 0.4)
    for x, w, h in ((40, 26, 15), (70, 24, 13)):  # burning row
        y = 47
        p.rect(x, y - h, w, h, WD[1]), p.rect(x, y - h, 2, h, F[2])
        for bx in range(x, x + w, 6):
            p.rect(bx, y - h, 1, h, P.INK)
        for wx in range(x + 4, x + w - 4, 8):
            p.rect(wx, y - h + 4, 4, 5, F[3]), p.rect(wx + 1, y - h + 5, 2, 4, F[5])
        for j in range(8):
            p.rect(x - 2 + j, y - h - j, w + 4 - 2 * j, 1, P.INK if j % 2 else WD[0])
        for i in range(5):
            flame(p, x + 1 + i * (w - 2) // 4, y - h - 1 - 3 * (i in (1, 2, 3)), rnd.randint(11, 21), rnd.randint(3, 5))
    for _ in range(38):
        p.dot(rnd.randrange(24, W), rnd.randrange(34), rnd.choice([F[3], F[4]]))
    # The bucket line.
    person(p, 12, 60, P.ROOF_BLUE, h=21, arm=(7, 2), hair=P.HAIR[1]), person(p, 28, 61, P.FOLIAGE, h=22, skin=P.SKIN[1], arm=(8, 0), hair=P.HAIR[0])
    person(p, 46, 60, P.CLOTH_RED, h=21, arm=(6, -5), hair=P.HAIR[4])
    t = Pix(W, H)
    for x, y in ((20, 53), (37, 52), (53, 42)):
        t.rect(x, y, 5, 4, ST[3]), t.rect(x, y, 5, 1, P.WATER[4]), t.rect(x + 4, y, 1, 4, ST[1])
    p.paste(outline(t.img))
    p.dots([(58, 41), (60, 40), (61, 42), (63, 41), (57, 40), (64, 43)], P.WATER[5])
    # The bell is ringing.
    p.rect(3, 14, 12, 2, WD[1]), p.rect(4, 16, 1, 20, WD[1]), p.rect(13, 16, 1, 20, WD[1])
    t = Pix(W, H)
    t.rect(8, 17, 3, 1, G[2]), t.rect(7, 18, 5, 3, G[3]), t.rect(6, 21, 7, 2, G[3]), t.rect(7, 18, 1, 4, G[5]), t.rect(11, 18, 1, 4, G[1]), t.dot(10, 23, G[1])
    p.paste(outline(t.img))
    return p


def bandit_toll():
    p = Pix(W, H)
    bands(p, [P.PINE[4], P.PINE[4], P.MEADOW[4], P.MEADOW[5]], 0, 40)
    rnd = random.Random(7)
    for x in range(-2, 100, 7):
        pine(p, x, 42, rnd.randint(22, 34), P.PINE[3], P.PINE[4])
    for x in (0, 9, 18, 27, 66, 75, 86, 95):
        pine(p, x, 46, rnd.randint(28, 38), P.PINE[1], P.PINE[2])
    p.rect(0, 44, W, 20, P.FOLIAGE[1])
    for y in range(42, H):
        t = (y - 42) / 22
        p.rect(round(47 - 5 - 24 * t), y, round(10 + 48 * t), 1, P.EARTH[3])
        p.rect(round(47 - 5 - 24 * t), y, 2, 1, P.EARTH[4]), p.rect(round(47 - 5 + 3 - 24 * t) + round(4 + 48 * t), y, 2, 1, P.EARTH[2])
    for _ in range(30):
        x, y = rnd.randrange(W), rnd.randrange(46, H)
        if p.px[x, y] == P.FOLIAGE[1]:
            p.line(x, y, x + rnd.choice([-1, 1]), y - 3, P.FOLIAGE[2])
        else:
            p.rect(x, y, 3, 1, P.EARTH[2])
    # Trunks and the rope between them.
    for x in (12, 79):
        t = Pix(W, H)
        t.rect(x, 0, 7, 56, WD[1]), t.rect(x, 0, 2, 56, WD[2]), t.rect(x + 5, 0, 2, 56, WD[0]), t.rect(x - 2, 54, 11, 3, WD[1])
        for y in range(3, 52, 7):
            t.rect(x + 2 + y % 3, y, 1, 4, WD[0])
        p.paste(outline(t.img))
    person(p, 34, 55, P.CLOTH_RED, h=25, hair=P.HAIR[0], arm=(-6, 0)), person(p, 62, 56, P.WOOD, h=26, skin=P.SKIN[1], hair=P.HAIR[4], face=-1, arm=(-8, 3))
    t = Pix(W, H)
    for x in range(18, 80):
        y = round(39 + 26 * (x - 18) * (79 - x) / 61 ** 2)
        t.rect(x, y, 1, 2, P.ROOF_THATCH[4] if x % 3 else P.ROOF_THATCH[2])
    for y in (37, 39):
        t.rect(11, y, 9, 1, P.ROOF_THATCH[3]), t.rect(78, y, 9, 1, P.ROOF_THATCH[3])
    # Masks, an axe on the shoulder and an open purse.
    p.paste(outline(t.img))
    p.rect(33, 34, 4, 3, P.INK_SOFT), p.rect(60, 34, 4, 3, P.CLOTH_RED[2]), p.rect(32, 29, 5, 1, P.CLOTH_RED[2]), p.rect(31, 30, 1, 3, P.CLOTH_RED[2])
    t = Pix(W, H)
    t.line(28, 24, 28, 50, WD[3], 1), t.line(29, 24, 29, 50, WD[1]), t.poly([(21, 23), (28, 25), (28, 32), (21, 34)], P.METAL[3]), t.line(21, 23, 21, 34, P.METAL[5])
    t.ell(54, 44, 3, 3, WD[3]), t.rect(52, 41, 5, 1, G[3]), t.dot(54, 44, G[4])
    p.paste(outline(t.img))
    for x in (24, 70, 48):
        bough(p, x, -1, 11, rnd, P.PINE[0], P.FOLIAGE[1], P.FOLIAGE[2])
    return p


def old_tree():
    p = Pix(W, H)
    bands(p, [P.ROOF_BLUE[3], P.ROOF_BLUE[4], P.ROOF_BLUE[5], P.MEADOW[5]], 0, 46)
    hill(p, 41, 3, 15, 0, P.GRASS[3], P.GRASS[4])
    cottage(p, 3, 44, 14, 7, P.ROOF_RED), cottage(p, 80, 44, 14, 7, P.ROOF_THATCH)
    hill(p, 47, 1.5, 12, 2, P.GRASS[2], P.GRASS[4])
    rnd = random.Random(8)
    # Trunk with spreading roots.
    for y in range(18, 56):
        t = (y - 18) / 38
        hw = 6 + 1.5 * (1 - t) + 9 * t ** 5
        p.rect(round(47 - hw) - 1, y, round(2 * hw) + 3, 1, P.INK)
        p.rect(round(47 - hw), y, round(2 * hw) + 1, 1, WD[2]), p.rect(round(47 - hw), y, 3, 1, WD[3]), p.rect(round(47 + hw * 0.4), y, round(hw * 0.6) + 1, 1, WD[1])
    for x, y, n in ((44, 24, 9), (49, 30, 12), (45, 40, 9), (51, 46, 7), (42, 48, 6)):
        p.line(x, y, x + (x > 46), y + n, WD[1])
    p.ell(47, 37, 2.4, 3.2, WD[0]), p.ell(47.5, 37.5, 1.3, 2, P.INK)  # a hollow
    for x0, y0, x1, y1 in ((44, 26, 26, 14), (50, 26, 68, 13)):
        for k in range(3):
            p.line(x0, y0 + k, x1, y1 + k, WD[1 + (k == 0)])
    for i in range(64):
        a, d = i * 2.4, math.sqrt(i / 64)
        x, y = 47 + 37 * d * math.cos(a), 12 + 13 * d * math.sin(a)
        bough(p, x, y, rnd.randint(5, 8), rnd, P.FOLIAGE[1], P.FOLIAGE[2], P.FOLIAGE[3] if y > 10 else P.FOLIAGE[4])
    for x in (17, 24, 32, 62, 70, 77):  # ribbons tied by the villagers
        y = max(yy for yy in range(40) if p.px[x, yy] in P.FOLIAGE) + 1
        p.rect(x, y, 1, 6, [P.CLOTH_RED[3], G[4], P.BLOSSOM[4], P.ROOF_BLUE[4]][x % 4]), p.dot(x + 1, y + 5, P.PLASTER[5])
    for x, y in ((8, 53), (22, 58), (31, 51), (74, 59), (88, 54), (60, 60), (41, 61)):
        p.line(x, y, x, y - 2, P.GRASS[4]), p.dot(x, y - 3, rnd.choice([P.CLOTH_RED[4], P.PLASTER[5], G[4]]))
    person(p, 73, 58, P.CLOTH_RED, h=22, face=-1, hair=P.HAIR[4]), person(p, 21, 57, P.ROOF_BLUE, h=15, hair=P.HAIR[3], arm=(6, -3))
    t = Pix(W, H)  # the axe, not yet raised
    t.line(79, 38, 79, 58, WD[3]), t.line(80, 38, 80, 58, WD[1]), t.poly([(80, 37), (87, 36), (87, 45), (80, 42)], P.METAL[3]), t.line(87, 36, 87, 45, P.METAL[5])
    # String and stakes marking the new street.
    for x in (60, 92):
        t.rect(x, 50, 2, 9, WD[4]), t.rect(x, 50, 2, 1, P.CLOTH_RED[3])
    p.paste(outline(t.img))
    p.line(62, 52, 91, 52, P.PLASTER[4])
    return p


SCENES = {f.__name__: f for f in (refugees, harvest_festival, plague, wandering_scholar, merchant_offer, fire, bandit_toll, old_tree)}


def add_all(atlas, scale2):
    for name, draw in SCENES.items():
        atlas.add(f"dilemma/{name}", scale2(draw().img))
