"""Dilemma vignettes about neighbours, with the settings and the cast of `ui_scenes_more.py`."""

import palette as P
from ui_scenes import G, H, ST, W, WD, lantern, light, person
from ui_scenes_more import B, GR, PL, R, TH, V, chamber, crowd, draw, meadow, square, table


def ladder(t, x, y, n, lean=0):
    """Standing at (x, y), leaning over by `lean` at the top."""
    for i in (0, 7):
        t.line(x + i, y, x + i + lean, y - n, WD[4], 2)
    for j in range(4, n - 1, 6):
        k = lean * j // n
        t.rect(x + 1 + k, y - j, 7, 1, WD[5])


def two_fences():
    """Two families, two ladders, and nobody looking at anybody."""
    p = square(3)
    for x, y, c, hair, h, f in ((8, 58, R, 1, 22, -1), (19, 61, R, 4, 21, -1), (30, 60, R, 1, 14, 1)):
        person(p, x, y, c, hair=P.HAIR[hair], h=h, face=f)
    for x, y, c, hair, h, f in ((88, 58, B, 3, 22, 1), (77, 61, B, 0, 21, 1), (66, 60, B, 3, 14, -1)):
        person(p, x, y, c, hair=P.HAIR[hair], skin=P.SKIN[1] if hair == 0 else P.SKIN[0], h=h, face=f)
    draw(p, lambda t: ladder(t, 37, 62, 42, 3))
    draw(p, lambda t: ladder(t, 51, 62, 37, -3))
    # Somebody small has found a use for the space between them.
    draw(p, lambda t: [t.ell(48, 58, 3, 2.4, P.AUTUMN[3]), t.poly([(45, 57), (45, 53), (48, 56)], P.AUTUMN[3]), t.poly([(51, 57), (51, 53), (48, 56)], P.AUTUMN[3])])
    p.dot(47, 58, P.INK), p.dot(49, 58, P.INK)
    return p


def across_the_fence():
    """Hands over a fence, and backs on either side of it."""
    p = meadow(9)
    for x, y, c, hair in ((7, 52, R, 1), (17, 54, R, 5)):
        person(p, x, y, c, hair=P.HAIR[hair], h=20, face=-1)
    for x, y, c, hair in ((89, 52, B, 3), (79, 54, B, 0)):
        person(p, x, y, c, hair=P.HAIR[hair], h=20, face=1)
    person(p, 37, 60, P.BLOSSOM, hair=P.HAIR[4], h=26, face=1, arm=(8, -4))
    person(p, 59, 60, P.WATER, skin=P.SKIN[1], hair=P.HAIR[0], h=27, face=-1, arm=(-8, -4))

    def fence(t):
        for x in range(0, W, 8):
            if not 42 <= x <= 52:
                t.rect(x, 53, 3, 11, WD[4]), t.dot(x + 1, 52, WD[5])
        t.rect(0, 56, 42, 2, WD[3]), t.rect(54, 56, 42, 2, WD[3])
        t.rect(46, 44, 4, 20, WD[4]), t.rect(46, 44, 4, 1, WD[5])
    draw(p, fence)

    def love(t):
        t.ell(46, 22, 3, 2.6, R[3]), t.ell(51, 22, 3, 2.6, R[3]), t.poly([(43, 23), (54, 23), (48.5, 30)], R[3]), t.dot(45, 21, R[5])
    draw(p, love)
    for x, y in ((30, 14), (66, 17), (58, 9), (38, 8)):
        p.rect(x, y, 2, 2, P.BLOSSOM[4]), p.dot(x + 1, y + 1, P.BLOSSOM[3])
    return p


def empty_plinth():
    """Everybody is looking at the plinth but one."""
    p = square(6)
    s = ST

    def plinth(t):
        t.rect(34, 52, 28, 6, s[3]), t.rect(34, 52, 28, 1, s[5]), t.rect(38, 36, 20, 16, s[4]), t.rect(38, 36, 3, 16, s[5]), t.rect(54, 36, 4, 16, s[3])
        t.rect(36, 32, 24, 4, s[4]), t.rect(36, 32, 24, 1, s[5]), t.rect(42, 41, 12, 6, G[2]), t.rect(42, 41, 12, 1, G[4])
        for i in range(3):
            t.rect(44, 43 + i * 1, 8 - i * 2, 1, G[1]) if i % 2 == 0 else None
    draw(p, plinth)
    light(p, 48, 26, 20, {B[3]: B[4], B[4]: B[5], PL[4]: PL[5]}, 0.8)
    # A pigeon has moved in already.
    draw(p, lambda t: [t.ell(49, 29, 3.4, 2, ST[4]), t.ell(52, 26, 1.6, 1.6, ST[2]), t.poly([(46, 29), (42, 31), (46, 31)], ST[3]), t.dot(54, 27, G[3])])
    crowd(p, [(8, 60, 21), (19, 62, 20), (89, 61, 21)], 2)
    person(p, 28, 61, V, hair=P.HAIR[5], h=14, face=1)
    # The somebody in question would rather have a bench.
    person(p, 73, 62, P.PINE, hair=P.HAIR[1], h=22, face=1, arm=(5, -8))
    return p


def longest_memory():
    """It has started. It started some time ago."""
    p = chamber(seed=6)
    light(p, 48, 52, 30, {WD[2]: WD[3], WD[1]: WD[2]}, 0.6)
    lantern(p, 20, 12)

    def chair(t):
        t.rect(58, 24, 20, 30, R[2]), t.rect(58, 24, 20, 2, R[3]), t.rect(55, 38, 5, 16, R[1]), t.rect(76, 38, 5, 16, R[1]), t.rect(57, 54, 3, 5, WD[1]), t.rect(76, 54, 3, 5, WD[1])
    draw(p, chair)
    person(p, 68, 58, V, hair=P.HAIR[5], h=26, face=-1, arm=(-10, -7))
    # The audience, on the floor.
    for x, y, c, hair, sk in ((12, 59, B, 3, 0), (24, 62, R, 4, 0), (36, 59, P.FOLIAGE, 0, 1), (45, 63, TH, 1, 0)):
        person(p, x, y, c, skin=P.SKIN[sk], hair=P.HAIR[hair], h=13, face=1, legs=False)
    # And the bit about the pig.
    p.ell(33, 24, 17, 9, PL[5]), p.poly([(46, 28), (54, 34), (42, 31)], PL[5])
    k = P.BLOSSOM
    p.ell(32, 25, 7, 4.4, k[3]), p.ell(39, 22, 3.6, 3.2, k[3]), p.rect(41, 22, 3, 3, k[2]), p.dot(42, 23, k[0]), p.dot(39, 21, P.INK), p.poly([(36, 20), (37, 16), (40, 19)], k[2])
    for x in (27, 30, 34, 37):
        p.rect(x, 28, 2, 3, k[2])
    p.dots([(24, 23), (23, 22), (24, 21)], k[2])
    return p


SCENES = {f.__name__: f for f in (two_fences, across_the_fence, empty_plinth, longest_memory)}


def add_all(atlas, scale2):
    for name, scene in SCENES.items():
        atlas.add(f"dilemma/{name}", scale2(scene().img))
