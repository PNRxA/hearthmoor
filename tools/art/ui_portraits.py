"""Leader portraits, 48x48, opaque. Built from a shared face with each leader's own clothes, hair and expression."""

import random

import palette as P
from ui_kit import Pix, outline

W, G, M, F = P.WOOD, P.GOLD, P.METAL, P.FOLIAGE
JAWS = {
    "soft": [5, 6, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 7, 6, 6, 5, 4, 3],
    "square": [5, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 7, 6, 5],
    "long": [5, 6, 7, 7, 8, 8, 8, 8, 8, 8, 8, 7, 7, 7, 6, 6, 5, 5, 4, 4, 3],
    "round": [5, 6, 7, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 8, 8, 7, 6, 5],
}


def spans(p, rows, y, color, cx=24):
    """Rows of (left, right) half widths, or one number for both."""
    for j, r in enumerate(rows):
        a, b = r if isinstance(r, tuple) else (r, r)
        p.rect(cx - a, y + j, a + b, 1, color)


def face(p, sk, jaw="soft", eye=P.WOOD[1], brow=P.WOOD[0], tilt=0, mouth="smile", lips=P.CLOTH_RED[2], blush=None, white=P.PLASTER[5]):
    """A front-on head, hairline at y=14 and chin near y=33, lit from the left. `tilt` > 0 is a stern brow."""
    rows = JAWS[jaw]
    p.rect(19, 30, 10, 9, sk[1])  # neck
    p.rect(19, 33, 10, 2, sk[0])
    p.rect(15, 22, 2, 5, sk[2]), p.rect(31, 22, 2, 5, sk[1])  # ears
    p.dot(15, 24, sk[1]), p.dot(32, 24, sk[0])
    spans(p, rows, 14, sk[2])
    for j, hw in enumerate(rows):  # shade the far side, light the near one
        y = 14 + j
        p.rect(24 + hw - (3 if j > 9 else 2), y, 3 if j > 9 else 2, 1, sk[1])
        if 3 <= j <= 13:
            p.rect(24 - hw + 1, y, 3 if j < 9 else 4, 1, sk[3])
    p.rect(19, 16, 7, 2, sk[3])
    p.rect(22, 32, 4, 1, sk[3] if jaw != "round" else sk[2])
    for side in (0, 1):
        ex = 18 if side == 0 else 26
        p.rect(ex - (1 - side), 22, 5, 1, P.INK)
        p.rect(ex, 23, 4, 2, white)
        p.rect(ex + (1 if side == 0 else 1), 23, 2, 2, eye)
        p.dot(ex + 2 - side, 23, P.INK), p.dot(ex + 2 - side, 24, P.INK)
        p.rect(ex, 25, 4, 1, sk[1])
        for i in range(5):
            inner = i if side == 0 else 4 - i
            y = [20, 19, 19, 20, 21][inner] if tilt > 0 else [20, 18, 18, 18, 19][inner] if tilt < 0 else [20, 19, 19, 19, 20][inner]
            p.dot(ex - (1 - side) + i, y, brow)
            if inner and tilt >= 0 and y < 21:
                p.dot(ex - (1 - side) + i, y + 1, brow)
    p.rect(23, 21, 1, 6, sk[3])  # nose
    p.rect(24, 23, 1, 4, sk[1])
    p.rect(22, 27, 4, 1, sk[1]), p.dot(22, 27, sk[0]), p.dot(25, 27, sk[0])
    if blush:
        p.rect(17, 26, 3, 2, blush), p.rect(28, 26, 2, 2, blush)
    if mouth == "smile":
        p.rect(21, 30, 6, 1, sk[0]), p.dot(20, 29, sk[0]), p.dot(27, 29, sk[0]), p.rect(22, 31, 4, 1, lips)
    elif mouth == "smirk":
        p.rect(21, 30, 5, 1, sk[0]), p.dot(26, 29, sk[0]), p.dot(27, 28, sk[1]), p.rect(22, 29, 4, 1, lips), p.rect(22, 31, 3, 1, lips)
    elif mouth == "stern":
        p.rect(21, 30, 6, 1, sk[0]), p.dot(20, 31, sk[1]), p.dot(27, 31, sk[0]), p.rect(22, 31, 4, 1, lips)
    elif mouth == "calm":
        p.rect(21, 30, 6, 1, sk[0]), p.rect(22, 31, 4, 1, lips)


def shoulders(p, ramp, y=37, half=20):
    """A cloaked bust that runs off the bottom of the frame."""
    n = 48 - y
    rows = [min(half, 8 + j * 4) for j in range(n)]
    spans(p, rows, y, ramp[2])
    for j, hw in enumerate(rows):
        p.rect(24 - hw, y + j, 3, 1, ramp[3])
        p.rect(24 + hw - 4, y + j, 4, 1, ramp[1])


def backdrop(base, dark, light, seed, kind):
    p = Pix(48, 48, base)
    rnd = random.Random(seed)
    if kind == "leaves":
        for _ in range(26):
            x, y, c = rnd.randrange(48), rnd.randrange(40), rnd.choice([dark, dark, light])
            p.ell(x, y, 2, 1, c)
            p.dot(x + 1, y + 1, dark)
    elif kind == "domes":
        p.ell(24, 20, 17, 17, light)
        for x, r, h in ((5, 6, 34), (42, 7, 32), (13, 3, 36), (34, 3, 37)):
            p.ell(x, h, r, r, dark)
            p.rect(x - r, h, 2 * r + 1, 20, dark)
            p.rect(x, h - r - 4, 1, 5, dark)
    elif kind == "aurora":
        for x in range(48):
            y = 8 + [0, 1, 2, 3, 3, 2, 1, 0, 0, 1, 1, 0][x // 4 % 12]
            p.rect(x, y, 1, 7, light)
            p.rect(x, y + 12, 1, 4, light)
        for i in range(48):
            p.rect(i, 40 - abs(i % 24 - 12), 1, 48, dark)
    elif kind == "willow":
        p.ell(35, 11, 8, 8, light)
        for x in range(1, 48, 4):
            n = rnd.randint(8, 30)
            for y in range(n):
                p.dot(x + (y // 5) % 2, y, dark)
                if y % 3 == 1:
                    p.dot(x + 1 - 2 * (y % 2), y, dark)
    elif kind == "forge":
        p.ell(24, 30, 22, 20, light)
        for y in range(0, 48, 8):
            p.rect(0, y, 48, 1, dark)
            for x in range((y // 8 % 2) * 6, 48, 12):
                p.rect(x, y, 1, 8, dark)
        for _ in range(16):
            p.dot(rnd.randrange(48), rnd.randrange(34), P.FIRE[4])
    elif kind == "stars":
        p.ell(24, 22, 19, 19, dark)
        for _ in range(34):
            p.dot(rnd.randrange(48), rnd.randrange(40), rnd.choice([light, light, P.PLASTER[5]]))
        for x, y in ((6, 8), (41, 14)):
            for d in (-2, -1, 0, 1, 2):
                p.dot(x + d, y, P.PLASTER[5]), p.dot(x, y + d, P.PLASTER[5])
    return p


def finish(back, figure):
    back.paste(outline(figure.img))
    return back


def braid(p, x, y, n, ramp):
    for i in range(n):
        o = i % 4
        p.rect(x + (0 if o < 2 else 1), y + i, 4, 1, ramp[2])
        p.dot(x + (0 if o < 2 else 1), y + i, ramp[3])
        p.dot(x + (3 if o < 2 else 4), y + i, ramp[1])
        if o in (1, 3):
            p.rect(x + 1, y + i, 3, 1, ramp[1])


def maud():
    p, sk, linen, wool = Pix(48, 48), P.SKIN[0], P.PLASTER, P.FOLIAGE
    # Linen headscarf behind and over the head.
    p.ell(23.5, 21, 13, 14, linen[3])
    p.poly([(11, 22), (13, 40), (34, 40), (37, 22)], linen[3])
    shoulders(p, wool, 38, 21)
    face(p, sk, "round", eye=F[2], brow=P.STONE[2], mouth="smile", blush=P.SKIN[0][1])
    # Silver hair showing at the brow.
    spans(p, [6, 8, 8], 13, P.STONE[4])
    for x in (17, 20, 22, 26, 29):
        p.dot(x, 14, P.STONE[3])
        p.dot(x - 1, 15, P.STONE[3])
    p.rect(16, 16, 3, 2, P.STONE[4]), p.rect(29, 16, 3, 2, P.STONE[3])
    # Scarf: over the crown and tied under the chin.
    spans(p, [4, 7, 9, 10, 11, 11, 12], 6, linen[4])
    spans(p, [(12, 12)], 12, linen[2])
    for y in range(7, 12):
        p.rect(30 + (y - 7) // 2, y, 4, 1, linen[3])
    p.rect(11, 13, 4, 18, linen[4]), p.rect(33, 13, 4, 18, linen[3])
    p.rect(14, 14, 1, 17, linen[2]), p.rect(33, 14, 1, 17, linen[2]), p.rect(36, 14, 1, 15, linen[2])
    p.poly([(12, 30), (16, 30), (23, 36), (31, 31), (36, 30), (32, 40), (24, 43), (15, 40)], linen[4])
    p.line(16, 31, 22, 36, linen[2]), p.line(31, 32, 25, 36, linen[2]), p.line(24, 37, 24, 42, linen[2]), p.line(32, 37, 27, 41, linen[3])
    p.line(18, 38, 21, 41, linen[3])
    # Laugh lines and an oak-leaf brooch.
    p.dots([(16, 24), (31, 24), (19, 28), (28, 28)], sk[1])
    p.ell(24, 43, 3, 2, G[3]), p.dot(23, 42, G[5]), p.rect(23, 44, 3, 1, G[1])
    p.dots([(9, 44), (13, 45), (35, 44), (39, 46), (17, 46), (31, 46)], wool[4])
    return finish(backdrop(P.PINE[1], P.PINE[0], P.PINE[2], 4, "leaves"), p)


def sahl():
    p, sk = Pix(48, 48), P.SKIN[1]
    silk, veil = P.CLOTH_RED, P.AUTUMN
    # Veil falling behind.
    p.ell(23.5, 19, 13, 14, veil[2])
    p.poly([(11, 20), (8, 47), (40, 47), (36, 20)], veil[2])
    p.line(12, 24, 10, 47, veil[1]), p.line(36, 24, 38, 47, veil[1]), p.line(35, 24, 36, 47, veil[1])
    shoulders(p, silk, 39, 15)
    face(p, sk, "long", eye=P.GOLD[1], brow=P.HAIR[0], tilt=-1, mouth="smirk", lips=silk[2])
    p.dots([(16, 23), (31, 23), (15, 22), (32, 22)], P.INK)  # kohl
    # Dark hair parted at the brow.
    spans(p, [5, 7, 8], 13, P.HAIR[0])
    p.rect(16, 16, 4, 1, P.HAIR[0]), p.rect(28, 16, 4, 1, P.HAIR[0]), p.rect(16, 17, 2, 3, P.HAIR[0]), p.rect(30, 17, 2, 3, P.HAIR[0])
    # Saffron turban with folds and a jewel.
    spans(p, [4, 8, 10, 11, 12, 12, 12, 11, 10], 4, veil[3])
    p.line(13, 11, 24, 5, veil[4]), p.line(13, 10, 21, 5, veil[4]), p.line(15, 12, 28, 6, veil[2]), p.line(20, 12, 33, 8, veil[2]), p.line(27, 12, 35, 10, veil[1])
    p.line(16, 11, 26, 6, veil[4])
    p.rect(14, 12, 20, 1, veil[1])
    for x in range(14, 34, 2):
        p.dot(x, 13, G[4])
    p.ell(23.5, 9, 2, 2.4, G[2]), p.ell(23.5, 9, 1, 1.6, P.WATER[4]), p.dot(23, 8, P.WATER[5])
    p.rect(23, 1, 2, 5, P.PLASTER[4]), p.dot(24, 0, P.PLASTER[4]), p.dot(25, 1, P.PLASTER[3]), p.dot(24, 5, P.PLASTER[2])
    # Earrings and collar.
    for x in (14, 32):
        p.rect(x, 27, 2, 2, G[4]), p.rect(x, 29, 2, 2, G[2]), p.dot(x, 31, P.WATER[4])
    for j, hw in enumerate((6, 8, 9)):
        spans(p, [hw], 37 + j, G[3 - (j == 2)])
    for x in range(16, 33, 3):
        p.dot(x, 38, P.WATER[4]), p.dot(x + 1, 41, G[3]), p.dot(x + 1, 42, G[2])
    p.dot(21, 29, sk[0])  # beauty mark
    return finish(backdrop(P.SAND[2], P.SAND[1], P.SAND[3], 5, "domes"), p)


def eydis():
    p, sk, hair, fur = Pix(48, 48), P.SKIN[0], P.ROOF_THATCH, P.STONE
    p.ell(23.5, 20, 11, 13, hair[2])
    p.rect(13, 20, 22, 14, hair[1])
    shoulders(p, P.ROOF_BLUE, 38, 22)
    # Fur mantle.
    for i, x in enumerate(range(4, 45, 3)):
        y = 38 + abs(x - 24) // 6
        p.ell(x, y + 2, 3, 3, fur[4] if x < 30 else fur[3])
    for i, x in enumerate(range(3, 46, 4)):
        y = 39 + abs(x - 24) // 6
        p.line(x, y + 1, x + 1, y + 4, fur[2])
        p.dot(x + 2, y, fur[5])
    face(p, sk, "square", eye=P.ROOF_BLUE[3], brow=hair[1], tilt=1, mouth="stern", lips=P.CLOTH_RED[2])
    # Hair swept back, circlet, braids over the mantle.
    spans(p, [5, 8, 9, 10, 10, 10], 7, hair[3])
    spans(p, [(10, 10), (9, 9)], 13, hair[2])
    p.line(17, 13, 20, 8, hair[4]), p.line(15, 13, 18, 8, hair[4]), p.line(22, 13, 23, 7, hair[4])
    p.line(28, 13, 27, 8, hair[2]), p.line(31, 13, 29, 8, hair[1]), p.line(33, 13, 31, 9, hair[1])
    p.rect(14, 14, 3, 9, hair[3]), p.rect(31, 14, 3, 9, hair[2])
    p.rect(14, 15, 20, 2, M[4]), p.rect(14, 16, 20, 1, M[2]), p.rect(22, 14, 4, 4, M[4]), p.rect(23, 15, 2, 2, P.ROOF_BLUE[4])
    braid(p, 12, 23, 19, hair), braid(p, 32, 23, 19, hair)
    for x in (12, 32):
        p.rect(x, 36, 5, 2, M[4]), p.rect(x, 37, 5, 1, M[2])
    # War paint and a scar through the brow.
    p.rect(17, 26, 5, 1, P.ROOF_BLUE[3]), p.rect(26, 26, 5, 1, P.ROOF_BLUE[2]), p.rect(18, 27, 3, 1, P.ROOF_BLUE[3]), p.rect(27, 27, 3, 1, P.ROOF_BLUE[2])
    p.dots([(29, 18), (29, 19), (28, 20), (28, 21)], sk[3])
    return finish(backdrop(P.DEEP[2], P.SNOW[0], P.WATER[3], 6, "aurora"), p)


def wen():
    p, sk, hair, robe = Pix(48, 48), P.SKIN[0], [P.INK, P.HAIR[0], P.INK_SOFT, P.METAL[1]], P.WATER
    shoulders(p, robe, 37, 21)
    p.poly([(16, 37), (24, 47), (32, 37), (35, 38), (25, 48), (23, 48), (13, 38)], P.PLASTER[4])
    p.line(16, 37, 23, 46, P.PLASTER[2]), p.line(32, 38, 26, 46, P.PLASTER[2])
    p.poly([(18, 36), (24, 43), (30, 36)], robe[1])
    p.ell(23.5, 20, 10, 11, hair[1])
    face(p, sk, "long", eye=P.WOOD[0], brow=P.HAIR[0], mouth="calm")
    # Narrow, thoughtful eyes: drop the upper half of the whites.
    for x in (17, 26):
        p.rect(x, 22, 5, 1, sk[2]), p.rect(x, 23, 5, 1, P.INK)
    p.dot(16, 22, P.INK), p.dot(31, 22, P.INK)
    # Hair drawn up under a winged scholar's cap.
    spans(p, [7, 9, 9], 12, hair[1])
    p.rect(15, 15, 2, 6, hair[1]), p.rect(31, 15, 2, 6, hair[1])
    p.rect(15, 6, 18, 7, P.INK_SOFT), p.rect(17, 2, 14, 5, P.INK_SOFT)
    p.rect(17, 2, 13, 1, M[2]), p.rect(17, 3, 1, 4, M[1]), p.rect(15, 7, 1, 5, M[2]), p.rect(16, 6, 3, 1, M[2]), p.rect(29, 3, 2, 10, P.INK)
    p.rect(15, 12, 18, 1, G[2]), p.rect(22, 9, 4, 3, P.FOLIAGE[4]), p.rect(23, 9, 2, 1, P.FOLIAGE[5])
    for x0, s in ((14, -1), (33, 1)):
        for i in range(10):
            p.rect(x0 + s * i, 10 - (1 if i > 5 else 0), 1, 2 + (1 if i > 6 else 0), P.INK_SOFT)
            p.dot(x0 + s * i, 10 - (1 if i > 5 else 0), M[1])
    # Long moustache and beard.
    grey = [P.STONE[2], P.STONE[3], P.STONE[4]]
    for x, s in ((21, -1), (26, 1)):
        p.dot(x, 28, grey[2]), p.dot(x - s, 28, grey[2])
        for i in range(10):
            p.dot(x + s * (1 + min(i, 3)), 28 + i, grey[2] if s < 0 else grey[1])
    p.rect(23, 32, 2, 1, grey[2])
    for i in range(10):
        w = 3 if i < 5 else 2 if i < 8 else 1
        p.rect(24 - w, 33 + i, 2 * w, 1, grey[2])
        p.rect(24 + w - 1, 33 + i, 1, 1, grey[0])
        if i % 3 == 1:
            p.dot(23, 33 + i, grey[1])
    p.dots([(10, 43), (13, 45), (36, 43), (33, 45), (8, 46), (39, 46)], robe[4])
    return finish(backdrop(P.PINE[3], P.PINE[2], P.GRASS[5], 7, "willow"), p)


def brann():
    p, sk, beard, hide = Pix(48, 48), P.SKIN[0], P.FIRE, P.WOOD
    shoulders(p, hide, 36, 24)
    p.rect(15, 38, 18, 10, hide[1]), p.rect(15, 38, 18, 1, hide[3])
    face(p, sk, "square", eye=P.WOOD[2], brow=beard[1], tilt=1, mouth="none", blush=P.SKIN[0][1])
    p.rect(16, 10, 16, 5, sk[2]), p.rect(18, 9, 12, 1, sk[2]), p.rect(18, 10, 6, 5, sk[3]), p.rect(29, 10, 3, 6, sk[1])  # bald crown
    # Goggles pushed up on the brow.
    p.rect(15, 13, 18, 3, hide[1])
    for x in (19.5, 27.5):
        p.ell(x, 14, 3.4, 3, G[2]), p.ell(x, 14, 2.2, 1.9, P.WATER[3])
        p.dot(int(x) - 1, 13, P.WATER[5]), p.dot(int(x), 13, P.WATER[5])
        p.dot(int(x) - 1, 11, G[4]), p.dot(int(x) - 2, 12, G[4])
    # Beard: a great wedge ending in two ringed braids.
    p.rect(14, 19, 3, 10, beard[2]), p.rect(31, 19, 3, 10, beard[1]), p.rect(14, 19, 1, 10, beard[3])
    p.poly([(14, 27), (18, 28), (22, 28), (25, 28), (29, 28), (33, 27), (34, 34), (32, 40), (28, 43), (19, 43), (15, 40), (13, 34)], beard[2])
    p.poly([(14, 28), (17, 29), (17, 38), (15, 38), (13, 34)], beard[3])
    p.poly([(33, 28), (31, 30), (30, 41), (32, 40), (34, 34)], beard[1])
    for x, y, n in ((19, 33, 4), (21, 36, 5), (28, 33, 4), (26, 36, 5), (23, 35, 3), (24, 39, 4), (17, 36, 3)):
        p.line(x, y, x + (x > 23) - (x < 23), y + n, beard[1])
    for x, y, n in ((20, 33, 3), (22, 37, 3), (25, 34, 3), (18, 31, 3)):
        p.line(x, y, x, y + n, beard[3])
    braid(p, 17, 39, 9, beard), braid(p, 26, 39, 9, beard)
    p.poly([(15, 29), (19, 27), (22, 27), (23, 28), (24, 28), (25, 27), (28, 27), (32, 29), (31, 31), (26, 30), (24, 29), (21, 30), (16, 31)], beard[3])
    p.line(17, 28, 22, 27, beard[4]), p.line(26, 30, 31, 31, beard[2]), p.rect(22, 31, 4, 1, sk[0])
    for x in (17, 26):
        p.rect(x, 43, 5, 2, M[4]), p.rect(x, 44, 5, 1, M[2])
    p.dots([(19, 26), (18, 27), (28, 25), (29, 25), (20, 17), (26, 18)], sk[1])  # soot
    # Hammer over the shoulder.
    p.line(38, 47, 42, 26, hide[3], 2), p.line(39, 47, 43, 26, hide[1])
    p.rect(36, 18, 11, 8, M[3]), p.rect(36, 18, 11, 1, M[5]), p.rect(36, 18, 1, 8, M[4]), p.rect(36, 25, 11, 1, M[1]), p.rect(41, 18, 2, 8, G[2])
    return finish(backdrop(P.ROOF_RED[1], P.ROOF_RED[0], P.FIRE[2], 8, "forge"), p)


def itzel():
    p, sk, hair = Pix(48, 48), P.SKIN[2], [P.INK, P.HAIR[0], P.INK_SOFT, P.MAGIC[1]]
    # Feather crown, drawn from the outside in.
    fan = [(5, 13, P.WATER), (8, 7, P.MAGIC), (13, 3, P.WATER), (18, 1, P.MAGIC), (24, 0, P.WATER), (30, 1, P.MAGIC), (35, 3, P.WATER), (40, 7, P.MAGIC), (43, 13, P.WATER)]
    for x, y, r in fan:
        p.line(24, 18, x, y, r[1], 5)
        p.line(24, 18, x, y, r[3], 2)
        p.ell(x, y + 1, 2.4, 2.4, r[3]), p.ell(x, y + 1, 1, 1, G[4])
    p.ell(23.5, 21, 11, 11, hair[1])
    p.poly([(13, 20), (10, 42), (37, 42), (34, 20)], hair[1])
    p.line(13, 24, 11, 41, hair[2]), p.line(15, 26, 14, 41, hair[3])
    shoulders(p, P.MAGIC, 39, 17)
    face(p, sk, "soft", eye=P.MAGIC[4], brow=P.INK, mouth="smile", lips=P.CLOTH_RED[2])
    spans(p, [6, 8, 8], 13, hair[1])
    p.rect(16, 16, 3, 1, hair[1]), p.rect(29, 16, 3, 1, hair[1]), p.rect(15, 16, 2, 14, hair[1]), p.rect(31, 16, 2, 14, hair[1])
    # Gold band with a star, painted dots under the eyes.
    p.rect(14, 11, 20, 3, G[3]), p.rect(14, 11, 20, 1, G[4]), p.rect(14, 13, 20, 1, G[1])
    for x in range(16, 33, 4):
        p.dot(x, 12, P.WATER[4])
    p.art("""
    ...#...
    ..###..
    #######
    .#####.
    ..###..
    ...#...
    """, {"#": P.PLASTER[5]}, 20, 9)
    p.dots([(23, 11), (24, 12)], P.MAGIC[4])
    p.dots([(18, 27), (20, 27), (27, 27), (29, 27), (23, 19), (24, 19), (23, 32), (24, 32)], P.WATER[5])
    for x in (13, 33):
        p.ell(x + 0.5, 29, 1.6, 2, P.WATER[4]), p.dot(x, 28, P.WATER[5]), p.rect(x, 32, 2, 2, G[3])
    for j, hw in enumerate((6, 9, 11, 10)):
        spans(p, [hw], 37 + j, [G[3], P.WATER[3], G[2], P.CLOTH_RED[2]][j])
    for x in range(14, 35, 3):
        p.dot(x, 39, G[4]), p.dot(x, 38, P.WATER[5]), p.dot(x, 41, G[3])
    return finish(backdrop(P.MAGIC[0], P.MAGIC[1], P.MAGIC[4], 9, "stars"), p)


LEADERS = {"aldermoor": maud, "sunhaven": sahl, "frostvale": eydis, "rivermark": wen, "ironhold": brann, "starfall": itzel}


def add_all(atlas, scale2):
    for name, draw in LEADERS.items():
        atlas.add(f"portrait/{name}", scale2(draw().img))
