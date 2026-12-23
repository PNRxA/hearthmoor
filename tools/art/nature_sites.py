"""Places for expeditions, as they stand on the map: a fallen hall, a cave, a wreck, a shrine, an old tower and a barrow. Each has
a second picture for when nothing is left in it."""

import random

import palette as P
from lib import canvas
from ui_kit import Pix, outline

W, H = 36, 34
ST, E, G, WD, R, S = P.STONE, P.EARTH, P.GRASS, P.WOOD, P.ROOF_RED, P.SNOW
SHADOW = P.INK_SOFT[:3] + (84,)


def courses(p, x, y, w, h, c=ST, seed=1):
    rnd = random.Random(seed * 7 + x)
    p.rect(x, y, w, h, c[3])
    for j in range(0, h, 3):
        p.rect(x, y + j + 2, w, 1, c[2])
        for i in range((j % 2) * 2 + 1, w, 5):
            p.dot(x + i, y + j, c[2]), p.dot(x + i, y + j + 1, c[2])
            if rnd.random() < 0.3:
                p.dot(x + i + 1, y + j, c[4])
    p.rect(x, y, 1, h, c[4]), p.rect(x + w - 1, y, 1, h, c[1]), p.rect(x, y, w, 1, c[5])


def moss(p, *at):
    for x, y in at:
        p.dot(x, y, G[3]), p.dot(x + 1, y, G[4]), p.dot(x, y + 1, G[2])


def rubble(p, *at):
    for x, y in at:
        p.rect(x, y, 3, 2, ST[3]), p.rect(x, y, 3, 1, ST[4]), p.dot(x + 2, y + 1, ST[2])


def fallen_hall(spent):
    p = Pix(W, H)
    courses(p, 5, 9, 26, 12, seed=2)
    p.rect(5, 9, 5, 3, P.CLEAR), p.rect(19, 9, 8, 6, P.CLEAR), p.rect(17, 9, 2, 3, P.CLEAR)
    p.rect(12, 13, 4, 5, P.INK), p.rect(12, 12, 4, 1, ST[5])
    courses(p, 4, 18, 5, 11, seed=3), courses(p, 27, 14, 5, 15, seed=4), courses(p, 9, 25, 6, 4, seed=5), courses(p, 21, 24, 6, 5, seed=6)
    p.poly([(5, 13), (11, 6), (12, 9), (7, 14)], R[2]), p.line(5, 13, 11, 6, R[4])
    p.rect(15, 24, 6, 5, P.INK if not spent else E[1])
    if not spent:
        p.rect(16, 25, 4, 4, P.WINDOW_LIT[0]), p.rect(17, 26, 2, 3, P.WINDOW_LIT[2])
    rubble(p, (10, 29), (23, 30), (2, 28)), moss(p, (6, 20), (29, 17), (14, 11), (24, 27), (28, 24))
    return p


def deep_cave(spent):
    p = Pix(W, H)
    p.poly([(2, 30), (4, 19), (9, 10), (17, 5), (25, 8), (31, 17), (34, 30)], ST[2])
    p.poly([(4, 28), (6, 18), (10, 11), (17, 6), (20, 9), (13, 15), (9, 28)], ST[3]), p.poly([(10, 12), (17, 6), (19, 8), (12, 14)], ST[4])
    p.line(26, 12, 29, 20, ST[1]), p.line(29, 20, 28, 27, ST[1]), p.line(8, 18, 10, 24, ST[2])
    p.ell(18, 25, 7, 8, P.INK), p.rect(11, 25, 15, 6, P.INK)
    p.poly([(13, 17), (14, 22), (16, 17)], ST[2]), p.poly([(20, 17), (21, 23), (23, 18)], ST[2])
    if spent:
        p.poly([(11, 30), (13, 23), (19, 20), (24, 24), (26, 30)], ST[2]), rubble(p, (13, 26), (17, 23), (20, 27), (15, 28), (22, 25))
    else:
        for x in (14, 20):
            p.dot(x, 26, P.GOLD[4]), p.dot(x + 1, 26, P.GOLD[4])
    moss(p, (7, 14), (16, 5), (25, 8), (30, 18), (4, 27)), rubble(p, (3, 29), (28, 29))
    return p


def wreck(spent):
    p = Pix(W, H)
    p.poly([(2, 18), (7, 21), (28, 23), (34, 15), (31, 29), (6, 30)], WD[2])
    for i in range(3):
        p.line(5, 23 + i * 3, 30, 25 + i * 2, WD[1])
    p.line(2, 18, 7, 21, WD[4]), p.line(7, 21, 28, 23, WD[4]), p.line(28, 23, 34, 15, WD[4])
    p.poly([(12, 24), (19, 25), (18, 29), (11, 29)], P.INK)
    for x in (12, 15, 18):
        p.line(x, 24, x, 29, WD[3])
    p.line(16, 22, 24, 2, WD[3], 2), p.line(12, 9, 28, 14, WD[2])
    if spent:
        p.poly([(24, 22), (28, 23), (27, 28), (23, 28)], P.INK)
    else:
        p.poly([(14, 10), (26, 14), (23, 20), (18, 18), (15, 19)], P.PLASTER[4]), p.line(15, 13, 24, 16, R[2]), p.rect(27, 16, 2, 3, P.WINDOW_LIT[1]), p.dot(27, 16, P.WINDOW_LIT[2])
    for x in range(1, 35, 5):
        p.rect(x, 30 + x % 2, 4, 1, P.SAND[4])
    return p


def hill_shrine(spent):
    p = Pix(W, H)
    p.ell(18, 27, 16, 5.6, G[2]), p.ell(17, 25.6, 14, 4, G[3])
    for i in range(3):
        p.rect(14 - i, 25 + i * 2, 8 + i * 2, 2, ST[4]), p.rect(14 - i, 25 + i * 2, 8 + i * 2, 1, ST[5])
    p.rect(10, 13, 16, 12, ST[1] if spent else P.PLASTER[1])
    for x in (9, 14, 20, 25):
        p.rect(x, 12, 2, 13, P.PLASTER[4]), p.rect(x + 1, 12, 1, 13, P.PLASTER[2])
    if spent:
        p.poly([(5, 13), (12, 8), (15, 13)], R[2]), p.line(5, 13, 12, 8, R[4]), p.rect(20, 9, 2, 5, P.CLEAR), rubble(p, (26, 24), (5, 25))
    else:
        p.poly([(5, 13), (18, 3), (31, 13)], R[2]), p.line(5, 13, 18, 3, R[4]), p.line(18, 3, 31, 13, R[1]), p.rect(5, 12, 26, 1, R[1]), p.rect(17, 1, 2, 3, P.GOLD[4])
        p.rect(16, 17, 4, 8, P.WINDOW_LIT[1]), p.rect(17, 18, 2, 7, P.WINDOW_LIT[2])
    moss(p, (7, 27), (28, 26), (4, 26))
    return p


def old_tower(spent):
    p = Pix(W, H)
    courses(p, 11, 7, 14, 23, seed=9)
    p.rect(9, 28, 18, 3, ST[2]), p.rect(9, 28, 18, 1, ST[4])
    for x in (10, 15, 20, 24):
        p.rect(x, 3, 3, 4, ST[3]), p.rect(x, 3, 3, 1, ST[5])
    p.rect(20, 3, 7, 9 if spent else 5, P.CLEAR), p.poly([(20, 12), (24, 9), (25, 14), (20, 14)], ST[2])
    p.rect(15, 23, 5, 7, P.INK), p.rect(16, 22, 3, 1, P.INK), p.rect(14, 22, 1, 8, ST[5])
    p.rect(16, 11, 3, 4, P.INK)
    if not spent:
        p.rect(16, 12, 3, 3, P.WINDOW_LIT[1]), p.dot(17, 12, P.WINDOW_LIT[2])
    p.line(22, 17, 20, 26, ST[1]), moss(p, (12, 26), (13, 18), (22, 28), (11, 9), (23, 20), (12, 22)), rubble(p, (27, 28), (5, 29))
    return p


def barrow(spent):
    p = Pix(W, H)
    p.ell(18, 25, 17, 15, G[1]), p.ell(16, 23, 14, 12, G[2]), p.ell(14, 19, 9, 6, G[3])
    p.rect(0, 31, W, 3, P.CLEAR)
    rnd = random.Random(4)
    for _ in range(26):
        x, y = rnd.randint(5, 30), rnd.randint(13, 27)
        p.line(x, y, x, y - 1, G[4])
    p.rect(10, 18, 4, 13, ST[3]), p.rect(10, 18, 1, 13, ST[5]), p.rect(22, 18, 4, 13, ST[3]), p.rect(22, 18, 1, 13, ST[5]), p.poly([(8, 18), (9, 14), (27, 14), (28, 18)], ST[4]), p.line(9, 14, 27, 14, ST[5])
    p.rect(14, 19, 8, 12, P.INK)
    if spent:
        p.poly([(18, 31), (25, 31), (27, 21), (23, 20)], ST[2]), p.line(23, 20, 27, 21, ST[4])
    else:
        p.rect(14, 20, 8, 11, ST[2]), p.rect(14, 20, 8, 1, ST[1]), p.line(16, 24, 19, 24, P.MAGIC[4]), p.line(16, 26, 19, 28, P.MAGIC[4]), p.dot(18, 22, P.MAGIC[5])
    return p


SITES = {f.__name__: f for f in (fallen_hall, deep_cave, wreck, hill_shrine, old_tower, barrow)}


def picture(paint, spent):
    """Outlined, with a flat shadow at its foot. The tile is under the middle of it."""
    top = outline(paint(spent).img)
    out = canvas(W, H)
    for x in range(W):
        for y in range(26, H):
            if ((x - 18) / 17.5) ** 2 + ((y - 30) / 3.6) ** 2 <= 1:
                out.putpixel((x, y), SHADOW)
    out.alpha_composite(top)
    return out


def add_all(atlas):
    for name, paint in SITES.items():
        atlas.add(f"site/{name}", picture(paint, False), 10, 17)
        atlas.add(f"site/{name}/spent", picture(paint, True), 10, 17)
