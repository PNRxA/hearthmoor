"""Stones for people who are missed, and statues of those a town is proud of. Part of atlas `fx`."""

import palette as P
from ui_kit import Pix, outline

S, F, W = P.STONE, P.FOLIAGE, P.WOOD


def flowers(p, spots, c):
    for x, y in spots:
        p.dot(x, y, c), p.dot(x, y + 1, F[3])


def grave(n):
    p = Pix(16, 18)
    t = Pix(16, 18)
    if n == 0:
        t.ell(7.5, 6, 4, 4, S[4]), t.rect(4, 6, 8, 9, S[4]), t.rect(4, 6, 1, 9, S[5]), t.rect(10, 5, 2, 10, S[3])
        t.rect(6, 7, 4, 1, S[2]), t.rect(6, 9, 4, 1, S[2]), t.rect(7, 11, 2, 1, S[2])
    elif n == 1:
        t.rect(3, 5, 10, 10, S[4]), t.rect(3, 4, 10, 2, S[5]), t.rect(11, 6, 2, 9, S[3]), t.rect(5, 8, 5, 1, S[2]), t.rect(5, 10, 5, 1, S[2]), t.ell(7.5, 3, 2, 1.6, S[4])
    else:
        # Rough, with a little moss: somebody's own choice.
        t.poly([(4, 15), (3, 8), (6, 3), (10, 2), (13, 7), (12, 15)], S[4]), t.poly([(10, 2), (13, 7), (12, 15), (10, 15)], S[3]), t.line(6, 3, 4, 8, S[5])
        t.rect(6, 8, 4, 1, S[2]), t.rect(6, 10, 3, 1, S[2]), t.dots([(4, 13), (5, 14), (4, 14), (5, 12)], F[3])
    p.paste(outline(t.img))
    p.rect(2, 15, 12, 1, F[2]), p.rect(3, 16, 10, 1, F[1])
    flowers(p, ((3, 13), (12, 14)) if n != 1 else ((2, 14), (13, 13), (11, 14)), [P.CLOTH_RED[4], P.GOLD[4], P.BLOSSOM[4]][n])
    return p.img


def statue(n):
    """A little over life size, by request."""
    p = Pix(20, 38)
    t = Pix(20, 38)
    # Two steps and a plinth with a brass plate.
    t.rect(2, 33, 16, 3, S[3]), t.rect(2, 33, 16, 1, S[5]), t.rect(4, 24, 12, 9, S[4]), t.rect(4, 24, 2, 9, S[5]), t.rect(14, 24, 2, 9, S[3]), t.rect(3, 22, 14, 2, S[4]), t.rect(3, 22, 14, 1, S[5])
    t.rect(7, 27, 6, 3, P.GOLD[2]), t.rect(7, 27, 6, 1, P.GOLD[4])
    m = P.METAL
    if n == 0:
        # A skirt, a shawl and one hand on the hip.
        t.poly([(5, 21), (8, 14), (12, 14), (15, 21)], m[2]), t.poly([(5, 21), (8, 14), (10, 14), (9, 21)], m[3]), t.rect(7, 9, 7, 5, m[3]), t.rect(12, 9, 2, 5, m[2])
        t.line(14, 10, 16, 12, m[2]), t.line(16, 12, 14, 14, m[2]), t.rect(9, 8, 3, 1, m[1]), t.rect(8, 3, 5, 5, m[4]), t.rect(12, 3, 1, 5, m[2]), t.rect(8, 2, 5, 2, m[2]), t.rect(9, 0, 3, 2, m[2]), t.dot(9, 5, m[1]), t.dot(11, 5, m[1])
    else:
        # Trousers, a good coat and something held up to the light.
        t.rect(8, 15, 2, 7, m[3]), t.rect(11, 15, 2, 7, m[2]), t.rect(7, 9, 7, 7, m[3]), t.rect(12, 9, 2, 7, m[1]), t.line(14, 10, 16, 5, m[3]), t.rect(15, 2, 3, 3, m[4])
        t.line(7, 10, 5, 14, m[2]), t.rect(9, 8, 3, 1, m[1]), t.rect(8, 3, 5, 5, m[4]), t.rect(12, 3, 1, 5, m[2]), t.rect(7, 2, 7, 1, m[2]), t.rect(8, 0, 5, 2, m[2]), t.dot(9, 5, m[1]), t.dot(11, 5, m[1])
    t.dot(8, 10, m[5]), t.dot(8, 11, m[5])
    p.paste(outline(t.img))
    return p.img


def sprites():
    """Every sprite as (id, frames, ox, oy, fps)."""
    for n in range(3):
        yield f"fx/grave/{n}", grave(n), 8, 16, 0
    for n in range(2):
        yield f"fx/statue/{n}", statue(n), 10, 36, 0
