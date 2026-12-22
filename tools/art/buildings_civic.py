"""Civic buildings: town hall, storehouse, faith, learning, leisure, health and decoration."""

import math

import palette as P
from buildings_kit import (BLUE, BOARDS, BRICK, COBBLE, MOSSY, RED, RUBBLE, SLATE, SMOOTH, STUCCO, WOODEN, Pic, at, awning,
                           beams, chimney, cone, contact, dome, door, emit, flag, gable_wall, hanging, lantern, nz, quoins,
                           roof_ew, roof_ns, tiles, tower, wall, window, yard)
from buildings_props import (barrel, basket, bench, bush, crate, fire, flowers, hedge, pot, sack, tree)

TEAL = tiles(P.WATER)


def finial(p, x, y):
    p.dots([(x, y - 1), (x, y - 3)], P.GOLD[3])
    p.dot(x, y - 2, P.GOLD[5])
    p.dot(x, y, P.GOLD[2])


def column(p, x, y0, y1, R=P.SNOW, w=3, b=4):
    """Fluted column with capital and base."""
    r = Pic()
    for i in range(w):
        r.vl(x + i, y0, y1, at(R, b + (1 if i == 0 else 0 if i < w - 1 else -2)))
    r.hl(x - 1, x + w, y0, at(R, b + 1))
    r.hl(x - 1, x + w, y1, at(R, b - 1))
    p.stamp(r, P.STONE[1])


def steps(p, x0, x1, y, n=3, R=P.STONE, b=5, grow=1):
    """Stair of n steps descending south from row y."""
    for i in range(n):
        p.hl(x0 - i * grow, x1 + i * grow, y + i * 2, at(R, b))
        p.hl(x0 - i * grow, x1 + i * grow, y + i * 2 + 1, at(R, b - 2))


def clock(p, cx, cy, r=3):
    q = Pic()
    q.ellipse(cx, cy, r, r, P.PLASTER[5])
    q.vl(cx, cy - r + 1, cy, P.INK)
    q.hl(cx, cx + r - 2, cy, P.INK)
    p.stamp(q, P.GOLD[2])
    for x, y in list(q.p):
        if q.p[x, y] == P.PLASTER[5]:
            p.dot(x, y, P.PLASTER[5], P.WINDOW_LIT[2])


# ---------------------------------------------------------------- town centre

def town_center(f):
    p = Pic()
    yard(p, 0, 32, 48, 16, COBBLE, 3, seed=1, rag=3)
    contact(p, 2, 45, 42)
    # clock tower rises from behind the hall
    wall(p, 17, -34, 14, 34, SMOOTH, 4)
    quoins(p, 17, -34, 34, i=5)
    quoins(p, 30, -34, 34, i=3, side=-1)
    clock(p, 24, -19, 4)
    p.rect(20, -32, 8, 7, P.INK)
    p.dots([(x, -26) for x in range(20, 28)], P.STONE[5])
    p.art(22, -32, "..3.\n.4532\n.4432\n45332\n..1..", P.GOLD)
    p.hl(17, 30, -12, P.STONE[5])
    p.hl(17, 30, -11, P.STONE[2])
    cone(p, 23, 10, -56, -35, BLUE, 3, curve=1, power=1.15, even=True)
    finial(p, 23, -57)
    # hall
    wall(p, 2, 8, 44, 34, STUCCO, 4)
    wall(p, 2, 26, 44, 16, RUBBLE, 3, foot=(SMOOTH, 3), foot_h=2)
    beams(p, 2, 8, 44, 17, posts=(0, 10, 33, 43), rails=(16, 3))
    for x in (5, 38):
        window(p, x, 14, 5, 6, cross=True, box=True)
    for x in (5, 38):
        window(p, x, 30, 4, 6, arch=True, frame=P.STONE[1], sill=P.STONE[5], cross=True)
    chimney(p, 5, -20, 14, w=5, mat=RUBBLE, b=3)
    roof_ew(p, -1, 48, -13, 9, RED, 3, back=0, hip=8, hip_back=9)
    # grand entrance gable
    gable_wall(p, 23, 9, 0, 1.0, 41, STUCCO, 5, even=True)
    wall(p, 14, 26, 20, 16, SMOOTH, 4)
    beams(p, 14, 10, 20, 15, posts=(0, 19), rails=(0, 14), braces=((1, 13, 6, 1), (18, 13, 13, 1)))
    p.vl(23, 2, 9, P.WOOD[1])
    p.vl(24, 2, 9, P.WOOD[1])
    window(p, 21, 13, 6, 8, cross=True, arch=True, glass=(P.ROOF_BLUE[2], P.CLOTH_RED[2], P.GOLD[4]))
    roof_ns(p, 23, 12, -4, 1.0, 9, RED, 3, even=True)
    door(p, 20, 41, 8, 12, R=P.WOOD, i=2, jamb=P.STONE[5], step=False)
    p.vl(23, 31, 41, P.WOOD[0])
    p.dots([(22, 36), (25, 36)], P.GOLD[4])
    lantern(p, 17, 32)
    lantern(p, 30, 32)
    steps(p, 18, 29, 42, 3)
    hanging(p, 13, 27, 4, 12)
    hanging(p, 31, 27, 4, 12)
    for x in (2, 37):
        bush(p, x, 39, 9, 5, seed=x, dots=P.BLOSSOM[3])
    flag(p, 2, -13 + 9, f, h=17, w=9, tall=5)
    flag(p, 45, -13 + 9, f, h=17, w=9, tall=5)
    return p


def storehouse():
    p = Pic()
    yard(p, 0, 24, 32, 8, seed=4)
    contact(p, 3, 28, 28)
    gable_wall(p, 15, 12, -3, 0.9, 26, BOARDS, 3, even=True, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 3, 9, 26, 15, posts=(0, 25), rails=(0,), i=1)
    # loft hatch with hoist
    p.rect(12, 0, 8, 7, P.WOOD[0])
    p.rect(13, 1, 6, 6, P.INK)
    p.art(13, 3, "..44..\n.4543.\n454332\n444332", P.ROOF_THATCH)
    # barn doors
    r = Pic()
    r.fill(8, 13, 16, 14, BOARDS, 2, 0, 0)
    for x in (8, 16):
        r.line(x, 14, x + 7, 25, P.WOOD[4])
        r.line(x + 7, 14, x, 25, P.WOOD[4])
        for y in (13, 26):
            r.hl(x, x + 7, y, P.WOOD[4])
        r.vl(x, 13, 26, P.WOOD[4])
        r.vl(x + 7, 13, 26, P.WOOD[4])
    p.stamp(r)
    p.vl(16, 13, 26, P.WOOD[0])
    roof_ns(p, 15, 15, -7, 0.9, 13, tiles(P.CLOTH_RED, 3, 4), 2, even=True)
    p.hl(14, 17, -4, P.WOOD[1])
    p.vl(16, -4, 9, P.PLASTER[1])
    sack(p, 13, 9)
    lantern(p, 5, 14)
    crate(p, 0, 24)
    crate(p, 1, 19)
    sack(p, 24, 20)
    barrel(p, 25, 23)
    sack(p, 20, 25)
    return p


def well(f=0):
    p = Pic()
    yard(p, 0, 8, 16, 8, COBBLE, 3, seed=2, rag=2)
    r = Pic()
    r.ellipse(7.5, 9, 6, 3, P.STONE[5])
    r.rect(2, 9, 12, 5, P.STONE[3])
    for x in range(2, 14):
        for y in range(10, 15 - (x in (2, 3, 12, 13))):
            r.dot(x, y, RUBBLE(x + 3, y, 4 if x < 5 else 3 if x < 10 else 2))
    p.stamp(r)
    p.ellipse(7.5, 9, 4, 1.6, P.DEEP[1])
    p.hl(5, 9, 10, P.WATER[3])
    for x in (2, 12):
        p.vl(x, -4, 9, P.WOOD[3])
        p.vl(x + 1, -2, 9, P.WOOD[1])
    p.rect(4, 0, 8, 1, P.WOOD[4])
    p.hl(4, 11, 1, P.WOOD[2])
    p.vl(8, 1, 3, P.PLASTER[4])
    p.art(5, 3, ".KccK.\nK4543K\nK4332K\nKdccbK\nK4332K\n.KKKK.", P.WOOD)
    p.hl(14, 15, 1, P.METAL[3])
    p.vl(15, 1, 3, P.METAL[2])
    roof_ew(p, -1, 16, -11, -3, WOODEN, 3, back=1)
    return p


# ---------------------------------------------------------------- market

def _produce(p, x, y, w, kind, seed=0):
    """Table with goods, front row at y + 6."""
    r = Pic()
    r.rect(x, y, w, 3, P.WOOD[4])
    r.rect(x, y + 3, w, 4, P.WOOD[2])
    r.hl(x, x + w - 1, y + 3, P.WOOD[3])
    for i in range(x + 2, x + w, 4):
        r.vl(i, y + 4, y + 6, P.WOOD[1])
    p.stamp(r)
    for i in range(w - 1):
        for j in range(3):
            n = nz(i, j, seed)
            ramp = kind[(i // 4) % len(kind)]
            if i % 4 != 3:
                p.dot(x + i + 1, y - 1 + j, at(ramp, 4 if n > 0.6 else 3 if n > 0.25 else 2))


def _stall(p, x, y, w, kind, seed, R=P.TEAM):
    for q in (x + 1, x + w - 2):
        p.vl(q, y - 9, y + 5, P.WOOD[1])
        p.vl(q + 1, y - 9, y + 5, P.WOOD[3])
    p.rect(x + 3, y - 8, w - 6, 7, P.INK_SOFT)
    _produce(p, x + 1, y - 1, w - 2, kind, seed)
    lantern(p, x + w // 2, y - 7)
    awning(p, x, y - 15, w, 8, 3, R)
    for i in range(0, w, 6):
        for k in range(3):
            if i + k < w:
                p.dot(x + i + k, y - 7, at(R, (1 if k < 2 else 0) + (len(R) > 4)))


def market(f):
    p = Pic()
    yard(p, 0, 0, 48, 48, COBBLE, 3, seed=5, rag=4)
    _stall(p, 1, 12, 20, (P.CLOTH_RED, P.GOLD, P.FOLIAGE), 1)
    _stall(p, 27, 10, 20, (P.MAGIC, P.WATER, P.CLOTH_RED), 2, P.ROOF_BLUE)
    crate(p, 20, 12)
    basket(p, 19, 17)
    # central pole with bunting
    p.stamp(_disc(24, 28, 6, 3, P.STONE, 4))
    p.stamp(_disc(24, 27, 4, 2, P.STONE, 5))
    flag(p, 24, 27, f, h=30, w=9, tall=6)
    _stall(p, 0, 36, 18, (P.AUTUMN, P.FOLIAGE, P.BLOSSOM), 3, P.GOLD)
    _stall(p, 30, 37, 17, (P.WOOD, P.ROOF_THATCH), 4)
    barrel(p, 19, 38)
    pot(p, 25, 41)
    pot(p, 30, 43, P.WATER)
    basket(p, 21, 43, P.GOLD[3], P.GOLD[4])
    basket(p, 1, 43, P.CLOTH_RED[2], P.FOLIAGE[4])
    return p


def _disc(cx, cy, rx, ry, R, b):
    r = Pic()
    r.ellipse(cx, cy + 1, rx, ry, R[b - 2])
    r.ellipse(cx, cy, rx, ry, R[b])
    return r


# ---------------------------------------------------------------- faith

def shrine(f):
    p = Pic()
    yard(p, 1, 12, 30, 20, COBBLE, 4, seed=7, rag=4)
    tree(p, 26, 13, 7, P.BLOSSOM, 5, seed=3)
    contact(p, 6, 24, 27)
    r = Pic()
    r.fill(4, 20, 22, 6, SMOOTH, 4)
    r.hl(4, 25, 20, P.STONE[5])
    r.shade([(25, y) for y in range(20, 26)])
    p.stamp(r)
    wall(p, 7, 3, 16, 17, SMOOTH, 4)
    # niche with an ever-burning flame
    for y in range(6, 20):
        for x in range(10, 20):
            if (y == 6 and x not in range(12, 18)) or (y == 7 and x in (10, 19)):
                continue
            p.dot(x, y, P.INK_SOFT if x < 12 or y < 8 else P.STONE[0])
    glow = [(x, y) for x in range(11, 19) for y in range(9, 19) if (x - 14.5) ** 2 + (y - 14) ** 2 < 17]
    p.dots(glow, P.FIRE[0])
    p.art(12, 16, "234432\n.2332.\n.1221.", P.GOLD)
    fire(p, 12, 15, f, 5)
    column(p, 5, 4, 19)
    column(p, 22, 4, 19)
    gable_wall(p, 14, 9, -4, 0.75, 4, SMOOTH, 5, even=True)
    roof_ns(p, 14, 13, -8, 0.75, 7, TEAL, 3, even=True, barge=P.GOLD)
    p.art(12, -2, "..4..\n.454.\n45554\n.343.", P.GOLD)
    steps(p, 10, 19, 26, 2)
    for x, y in ((1, 21), (28, 22)):
        p.art(x, y - 3, ".0.\n050\n141\n131\n000", P.PLASTER)
        c = P.FIRE[4 + (f + x) % 2]
        p.dot(x + 1, y - 3, c, c)
    flowers(p, 6, 27, 4, 2, 2, 0.6)
    flowers(p, 21, 27, 6, 2, 5, 0.6)
    return p


def temple(f):
    p = Pic()
    yard(p, 0, 34, 48, 14, COBBLE, 4, R=P.STONE, seed=9, rag=3)
    contact(p, 1, 46, 42)
    # stepped plinth
    for i in range(3):
        r = Pic()
        y, x = 32 + i * 3, 4 - i * 2
        r.rect(x, y, 48 - 2 * x, 2, P.SNOW[5 - (i > 1)])
        r.rect(x, y + 2, 48 - 2 * x, 2, P.SNOW[2])
        p.stamp(r, P.STONE[1])
    # cella behind the colonnade
    wall(p, 5, 6, 38, 26, SMOOTH, 1)
    door(p, 20, 31, 8, 17, R=P.WOOD, i=2, jamb=P.GOLD[3], step=False)
    p.vl(23, 17, 31, P.WOOD[0])
    for x in (11, 35):
        window(p, x, 14, 3, 11, arch=True, frame=P.GOLD[2], sill=P.GOLD[3], glass=(P.MAGIC[1], P.ROOF_BLUE[2], P.MAGIC[3]))
    for x in (4, 12, 31, 39):
        column(p, x + 1, 8, 31, w=4)
    for x in (17, 29):
        column(p, x, 8, 31, w=3)
    # entablature, pediment and roof
    r = Pic()
    r.rect(2, 2, 44, 5, P.SNOW[4])
    r.hl(2, 45, 2, P.SNOW[5])
    r.hl(2, 45, 6, P.SNOW[2])
    for x in range(4, 45, 4):
        r.dots([(x, 4), (x + 1, 4)], P.GOLD[3])
    p.stamp(r, P.STONE[1])
    gable_wall(p, 23, 21, -14, 0.7, 1, SMOOTH, 4, even=True)
    p.art(18, -9, "....4.4.4...\n...4.555.4..\n..4.55555.4.\n...4.555.4..\n....4.4.4...", P.GOLD)
    roof_ns(p, 23, 24, -18, 0.7, 17, BLUE, 3, even=True, barge=P.GOLD)
    finial(p, 23, -19 - 17)
    p.art(21, -23, ".454.\n45554\n.454.\n..3..\n..3..", P.GOLD)
    for x in (1, 42):
        p.art(x, 36, "34443\n.232.\n..2..\n.232.\n23332", P.GOLD)
        fire(p, x, 35, f + x)
    steps(p, 19, 28, 42, 2)
    hanging(p, 9, 10, 3, 14, emblem=False)
    hanging(p, 36 - 9 + 9, 10, 3, 14, emblem=False)
    return p


# ---------------------------------------------------------------- leisure



def tavern(f=0):
    p = Pic()
    yard(p, 0, 22, 32, 10, seed=11)
    contact(p, 2, 29, 28)
    chimney(p, 3, -26, 20, w=5, mat=RUBBLE, b=3)
    wall(p, 3, 12, 26, 15, RUBBLE, 3)
    wall(p, 1, -1, 30, 14, STUCCO, 4)
    beams(p, 1, -1, 30, 14, posts=(0, 6, 14, 21, 29), rails=(0, 13, 8), braces=((1, 12, 5, 9), (28, 12, 24, 9)))
    for x in (9, 17, 24):
        window(p, x, 2, 4 if x != 24 else 3, 4, cross=True, box=True)
    window(p, 5, 17, 6, 5, cross=True)
    window(p, 23, 17, 4, 5, cross=True)
    door(p, 14, 26, 6, 10, R=P.PINE, i=1, jamb=P.WOOD[3])
    lantern(p, 12, 17)
    roof_ew(p, -1, 32, -17, -1, RED, 2, back=2)
    gable_wall(p, 22, 5, -11, 1.0, 0, STUCCO, 4)
    window(p, 21, -6, 3, 4, cross=False)
    roof_ns(p, 22, 7, -15, 1.0, 5, RED, 2, shadow=1)
    r = Pic()
    r.rect(22, 9, 9, 8, P.PINE[1])
    r.art(23, 10, ".55555.\n444433.\n4543343\n454334.\n454333.\n22222..", P.GOLD, **{"5": P.PLASTER[5]})
    p.stamp(r)
    p.hl(22, 31, 7, P.METAL[1])
    barrel(p, 0, 21)
    barrel(p, 5, 23)
    p.art(21, 25, ".000000.\n05555550\n04333330\n..0220..\n..0110..", P.WOOD)
    p.dots([(23, 24), (26, 24)], P.GOLD[4])
    p.dots([(23, 23), (26, 23)], P.PLASTER[5])
    return p


def theatre(f):
    """Open-air theatre: curtained stage house to the north, curved benches facing it."""
    p = Pic()
    # seating bowl
    r = Pic()
    for y in range(8, 48):
        for x in range(0, 48):
            dx, dy = (x - 23.5) / 24, (y - 17) / 30
            d = math.hypot(dx, dy)
            if y < 16 and abs(dx) > 1 or d > 1.0:
                continue
            ring = (1 - d) * 24
            k = int(ring) % 5
            if d < 0.34:
                c = P.SAND[3] if nz(x, y, 3) > 0.08 else P.SAND[2]
            else:
                c = P.STONE[5] if k in (3, 4) else P.STONE[4] if k == 2 else P.STONE[2] if k == 0 else P.STONE[3]
            r.dot(x, y, c)
    for y in range(28, 48):     # aisle
        for x in range(21, 27):
            if (x, y) in r.p:
                r.dot(x, y, P.STONE[4] if y % 3 else P.STONE[2])
    p.stamp(r)
    # spectators' cushions
    for x, y in ((8, 29), (13, 34), (17, 33), (33, 33), (38, 28), (30, 40), (15, 41), (41, 22), (5, 22), (35, 38)):
        c = (P.CLOTH_RED, P.GOLD, P.ROOF_BLUE)[(x + y) % 3]
        p.dots([(x, y), (x + 1, y)], c[3])
        p.dots([(x, y + 1), (x + 1, y + 1)], c[2])
    # stage house
    wall(p, 3, -12, 42, 26, BRICK, 2)
    for x in (3, 41):
        wall(p, x, -14, 4, 28, SMOOTH, 4)
    r = Pic()
    for y in range(-6, 12):
        for x in range(9, 39):
            if y < -4 and (x < 11 or x > 36):
                continue
            r.dot(x, y, P.WOOD[0])
    p.stamp(r, P.GOLD[3])
    # painted backdrop
    for y in range(-4, 9):
        for x in range(15, 33):
            hill = 4 + math.sin(x / 3) * 1.6
            p.dot(x, y, P.ROOF_BLUE[4] if y < hill else P.GRASS[3 if y < hill + 2 else 2])
    p.art(25, -3, ".45.\n4555\n.45.", P.GOLD)
    # curtains
    for y in range(-5, 11):
        open_w = 7 if y < 2 else 6 - (y > 5)
        for i in range(open_w):
            for x in (9 + i, 38 - i):
                p.dot(x, y, P.CLOTH_RED[1 + (i * 2 + (y > 3)) % 3])
    for x in range(9, 39):
        p.dot(x, -6, P.GOLD[4] if 10 < x < 37 else P.GOLD[2])
        drop = 1 + (x % 6 in (2, 3, 4))
        for j in range(drop + 1):
            p.dot(x, -5 + j, P.CLOTH_RED[3 - (j == drop)] if j < drop else P.GOLD[3])
    # stage boards
    r = Pic()
    for y in range(9, 14):
        r.hl(6, 41, y, P.WOOD[4 if y % 2 else 5])
    r.rect(6, 14, 36, 3, P.WOOD[2])
    p.stamp(r)
    for x in range(8, 41, 5):
        p.dot(x, 15, P.GOLD[4], P.WINDOW_LIT[2])
    roof_ew(p, 0, 47, -25, -12, tiles(P.CLOTH_RED), 2, back=2, hip=5, hip_back=5)
    # masks of comedy and tragedy over the arch
    p.stamp(_disc(17, -14, 4, 4, P.GOLD, 4))
    p.stamp(_disc(30, -14, 4, 4, P.ROOF_BLUE, 4))
    p.art(15, -16, "0...0\n.....\n0...0\n.000.", [P.INK] * 6)
    p.art(28, -16, "0...0\n.....\n.000.\n0...0", [P.INK] * 6)
    flag(p, 5, -23, f, h=12, w=8, tall=5)
    flag(p, 43, -23, f + 1, h=12, w=8, tall=5)
    return p


# ---------------------------------------------------------------- learning

def library():
    p = Pic()
    contact(p, 2, 30, 28)
    wall(p, 1, 2, 21, 25, STUCCO, 5, foot=(SMOOTH, 3), foot_h=3)
    quoins(p, 1, 2, 22, i=3)
    p.hl(1, 21, 12, P.STONE[5])
    p.hl(1, 21, 13, P.STONE[3])
    for x in (4, 10, 16):
        window(p, x, 4, 2, 6, arch=True, frame=P.STONE[2], sill=P.STONE[5])
    window(p, 3, 17, 5, 6, arch=True, frame=P.STONE[2], sill=P.STONE[5], cross=True)
    for i, c in enumerate((P.CLOTH_RED[3], P.GOLD[3], P.FOLIAGE[3], P.CLOTH_RED[2])):
        p.dot(3 + i + (i > 1), 22, c, P.CLOTH_RED[1])
        p.dot(3 + i + (i > 1), 21, c, P.CLOTH_RED[1])
    door(p, 12, 26, 6, 10, R=P.ROOF_BLUE, i=1, jamb=P.STONE[2], lamp=False)
    roof_ew(p, -1, 23, -15, 2, BLUE, 3, back=2)
    gable_wall(p, 8, 4, -9, 1.0, 1, STUCCO, 5)
    window(p, 7, -5, 3, 4, arch=True, frame=P.STONE[2])
    roof_ns(p, 8, 6, -13, 1.0, 5, BLUE, 3, shadow=1)
    tower(p, 24, 6, -10, 26, SMOOTH, 4, curve=2)
    for y in (-6, 5, 16):
        window(p, 23, y, 3, 6, arch=True, frame=P.STONE[1], sill=P.STONE[5])
    cone(p, 24, 8, -31, -10, BLUE, 3, curve=2)
    finial(p, 24, -32)
    # an open stone book by the door
    p.art(1, 24, ".KKKKKKK.\nK555K555K\nK545K454K\nK444K444K\nKKKKKKKKK", P.PLASTER, K=P.CLOTH_RED[1])
    bush(p, 17, 24, 6, 5, seed=2)
    return p


def university(f):
    p = Pic()
    yard(p, 2, 30, 44, 18, lambda u, v, b: at(P.GRASS, 3 + (nz(u, v) > 0.8) - (nz(u, v) < 0.15)), seed=4, rag=2)
    # main range
    contact(p, 1, 46, 32)
    wall(p, 4, 2, 40, 28, BRICK, 2, foot=(SMOOTH, 3), foot_h=3)
    for x in (13, 32):
        window(p, x, 5, 3, 7, arch=True, frame=P.PLASTER[4], sill=P.PLASTER[5])
        window(p, x, 18, 3, 6, frame=P.PLASTER[4], sill=P.PLASTER[5])
    p.hl(4, 43, 14, P.PLASTER[4])
    p.hl(4, 43, 15, P.PLASTER[1])
    roof_ew(p, 4, 43, -13, 2, SLATE, 3, back=2)
    # domed central tower
    wall(p, 16, -20, 16, 50, SMOOTH, 4, foot=(SMOOTH, 3), foot_h=3)
    quoins(p, 16, -20, 47, i=5)
    quoins(p, 31, -20, 47, i=3, side=-1)
    for y in (-8, 9):
        p.hl(16, 31, y, P.STONE[5])
        p.hl(16, 31, y + 1, P.STONE[2])
    window(p, 21, -17, 6, 7, arch=True, frame=P.STONE[1], sill=P.STONE[5], cross=True)
    clock(p, 24, 1, 4)
    door(p, 20, 29, 8, 13, R=P.WOOD, i=2, jamb=P.GOLD[3], step=False)
    p.vl(23, 19, 29, P.WOOD[0])
    r = Pic()
    r.rect(14, -23, 20, 3, P.STONE[5])
    r.hl(14, 33, -21, P.STONE[3])
    p.stamp(r)
    dome(p, 23, 8, -36, -24, P.WATER, 3, ribs=5, even=True)
    wall(p, 22, -42, 4, 6, SMOOTH, 5)
    p.rect(23, -41, 2, 4, P.INK)
    p.dots([(23, -40), (24, -40), (23, -39), (24, -39)], P.GOLD[4], P.WINDOW_LIT[2])
    dome(p, 23, 3, -47, -43, P.GOLD, 3, even=True, spec=False)
    finial(p, 23, -48)
    hanging(p, 17, 12, 2, 13, emblem=False)
    hanging(p, 29, 12, 2, 13, emblem=False)
    # wings reaching south around the quad
    for cx, s in ((7, 1), (39, 2)):
        contact(p, cx - 7, cx + 8, 43)
        gable_wall(p, cx, 7, 6, 1.0, 41, BRICK, 2, even=True, foot=(SMOOTH, 3), foot_h=3)
        window(p, cx - 1, 12, 4, 5, arch=True, frame=P.PLASTER[4], sill=P.PLASTER[5], cross=True)
        for x in (cx - 4, cx + 3):
            window(p, x, 21, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5])
            window(p, x, 32, 3, 5, frame=P.PLASTER[4], sill=P.PLASTER[5])
        p.hl(cx - 7, cx + 8, 28, P.PLASTER[4])
        roof_ns(p, cx, 9, 2, 1.0, 13, SLATE, 3, even=True, barge=P.STONE)
    # quad with a path, hedges and a statue
    for y in range(31, 48):
        for x in range(21, 27):
            p.dot(x, y, COBBLE(x, y, 4))
    p.stamp(_disc(24, 41, 5, 3, P.STONE, 5))
    st = Pic()
    st.art(22, 33, ".45.\n.43.\n4543\n4443\n.43.\n.43.\n.32.", P.GOLD)
    p.stamp(st)
    hedge(p, 16, 40, 4, 5, seed=1)
    hedge(p, 28, 40, 4, 5, seed=2)
    return p


# ---------------------------------------------------------------- health

def bathhouse(f):
    p = Pic()
    yard(p, 0, 12, 32, 20, SMOOTH, 4, R=P.STONE, seed=6, rag=2)
    contact(p, 1, 30, 20)
    wall(p, 1, 2, 30, 17, STUCCO, 5, foot=(SMOOTH, 3), foot_h=2)
    for i in range(1, 31):
        p.dot(i, 3, P.WATER[3 + (i % 4 < 2)])
        p.dot(i, 4, P.WATER[2 + (i % 4 < 2)])
    for x in (3, 9, 21, 27):
        window(p, x, 8, 2, 5, arch=True, frame=P.WATER[1], sill=P.SNOW[4])
    door(p, 13, 18, 6, 9, R=P.WATER, i=1, jamb=P.GOLD[3], step=False)
    # small side domes and the great dome
    dome(p, 4, 4, -5, 1, P.WATER, 3, even=True, spec=False)
    dome(p, 26, 4, -5, 1, P.WATER, 3, even=True, spec=False)
    r = Pic()
    r.rect(6, -3, 20, 5, P.PLASTER[4])
    r.hl(6, 25, -3, P.PLASTER[5])
    p.stamp(r)
    for x in range(8, 24, 4):
        p.dots([(x, -1), (x + 1, -1), (x, 0), (x + 1, 0)], P.DEEP[2], P.WINDOW_LIT[1])
    dome(p, 15, 9, -17, -4, P.WATER, 3, ribs=5, even=True)
    finial(p, 15, -19)
    finial(p, 4, -7)
    finial(p, 27, -7)
    # steaming pool
    r = Pic()
    r.rect(4, 21, 24, 9, P.SNOW[4])
    r.hl(4, 27, 21, P.SNOW[5])
    p.stamp(r, P.STONE[1])
    for y in range(23, 29):
        for x in range(6, 26):
            n = nz((x + f * 2) // 3, y, 9)
            p.dot(x, y, P.WATER[2] if y == 23 else P.WATER[5] if n > 0.86 else P.WATER[4] if n > 0.55 else P.WATER[3])
    p.art(9, 24, ".343.\n.232.", P.SKIN[0] + P.SKIN[0])
    p.dots([(10, 23), (11, 23), (12, 23)], P.HAIR[1])
    for x in (0, 28):
        pot(p, x, 25, P.ROOF_RED)
        bush(p, x - 1, 20, 6, 6, seed=x)
    return p


def healer(f=0):
    p = Pic()
    yard(p, 0, 20, 32, 12, seed=13)
    contact(p, 7, 30, 26)
    chimney(p, 24, -15, 14, mat=RUBBLE, b=3)
    wall(p, 6, 8, 24, 17, STUCCO, 4, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 6, 8, 24, 14, posts=(0, 23), rails=(13,))
    window(p, 25, 15, 3, 4, box=True)
    window(p, 9, 15, 3, 4, box=True)
    roof_ew(p, 4, 31, -8, 9, MOSSY, 3, back=2, hip=5, hip_back=6)
    gable_wall(p, 17, 5, 4, 1.0, 25, STUCCO, 5, even=True)
    door(p, 15, 24, 6, 8, R=P.PINE, i=2, jamb=P.WOOD[1])
    r = Pic()     # healer's green leaf on a white roundel
    r.ellipse(17.5, 11, 3.4, 3.4, P.SNOW[5])
    p.stamp(r, P.PINE[1])
    p.art(15, 9, "...54.\n.4543.\n.4432.\n.322..\n2.....", P.PINE)
    roof_ns(p, 17, 8, 0, 1.0, 9, MOSSY, 3, even=True)
    for i, x in enumerate((8, 11, 27)):   # herbs drying under the eaves
        for j in range(3):
            p.dot(x, 11 + j, (P.FOLIAGE[4], P.MAGIC[3], P.FOLIAGE[3])[(i + j) % 3])
    # physic garden
    for k in range(3):
        y = 23 + k * 3
        p.hl(0, 8, y + 1, P.EARTH[1])
        for x in range(0, 9, 2):
            p.dot(x, y, P.FOLIAGE[4 - k % 2])
            p.dot(x, y - 1, (P.MAGIC[4], P.GOLD[4], P.BLOSSOM[3])[k])
            p.dot(x + 1, y, P.FOLIAGE[2])
    p.art(23, 25, "...4...\nK445443\n.K3332K\n.K2221K\n..KKKK.", P.STONE)
    pot(p, 9, 21, P.PINE)
    return p


# ---------------------------------------------------------------- decoration

def garden():
    p = Pic()
    r = Pic()
    r.rect(0, 0, 16, 16, P.GRASS[4])
    for i in range(16):
        for j in range(16):
            r.dot(i, j, at(P.GRASS, 3 + (nz(i, j, 2) > 0.7)))
    p.blit(r)
    for y in range(3, 16):
        for x in (7, 8):
            p.dot(x, y, P.SAND[4 if (x + y) % 3 else 3])
    hedge(p, 0, -1, 16, 5, seed=5)
    hedge(p, 0, 11, 5, 5, seed=6)
    hedge(p, 11, 11, 5, 5, seed=7)
    flowers(p, 0, 5, 6, 5, 8, 0.55)
    flowers(p, 10, 6, 6, 4, 9, 0.55)
    tree(p, 3, 3, 4, P.BLOSSOM, 3, seed=4)
    bench(p, 9, 4, 6)
    flowers(p, 0, 11, 5, 2, 3, 0.4, (P.CLOTH_RED[3], P.CLOTH_RED[4]))
    flowers(p, 11, 11, 5, 2, 4, 0.4, (P.GOLD[4], P.GOLD[5]))
    return p


def monument():
    p = Pic()
    yard(p, 0, 6, 16, 10, SMOOTH, 4, R=P.STONE, seed=3, rag=2)
    for i, (x, w) in enumerate(((1, 14), (3, 10))):
        r = Pic()
        y = 10 - i * 4
        r.rect(x, y, w, 2, P.STONE[5])
        r.rect(x, y + 2, w, 3, P.STONE[3])
        r.vl(x + w - 1, y + 2, y + 4, P.STONE[2])
        p.stamp(r)
    r = Pic()
    for y in range(-20, 6):
        half = 2 if y < -8 else 3
        for x in range(8 - half, 8 + half):
            r.dot(x, y, P.STONE[5] if x < 8 - half + 1 else P.STONE[4] if x < 8 else P.STONE[2])
    for y in range(-14, 3, 4):
        r.dots([(6, y), (7, y + 1), (9, y), (8, y + 2)], P.STONE[2])
    p.stamp(r)
    p.art(6, -24, ".54.\n5543\n5432", P.GOLD)
    p.dots([(7, -25), (8, -25)], P.GOLD[5])
    p.art(5, 0, "343343\n454432", P.GOLD)
    for x, c in ((2, P.CLOTH_RED[3]), (4, P.GOLD[4]), (11, P.BLOSSOM[3]), (13, P.CLOTH_RED[3])):
        p.dot(x, 14, c)
        p.dot(x, 15, P.FOLIAGE[3])
    return p


def add(atlas):
    def four(fn):
        return [fn(i) for i in range(4)]
    emit(atlas, "b/town_center", four(town_center), 3, 6, smoke=(7, -21))
    emit(atlas, "b/storehouse", storehouse(), 2)
    emit(atlas, "b/well", well(), 1)
    emit(atlas, "b/market", four(market), 3, 6)
    emit(atlas, "b/shrine", four(shrine), 2, 6)
    emit(atlas, "b/temple", four(temple), 3, 6)
    emit(atlas, "b/tavern", tavern(), 2, smoke=(5, -27))
    emit(atlas, "b/library", library(), 2)
    emit(atlas, "b/university", university(0), 3)
    emit(atlas, "b/theatre", four(theatre), 3, 6)
    emit(atlas, "b/bathhouse", four(bathhouse), 2, 4, smoke=(16, 22))
    emit(atlas, "b/healer", healer(), 2, smoke=(26, -16))
    emit(atlas, "b/garden", garden(), 1)
    emit(atlas, "b/monument", monument(), 1)
