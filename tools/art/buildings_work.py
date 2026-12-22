"""Gathering and industry: every workplace shows its trade."""

import math

import palette as P
from buildings_kit import (BOARDS, BRICK, COBBLE, LOGS, RED, RUBBLE, SLATE, SMOOTH, STUCCO, THATCH, WOODEN, Pic, at, beams,
                           chimney, cone, contact, dome, door, emit, gable_wall, hanging, lantern, nz, patch, roof_ew, roof_ns,
                           tiles, tower, wall, window, yard)
from buildings_props import (anvil, barrel, barrel_side, basket, block, bush, cart, crate, fence_h, fence_v, fire, flowers,
                             glow_mouth, hay, log_pile, pile, plank_stack, pot, rock, sack, sheep, sign)

COPPER = P.AUTUMN
LILAC = tiles(P.MAGIC)


def posts(p, xs, y0, y1):
    for x in xs:
        r = Pic()
        r.vl(x, y0, y1, P.WOOD[4])
        r.vl(x + 1, y0, y1, P.WOOD[2])
        p.stamp(r)


def dark(p, x, y, w, h):
    """Shadowed interior of an open-fronted building."""
    r = Pic()
    r.rect(x, y, w, h, P.INK_SOFT)
    r.rect(x, y, w, h // 2, P.INK)
    p.stamp(r)


# ---------------------------------------------------------------- gathering

def forager():
    p = Pic()
    yard(p, 0, 20, 32, 12, seed=21)
    contact(p, 3, 20, 26)
    gable_wall(p, 11, 8, 6, 1.0, 25, LOGS, 3, even=True)
    p.rect(9, 16, 6, 10, P.INK)
    p.art(8, 14, "44444444\n43333332\n4333333.\n433333..\n4333....\n433.....\n43......\n4.......", P.CLOTH_RED)
    roof_ns(p, 11, 12, 1, 1.0, 12, tiles(P.FOLIAGE, 3, 4), 2, even=True)
    for i in range(12):     # leaves and moss tucked into the thatch
        x, y = int(nz(i, 1) * 22), int(nz(i, 2) * 14) - 6
        if p.p.get((x, y)) in P.FOLIAGE:
            p.dot(x, y, (P.AUTUMN[3], P.FOLIAGE[5], P.AUTUMN[2])[i % 3])
    # antlers over the door
    p.art(8, 8, "5..5.5..5\n.55...55.\n..55.55..\n....5....", P.PLASTER)
    # drying rack with mushrooms and game
    posts(p, (23, 30), 9, 24)
    p.hl(22, 32, 10, P.WOOD[4])
    p.hl(22, 32, 11, P.WOOD[1])
    p.art(25, 12, "3.4.3\n3.3.3\n2.3.2\n..2..", P.CLOTH_RED)
    basket(p, 21, 26)
    basket(p, 26, 24, P.MAGIC[2], P.MAGIC[4])
    p.art(2, 26, ".KKK.\nK444K\n45454\nKKKKK\n.K5K.\n.K5K.", P.CLOTH_RED, **{"5": P.PLASTER[5]})
    log_pile(p, 12, 31, 2, 1)
    return p


def fishery():
    p = Pic()
    # hut on stilts over a plank deck
    r = Pic()
    r.fill(0, 21, 32, 8, BOARDS, 4, 0, 0)
    p.stamp(r)
    p.hl(0, 31, 28, P.WOOD[2])
    for x in range(1, 32, 7):
        p.vl(x, 29, 31, P.WOOD[1])
        p.vl(x + 1, 29, 30, P.WOOD[0])
    wall(p, 2, 6, 19, 16, BOARDS, 3)
    p.shade([(x, y) for x in range(2, 21) for y in range(18, 22)])
    door(p, 5, 21, 5, 9, R=P.ROOF_BLUE, i=2, jamb=P.WOOD[1], step=False)
    window(p, 14, 12, 3, 3, frame=P.PLASTER[4], sill=P.PLASTER[4], cross=False)
    chimney(p, 15, -13, 10, w=3, mat=RUBBLE, b=2)
    roof_ew(p, 0, 22, -7, 6, tiles(P.ROOF_BLUE), 2, back=2)
    # wooden fish over the door
    q = Pic()
    q.art(6, 0, "..444..4\n.45444.4\n4K544443\n.333333.\n..222..2", P.WATER)
    p.stamp(q)
    # drying rack
    posts(p, (23, 30), 2, 20)
    p.hl(22, 32, 3, P.WOOD[4])
    p.hl(22, 32, 4, P.WOOD[1])
    q = Pic()
    q.art(25, 5, "3.3\n.4.\n454\n454\n454\n343\n.3.\n", P.METAL)
    p.stamp(q)
    # painted dinghy and barrel of catch
    barrel(p, 24, 20)
    p.dots([(25, 20), (27, 20), (26, 19)], P.WATER[5])
    q = Pic()
    q.art(6, 22, "4.............4\n44000000000004b\n344444444444443\n.4555555555554.\n.3333333333333.\n..22222222222..", P.CLOTH_RED, b=P.CLOTH_RED[3], **{"0": P.WOOD[1], "5": P.PLASTER[5]})
    q.line(10, 20, 15, 23, P.WOOD[5])
    q.line(11, 20, 16, 23, P.WOOD[3])
    p.stamp(q)
    return p


FARM_SHED = {"spring": (RED, 3), "summer": (RED, 3), "autumn": (RED, 3), "winter": (tiles(P.SNOW), 4)}


def farm(season):
    p = Pic()
    winter = season == "winter"
    for y in range(48):
        for x in range(48):
            if min(x, 47 - x) + min(y, 47 - y) < 2:
                continue
            row = y % 6
            b = 3 if row < 2 else 2 if row < 5 else 1
            n = nz(x, y, 4)
            c = at(P.EARTH, b + (n > 0.93) - (n < 0.05))
            if winter and (row in (0, 1, 2) or n > 0.8):
                c = P.SNOW[4 if row < 2 else 3] if n > 0.12 else P.EARTH[3]
            p.dot(x, y, c)
    for y in range(4, 48, 6):
        for x in range(2, 46):
            if y < 22 and x > 27:
                continue
            n = nz(x // 2, y, 7)
            s = (x + (y // 6 % 2) * 2) % 4
            if season == "spring":
                if s == 0:
                    p.dot(x, y, P.FOLIAGE[3])
                    p.dot(x, y - 1, P.MEADOW[4] if n > 0.3 else P.MEADOW[3])
                    if n > 0.5:
                        p.dot(x + 1, y - 1, P.MEADOW[3])
                    if n > 0.75:
                        p.dot(x - 1, y - 2, P.MEADOW[4])
            elif season == "summer":
                h = 4 + (nz(x, y) > 0.5)
                for j in range(h):
                    k = 4 if j == h - 1 else 3 if j > 1 else 2 if j else 1
                    p.dot(x, y - j, at(P.FOLIAGE, k - (s == 0) + (nz(x, y, j) > 0.85)))
                if s == 2 and n > 0.72:
                    p.dot(x, y - h + 1, P.CLOTH_RED[3])
            elif season == "autumn":
                h = 5 + (nz(x, y, 2) > 0.55)
                for j in range(h):
                    k = 5 if j == h - 1 else 4 if j > 2 else 3 if j else 2
                    p.dot(x, y - j, at(P.ROOF_THATCH, k - (s in (0, 3) and j < h - 1) - (nz(x, y, j) < 0.15)))
            elif s == 0:
                p.dot(x, y, P.EARTH[1])
                p.dot(x, y - 1, P.ROOF_THATCH[2 + (n > 0.5)])
    # yard with a shed, a scarecrow and seasonal clutter
    for y in range(0, 21):
        for x in range(28, 47):
            if min(x - 28, 46 - x) + min(y, 20 - y) >= 2:
                n = nz(x, y, 8)
                p.dot(x, y, P.SNOW[4 if n > 0.2 else 3] if winter else at(P.EARTH, 3 + (n > 0.9) - (n < 0.1)))
    contact(p, 31, 44, 17)
    gable_wall(p, 37, 6, -1, 1.0, 16, BOARDS, 2 if winter else 3, even=True)
    door(p, 35, 16, 6, 8, R=P.WOOD, i=1, jamb=P.WOOD[4], step=False)
    mat, b = FARM_SHED[season]
    roof_ns(p, 37, 9, -3, 1.0, 7, mat, b, even=True)
    if season == "autumn":
        hay(p, 28, 14)
        p.art(40, 17, ".343.\n34543\n23432", P.AUTUMN)
    elif season == "summer":
        barrel(p, 28, 12)
    elif season == "spring":
        cart(p, 24, 12, P.EARTH)
    q = Pic()
    q.art(9, 9, "...33...\n..4443..\n34444433\n..5a5a..\n..5555..\n55333355\n..3332..\n..3332..\n..2.12..\n...11...\n...11...", P.ROOF_THATCH,
          **{"3": P.CLOTH_RED[2], "2": P.CLOTH_RED[1], "1": P.WOOD[2], "a": P.INK})
    p.stamp(q)
    if winter:
        p.dots([(12, 9), (13, 9), (11, 10), (12, 10), (9, 14), (16, 14)], P.SNOW[5])
    return p


def pasture(f):
    p = Pic()
    for y in range(2, 47):
        for x in range(1, 47):
            if min(x - 1, 46 - x) + min(y - 2, 46 - y) < 2:
                continue
            n = nz(x, y, 14)
            p.dot(x, y, at(P.MEADOW, 4 if n > 0.93 else 2 if n < 0.06 else 3))
    flowers(p, 3, 26, 40, 18, 3, 0.02)
    patch(p, 13, 24, 11, 4, seed=5)
    fence_h(p, 1, 45, 4)
    # barn
    contact(p, 4, 22, 21)
    gable_wall(p, 12, 9, -5, 0.9, 20, BOARDS, 3, even=True)
    r = Pic()
    r.rect(9, 11, 8, 10, P.INK_SOFT)
    r.rect(9, 11, 8, 4, P.INK)
    p.stamp(r, P.PLASTER[4])
    p.art(10, 17, ".3.44.3.\n34454443\n23433432\n12322321", P.ROOF_THATCH)
    p.rect(11, 3, 4, 4, P.INK)
    p.art(11, 5, "3443\n2332", P.ROOF_THATCH)
    lantern(p, 6, 11)
    roof_ns(p, 12, 12, -7, 0.9, 9, THATCH, 3, even=True)
    # trough and hay
    r = Pic()
    r.rect(28, 14, 12, 2, P.WATER[4])
    r.hl(28, 39, 14, P.WATER[2])
    r.rect(28, 16, 12, 3, P.WOOD[3])
    r.hl(28, 39, 18, P.WOOD[2])
    p.stamp(r)
    hay(p, 25, 21)
    fence_v(p, 0, 8, 45)
    fence_v(p, 45, 8, 45)
    sheep(p, 32, 25, f == 1)
    sheep(p, 8, 30, f in (2, 3), flip=True)
    sheep(p, 24, 35, f == 3)
    fence_h(p, 1, 17, 46)
    fence_h(p, 29, 45, 46)
    # open gate
    p.line(28, 41, 23, 45, P.WOOD[4])
    p.line(28, 44, 23, 47, P.WOOD[3])
    return p


def lumber_camp():
    p = Pic()
    yard(p, 0, 12, 32, 20, seed=31, rag=3)
    patch(p, 20, 26, 9, 4, P.SAND, 2, seed=3)
    contact(p, 1, 19, 23)
    dark(p, 2, 6, 17, 16)
    log_pile(p, 4, 21, 3, 3)
    posts(p, (1, 18), 4, 22)
    roof_ew(p, -1, 21, -8, 6, tiles(P.PINE, 3, 4), 3, back=2)
    # saw hung on the post, axe in the stump
    r = Pic()
    r.art(20, 24, ".4554.\n455554\n344443\n332232\n.2112.", P.WOOD)
    p.stamp(r)
    p.line(23, 23, 28, 17, P.WOOD[4])
    p.line(24, 23, 29, 17, P.WOOD[1])
    p.art(20, 20, ".KKK.\nKe4dK\nKedcK\n.KKKK", P.METAL, e=P.METAL[5], d=P.METAL[4], c=P.METAL[2])
    log_pile(p, 1, 31, 4, 2)
    p.dots([(27, 28), (18, 30), (29, 25), (26, 30), (19, 27)], P.WOOD[5])
    r = Pic()   # sapling stumps and a felled trunk
    r.rect(21, 11, 10, 4, P.WOOD[2])
    r.hl(21, 30, 11, P.WOOD[4])
    r.hl(21, 30, 12, P.WOOD[3])
    r.art(28, 11, "454\n535\n454\n.3.", P.WOOD)
    p.stamp(r)
    bush(p, 24, 4, 8, 7, P.PINE, seed=6)
    return p


def quarry():
    p = Pic()
    # stepped pit
    def pit(d, x, y):
        if d > 0.98:
            return None
        return None
    r = Pic()
    for y in range(4, 32):
        for x in range(0, 32):
            e = max(abs(x - 15.5) / 16, abs(y - 17.5) / 14.5)
            e += (nz(x // 3, y // 3, 5) - 0.5) * 0.09
            if e > 1 or min(x, 31 - x) + min(y - 4, 31 - y) < 4:
                continue
            lvl = 0 if e > 0.78 else 1 if e > 0.5 else 2
            c = at(P.STONE, (4, 3, 2)[lvl] + (nz(x, y, 9) > 0.9) - (nz(x, y, 9) < 0.08))
            r.dot(x, y, c)
    p.stamp(r)
    # terrace walls: face pixels below each north rim
    for (x0, y0, x1, y1), k in (((4, 8, 27, 27), 4), ((9, 14, 23, 23), 3)):
        for x in range(x0, x1 + 1):
            for j in range(5):
                p.dot(x, y0 + j, RUBBLE(x, j, k - 1 - (j > 3)))
            p.dot(x, y0 - 1, P.STONE[5])
            p.dot(x, y0 + 5, P.STONE[0])
            p.dot(x, y1, P.STONE[1])
            p.dot(x, y1 + 1, P.STONE[5])
        for y in range(y0, y1 + 1):
            p.dot(x0, y, P.STONE[0])
            p.dot(x0 + 1, y, P.STONE[1])
            p.dot(x1, y, P.STONE[4])
    block(p, 11, 20, 6, 5)
    block(p, 18, 19, 5, 4)
    rock(p, 0, 26)
    # ramp
    for i in range(8):
        p.hl(25, 29, 16 + i, P.SAND[2 if i % 2 else 3])
    # timber crane with a block on the hook
    r = Pic()
    r.vl(5, -10, 24, P.WOOD[4])
    r.vl(6, -10, 24, P.WOOD[2])
    r.line(3, 25, 5, 19, P.WOOD[3])
    r.line(8, 25, 6, 19, P.WOOD[3])
    r.line(6, -2, 20, -12, P.WOOD[4])
    r.line(6, -1, 20, -11, P.WOOD[2])
    p.stamp(r)
    p.line(6, -10, 19, -12, P.PLASTER[2])
    p.vl(20, -9, 1, P.PLASTER[2])
    block(p, 17, 3, 7, 6)
    p.line(20, 0, 17, 3, P.PLASTER[4])
    p.line(20, 0, 23, 3, P.PLASTER[4])
    block(p, 23, 26, 8, 6)
    block(p, 24, 22, 6, 5)
    return p


def clay_pit():
    p = Pic()
    r = Pic()
    for y in range(3, 32):
        for x in range(0, 32):
            e = math.hypot((x - 15.5) / 16, (y - 17.5) / 14) + (nz(x // 2, y // 2, 8) - 0.5) * 0.1
            if e > 1:
                continue
            k = 4 if e > 0.86 else 3 if e > 0.72 else 2 if e > 0.52 else 3
            r.dot(x, y, at(P.ROOF_RED, k + (nz(x, y, 4) > 0.92) - (nz(x, y, 4) < 0.07)))
    p.stamp(r)
    for x in range(5, 27):      # cut bank on the north side
        d = round(2.5 * abs(x - 15.5) / 11) + 8
        for j in range(5):
            p.dot(x, d + j, P.ROOF_RED[(4, 2, 2, 1, 1)[j]] if nz(x, j, 3) > 0.12 else P.ROOF_RED[3])
    r = Pic()       # puddle
    r.ellipse(12, 21, 6, 3, lambda dx, dy: P.WATER[4] if dy < -0.35 else P.WATER[3])
    p.stamp(r, P.ROOF_RED[1])
    p.dots([(10, 20), (11, 20), (14, 22)], P.WATER[5])
    for i in range(4):      # plank walkway
        p.hl(17, 28, 24 + i, P.WOOD[(5, 4, 3, 1)[i]])
    for x in (20, 24):
        p.dot(x, 26, P.WOOD[2])
    cart(p, 18, 14, P.ROOF_RED)
    # shelter with drying clay balls
    dark(p, 2, -2, 14, 8)
    posts(p, (1, 15), -3, 8)
    pile(p, 4, 6, 10, 4, P.ROOF_RED, 5)
    roof_ew(p, -1, 18, -10, -2, THATCH, 3, back=2)
    p.line(24, 3, 27, 12, P.WOOD[4])        # shovel
    p.art(26, 11, "454\n343\n.2.", P.METAL)
    pile(p, 1, 30, 9, 5, P.ROOF_RED, 9)
    pot(p, 26, 3)
    return p


def mine(f):
    p = Pic()
    yard(p, 0, 20, 32, 12, seed=41)
    # rocky mound
    r = Pic()
    for x in range(0, 32):
        d = (x - 15.5) / 16.5
        top = round(-14 + 26 * abs(d) ** 2.4 + (nz(x // 3, 2) - 0.5) * 5)
        for y in range(top, 25):
            facet = nz((x + y // 2) // 5, (y - x // 4) // 5, 6)
            k = 3 + (x < 11) - (x > 22) + (y - top < 3) - (y > 18)
            k += (facet > 0.68) - (facet < 0.3)
            if (y - top) < 2 and nz(x // 2, 7) > 0.35:
                r.dot(x, y, P.GRASS[4 if y == top else 3])
            else:
                r.dot(x, y, at(P.STONE, k))
    p.stamp(r)
    for x, y in ((4, 6), (6, 14), (26, 10), (24, 1), (10, -4)):      # veins of ore
        p.dots([(x, y), (x + 1, y)], P.GOLD[4])
        p.dots([(x + 1, y + 1), (x + 2, y + 1)], P.GOLD[2])
    # timbered portal
    r = Pic()
    r.rect(9, 5, 14, 20, P.INK)
    p.stamp(r)
    for x in range(12, 20):
        for y in range(12, 25):
            if (x - 15.5) ** 2 + (y - 13) ** 2 < 14:
                p.dot(x, y, P.WOOD[0], P.FIRE[0] if y < 17 else None)
    r = Pic()
    for x in (8, 21):
        r.vl(x, 5, 25, P.WOOD[4])
        r.vl(x + 1, 5, 25, P.WOOD[3])
        r.vl(x + 2, 5, 25, P.WOOD[2])
    r.rect(6, 2, 20, 2, P.WOOD[4])
    r.rect(6, 4, 20, 2, P.WOOD[2])
    p.stamp(r)
    p.line(11, 9, 14, 6, P.WOOD[3])
    p.line(20, 9, 17, 6, P.WOOD[3])
    c = P.FIRE[4 + (f % 2)]
    p.art(15, 6, "1\n1\n2", P.METAL)
    p.dots([(14, 9), (15, 9), (16, 9), (15, 10)], c, P.WINDOW_LIT[2])
    # rails and ore cart
    for y in range(25, 32, 2):
        p.hl(11, 20, y, P.WOOD[2])
    for x in (13, 18):
        p.vl(x, 21, 31, P.METAL[3])
    r = Pic()
    r.art(10, 19, ".b2a3cb2a1.\ndddddddddddd\ncbbbbbbbbbba\ncbcbbbbbbaba\n.bbbbbbbbba.\n.abaaaaaaba.", P.GOLD)
    p.stamp(r)
    for x in (13, 18):
        p.art(x - 1, 25, "bcb\nabb", P.GOLD)
    pile(p, 23, 30, 9, 6, P.METAL, 3, spark=P.GOLD[4])
    barrel(p, 1, 22)
    p.line(5, 30, 10, 26, P.WOOD[4])
    p.art(7, 25, "cd...\n.cd..\n..cd.\n...cd", P.WOOD)
    return p


def windmill(f):
    p = Pic()
    yard(p, 1, 22, 30, 10, seed=51)
    contact(p, 5, 26, 28)
    tower(p, 15, 11, -14, 26, STUCCO, 4, curve=2, even=True, taper=4)
    for y in range(20, 29):         # stone skirt
        for x in range(3, 29):
            if (x, y) in p.p and p.p[x, y] in P.PLASTER:
                p.dot(x, y, RUBBLE(x, y, RAMP_IDX.get(p.p[x, y], 3) - 1))
    door(p, 13, 27, 6, 10, R=P.WOOD, i=2, jamb=P.WOOD[1], step=False)
    window(p, 15, 8, 2, 4, arch=True)
    window(p, 9, 0, 2, 3, arch=True)
    window(p, 20, 0, 2, 3, arch=True)
    p.hl(5, 26, 13, P.WOOD[4])      # gallery
    p.hl(4, 27, 14, P.WOOD[2])
    p.hl(4, 27, 15, P.INK)
    for x in range(4, 28, 4):
        p.vl(x, 10, 13, P.WOOD[3])
    p.hl(4, 27, 10, P.WOOD[4])
    cone(p, 15, 9, -28, -14, RED, 3, curve=2, power=0.8, even=True)
    sack(p, 2, 24)
    sack(p, 7, 25)
    sack(p, 24, 24)
    # sails
    cx, cy = 15.5, -10.5
    a0 = math.radians(20 + f * 22.5)
    s = Pic()
    for k in range(4):
        a = a0 + k * math.pi / 2
        ux, uy = math.cos(a), math.sin(a)
        vx, vy = -uy, ux
        for d10 in range(40, 215):
            d = d10 / 10
            for w10 in range(0, 56, 2):
                w = w10 / 10
                x, y = math.floor(cx + ux * d + vx * w + 0.5), math.floor(cy + uy * d + vy * w + 0.5)
                rim = w > 4.6 or d > 20.4 or d < 4.8
                rung = int(d) % 5 == 0
                if s.p.get((x, y)) not in (P.WOOD[2], P.WOOD[3]):
                    s.dot(x, y, P.WOOD[3] if rim else P.PLASTER[2] if rung else P.PLASTER[5 if uy < 0.35 else 4])
        s.line(cx, cy, cx + ux * 21, cy + uy * 21, P.WOOD[2])
    p.stamp(s)
    h = Pic()
    h.rect(14, -12, 4, 4, P.WOOD[4])
    h.rect(15, -11, 2, 2, P.METAL[4])
    p.stamp(h)
    return p


RAMP_IDX = {c: i for i, c in enumerate(P.PLASTER)}


# ---------------------------------------------------------------- industry

def saw_blade(p, cx, cy, r, f):
    q = Pic()

    def steel(dx, dy):
        d = math.hypot(dx, dy)
        if d < 0.3:
            return P.METAL[1]
        if 0.66 < d < 0.8:
            return P.METAL[3]
        return P.METAL[5] if abs(dx - dy) < 0.25 and dx + dy < 0 else P.METAL[4]
    q.ellipse(cx, cy, r - 1, r - 1, steel)
    n = 14
    for k in range(n):      # raked teeth
        a = 2 * math.pi * (k + f / 4) / n
        q.dot(round(cx + math.cos(a) * r), round(cy + math.sin(a) * r), P.METAL[5])
        q.dot(round(cx + math.cos(a + 0.12) * (r + 1)), round(cy + math.sin(a + 0.12) * (r + 1)), P.METAL[4])
    a = math.pi / 8 * f     # bolts turning around the hub
    for k in range(4):
        q.dot(round(cx + math.cos(a + k * math.pi / 2) * r * 0.45), round(cy + math.sin(a + k * math.pi / 2) * r * 0.45), P.METAL[2])
    q.dot(cx, cy, P.GOLD[4])
    p.stamp(q)


def sawmill(f):
    p = Pic()
    yard(p, 0, 14, 32, 18, seed=61)
    patch(p, 16, 27, 11, 4, P.SAND, 2, seed=6)
    contact(p, 1, 30, 21)
    wall(p, 1, -1, 9, 22, BOARDS, 3, foot=(RUBBLE, 3))
    dark(p, 10, 0, 20, 20)
    window(p, 4, 7, 3, 4, cross=True)
    posts(p, (10, 29), -1, 20)
    roof_ew(p, -1, 32, -16, -1, WOODEN, 3, back=2)
    for x in (6, 14, 22):          # weathered patches
        p.shade([(x + i, -9 + j) for i in range(4) for j in range(2)], 1)
    # saw table with a log going through a spinning blade
    saw_blade(p, 21, 12, 7, f)
    r = Pic()
    r.rect(11, 16, 20, 3, P.WOOD[4])
    r.hl(11, 30, 16, P.WOOD[5])
    r.rect(11, 19, 20, 2, P.WOOD[2])
    for x in (12, 28):
        r.vl(x, 21, 24, P.WOOD[2])
        r.vl(x + 1, 21, 24, P.WOOD[1])
    p.stamp(r)
    r = Pic()
    r.rect(6, 13, 7, 4, P.WOOD[2])
    r.hl(6, 12, 13, P.WOOD[3])
    r.art(4, 13, "454\n535\n454\n.3.", P.WOOD)
    p.stamp(r)
    if f % 2:
        p.dots([(16, 10), (14, 12), (13, 9)], P.SAND[4])
    else:
        p.dots([(15, 11), (13, 11), (12, 8)], P.SAND[5])
    pile(p, 17, 26, 8, 4, P.SAND, 3)
    log_pile(p, 0, 31, 3, 3)
    plank_stack(p, 21, 31, 11, 3)
    return p


def kiln(p, cx, base, hw, h, f, seed=0, even=True):
    """Beehive brick kiln with a glowing mouth."""
    r = Pic()
    for x in range(cx - hw, cx + hw + 1 + even):
        d = (x - cx - even / 2) / (hw + 0.5)
        t = base - round(h * math.sqrt(max(0, 1 - d * d)) ** 0.9)
        for y in range(t, base + 1):
            s = 1 if d < -0.4 and y < base - 2 else -1 if d > 0.45 else 0
            r.dot(x, y, BRICK(x + seed, y + 60, 3 + s if y < base - h * 0.6 else 2 + s))
    r.rect(cx - 1, base - h - 2, 4 if even else 3, 3, P.ROOF_RED[2])
    r.hl(cx - 1, cx + 2 if even else cx + 1, base - h - 2, P.INK)
    p.stamp(r)
    for x in range(cx - 4, cx + 5 + even):
        d = abs(x - cx - even / 2)
        y = base - 8 + round(d * d * 0.18)
        for j in range(base - y + 1):
            p.dot(x, y + j, P.PLASTER[2] if (x + j) % 3 else P.PLASTER[1])
    glow_mouth(p, cx - 2, base - 5, 5 + even, 6, f + seed)


def brickworks(f):
    p = Pic()
    yard(p, 0, 12, 32, 20, seed=71)
    # drying shed at the back
    dark(p, 1, 0, 18, 8)
    for y in (3, 6):
        for x in range(3, 18, 4):
            p.hl(x, x + 2, y, P.ROOF_RED[3])
            p.hl(x, x + 2, y + 1, P.ROOF_RED[2])
    posts(p, (0, 18), -2, 9)
    roof_ew(p, -2, 21, -12, -2, RED, 3, back=2)
    chimney(p, 24, -24, 38, w=6, b=2)
    p.hl(24, 29, -14, P.ROOF_RED[4])
    p.hl(24, 29, -13, P.ROOF_RED[1])
    contact(p, 1, 30, 26)
    kiln(p, 23, 25, 7, 15, f, 2)
    kiln(p, 7, 25, 7, 15, f, 0)
    # pallets of bricks
    for x, y, n in ((12, 30, 4), (21, 31, 2)):
        r = Pic()
        for j in range(n):
            for i in range(9):
                r.dot(x + i, y - j * 2, P.ROOF_RED[1])
                r.dot(x + i, y - 1 - j * 2, P.ROOF_RED[3 if (i + j * 2) % 4 else 1] if j < n - 1 else P.ROOF_RED[4])
        p.stamp(r)
    pile(p, 1, 31, 9, 4, P.ROOF_RED, 7)
    return p


def smelter(f):
    p = Pic()
    yard(p, 0, 16, 32, 16, seed=81, R=P.EARTH, b=2)
    contact(p, 2, 30, 28)
    # tall stack, then the furnace block
    r = Pic()
    for y in range(-30, 4):
        half = 5 if y > -10 else 4
        for x in range(21 - half, 23 + half):
            r.dot(x, y, RUBBLE(x, y + 40, 3 + (x < 21 - half + 3) - (x > 23)))
    r.rect(16, -31, 12, 2, P.STONE[4])
    r.hl(17, 26, -32, P.FIRE[1])
    p.stamp(r)
    for y in (-20, -8):
        p.hl(16 + (y < -10), 27 - (y < -10), y, P.METAL[1])
        p.hl(16 + (y < -10), 27 - (y < -10), y - 1, P.METAL[3])
    r = Pic()
    for y in range(-2, 27):
        half = 9 + (y > 6) + (y > 14) * 2
        for x in range(21 - half, 23 + half):
            if x < 32:
                r.dot(x, y, RUBBLE(x, y + 40, 3 + (x < 21 - half + 4) - (x > 26)))
    p.stamp(r)
    for x in range(14, 30):       # firebrick arch
        for y in range(8, 27):
            d = math.hypot(x - 21.5, (y - 16) * (1 if y < 16 else 0))
            if 6 <= d < 8:
                p.dot(x, y, P.ROOF_RED[3 if (x + y) % 3 else 1])
    glow_mouth(p, 16, 11, 12, 16, f)
    for x in range(17, 27, 3):       # grate
        p.vl(x, 20, 25, P.METAL[0])
    p.hl(16, 27, 20, P.METAL[1])
    # lean-to workshop with bellows
    wall(p, 0, 9, 11, 17, BOARDS, 2, foot=(RUBBLE, 3))
    p.rect(2, 15, 6, 11, P.INK)
    p.art(1, 19, "KKKKKKKK\nK343432K\nK545454KK\nK343432Kcc\nKKKKKKKK", P.CLOTH_RED)
    roof_ew(p, -2, 11, 0, 9, tiles(P.STONE, 3, 5), 2, back=2)
    # run of molten metal and ingots
    for y in range(27, 31):
        c = P.FIRE[5 if (y + f) % 3 == 0 else 4 if (y + f) % 3 == 1 else 3]
        p.dots([(21, y), (22, y)], c, c)
        p.dots([(20, y), (23, y)], P.STONE[1])
    for x, y in ((12, 29), (16, 29), (14, 27)):
        q = Pic()
        q.hl(x, x + 2, y, P.AUTUMN[5])
        q.hl(x, x + 2, y + 1, P.AUTUMN[2])
        p.stamp(q)
    pile(p, 0, 31, 11, 6, P.METAL, 4, spark=P.AUTUMN[3])
    pile(p, 25, 31, 7, 4, [P.INK, P.INK, P.INK_SOFT, P.STONE[0], P.STONE[1], P.STONE[2]], 8)
    return p


HAMMER = ((".444.", ".444.", "..3..", "..3.."), {"r1": P.METAL, "3": P.WOOD[1]})


def toolsmith(f):
    p = Pic()
    yard(p, 0, 18, 32, 14, seed=91)
    contact(p, 2, 29, 26)
    chimney(p, 21, -23, 20, w=6, mat=RUBBLE, b=3)
    wall(p, 2, 5, 28, 20, STUCCO, 3, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 2, 5, 28, 17, posts=(0, 27), rails=(0,))
    dark(p, 13, 8, 16, 17)
    # forge inside
    r = Pic()
    r.fill(18, 14, 11, 11, RUBBLE, 3)
    p.stamp(r)
    glow_mouth(p, 20, 16, 7, 5, f)
    fire(p, 21, 16, f, 5)
    if f % 2 == 0:
        p.dots([(20, 11), (25, 9)], P.FIRE[4], P.FIRE[4])
    else:
        p.dots([(26, 11), (22, 10)], P.FIRE[5], P.FIRE[5])
    posts(p, (12,), 6, 25)
    # tools on the wall
    p.hl(4, 10, 10, P.WOOD[2])
    p.art(4, 11, "c.ccc.c\nc..1..c\nbb.1.bb\n1..1..1\n1..1..1\n1..1..1", P.WOOD)
    roof_ew(p, 0, 31, -9, 5, SLATE, 3, back=2)
    sign(p, 3, 1, HAMMER, P.PLASTER)
    # anvil on a stump
    r = Pic()
    r.rect(11, 27, 6, 4, P.WOOD[3])
    r.hl(11, 16, 27, P.WOOD[5])
    p.stamp(r)
    anvil(p, 10, 21)
    crate(p, 2, 21)
    p.dots([(4, 20), (6, 20)], P.WOOD[5])
    p.dots([(3, 19), (5, 19), (7, 19)], P.METAL[4])
    barrel(p, 24, 24)
    p.dots([(26, 24), (27, 24)], P.WATER[4])
    return p


def weaver(f):
    p = Pic()
    yard(p, 0, 22, 32, 10, seed=101)
    contact(p, 1, 20, 26)
    chimney(p, 3, -14, 12)
    wall(p, 1, 8, 20, 17, STUCCO, 5, foot=(RUBBLE, 3))
    beams(p, 1, 8, 20, 15, posts=(0, 19), rails=(0, 14))
    door(p, 3, 24, 5, 9, R=P.MAGIC, i=1, jamb=P.WOOD[1])
    # loom behind a wide window
    r = Pic()
    r.rect(11, 12, 8, 9, P.WOOD[0])
    p.stamp(r, P.WOOD[3])
    for x in range(12, 18):
        p.dots([(x, y) for y in range(13, 20)], P.PLASTER[4 if x % 2 else 2], P.WINDOW_LIT[1 + x % 2])
    for y, c in ((17, P.CLOTH_RED[3]), (18, P.GOLD[4]), (19, P.WATER[4])):
        p.hl(12, 17, y, c)
    p.hl(12, 17, 14 + f % 3, P.WOOD[4])
    roof_ew(p, -1, 23, -8, 8, LILAC, 3, back=2, hip=6, hip_back=6)
    q = Pic()    # spool sign
    q.art(9, -3, "4444444\n.3BCD3.\n.3BCD3.\n.3BCD3.\n4444444", P.WOOD, r3=P.CLOTH_RED)
    p.stamp(q)
    # cloth on the drying lines
    posts(p, (22, 31), 0, 22)
    for i, (y, ramp, w) in enumerate(((1, P.CLOTH_RED, 7), (12, P.GOLD, 7))):
        p.hl(23, 31, y, P.PLASTER[2])
        r = Pic()
        for x in range(24, 24 + w):
            ph = math.sin((x - f * 1.6 + i * 2) * 1.1)
            for j in range(9 + (ph > 0.5)):
                c = at(ramp, 3 + (ph > 0.4) - (ph < -0.5))
                r.dot(x, y + 1 + j, c)
            r.dot(x, y + 7, at(P.PLASTER, 5 if ph > -0.5 else 4))
        p.stamp(r)
    # dye vats
    for x, ramp in ((9, P.MAGIC), (17, P.WATER), (25, P.CLOTH_RED)):
        r = Pic()
        r.art(x, 25, ".44444.\n4ccdc43\n4cccc43\n3333332\n3222221\n.21111.", P.WOOD, r2=ramp)
        p.stamp(r)
    basket(p, 0, 26, P.PLASTER[4], P.PLASTER[5])
    return p


def brewery(f):
    p = Pic()
    yard(p, 0, 20, 32, 12, COBBLE, 3, R=P.STONE, seed=111)
    contact(p, 1, 30, 26)
    # brewhouse
    wall(p, 11, 5, 20, 20, STUCCO, 4, foot=(RUBBLE, 3), foot_h=3)
    beams(p, 11, 5, 20, 17, posts=(0, 19), rails=(16,))
    # copper kettle glimpsed through a big arch
    r = Pic()
    r.rect(16, 10, 13, 15, P.INK_SOFT)
    p.stamp(r, P.WOOD[2])
    dome(p, 22, 5, 11, 18, COPPER, 3, spec=True)
    r = Pic()
    r.rect(18, 19, 9, 4, COPPER[2])
    r.vl(18, 19, 22, COPPER[4])
    r.vl(26, 19, 22, COPPER[1])
    p.stamp(r)
    p.hl(17, 27, 18, COPPER[5])
    glow_mouth(p, 20, 23, 5, 2, f)
    roof_ew(p, 9, 32, -10, 5, tiles(P.AUTUMN, 3, 4), 2, back=2)
    # oast tower with a white cowl
    tower(p, 7, 7, 0, 25, BRICK, 2, curve=1)
    window(p, 6, 5, 3, 4, arch=True, frame=P.PLASTER[4], sill=P.PLASTER[5])
    door(p, 5, 25, 5, 9, R=P.PINE, i=1, jamb=P.PLASTER[4], step=False)
    cone(p, 7, 9, -20, 0, tiles(P.AUTUMN, 3, 4), 2, curve=2)
    r = Pic()
    r.art(5, -26, "..44.\n.4553\n45553\n44443\n.333.", P.PLASTER)
    p.stamp(r)
    # barrels everywhere
    barrel_side(p, 13, 26)
    barrel_side(p, 22, 26)
    barrel_side(p, 17, 21)
    barrel(p, 0, 23)
    return p


def armory():
    p = Pic()
    yard(p, 0, 22, 32, 10, COBBLE, 3, R=P.STONE, seed=121)
    contact(p, 1, 30, 28)
    chimney(p, 23, -22, 16, w=5, b=2)
    wall(p, 2, 4, 28, 23, BRICK, 1, foot=(SMOOTH, 2), foot_h=3)
    roof_ew(p, 1, 30, -10, 4, tiles(P.METAL, 3, 5), 2, back=2)
    for x in (0, 26):       # corner buttresses with spikes
        wall(p, x, 0, 6, 27, SMOOTH, 3, foot=(SMOOTH, 2), foot_h=3)
        r = Pic()
        for j in range(6):
            r.hl(x + (6 - j) // 2 - 0, x + 5 - (6 - j) // 2, -6 + j, P.METAL[3])
            r.dot(x + (6 - j) // 2, -6 + j, P.METAL[4])
        p.stamp(r)
    door(p, 13, 26, 6, 8, R=P.METAL, i=1, jamb=P.METAL[3])
    p.hl(13, 18, 22, P.METAL[3])
    p.hl(13, 18, 25, P.METAL[3])
    # crossed swords behind a team shield
    s = Pic()
    for i in range(12):
        for x, side in ((9 + i, 1), (22 - i, -1)):
            s.dot(x, 5 + i, P.METAL[5] if i < 9 else P.WOOD[2])
            s.dot(x + side, 5 + i, P.METAL[3] if i < 9 else P.WOOD[1])
    s.dots([(17, 15), (18, 14), (19, 13), (14, 15), (13, 14), (12, 13)], P.GOLD[4])
    p.stamp(s)
    s = Pic()
    s.art(12, 6, "33333332\n32244221\n32244221\n34444441\n32244221\n.324421.\n..3221..\n...21...", P.TEAM, **{"4": P.GOLD[4]})
    p.stamp(s)
    # weapon rack in the yard
    for x, tip in ((1, "sword"), (4, "spear"), (7, "sword")):
        p.vl(x, 17, 29, P.METAL[5] if tip == "sword" else P.WOOD[3])
        p.vl(x + 1, 18, 29, P.METAL[2] if tip == "sword" else P.WOOD[1])
        if tip == "sword":
            p.hl(x - 1, x + 2, 25, P.GOLD[4])
        else:
            p.art(x - 1, 14, ".5.\n553\n.4.", P.METAL)
    r = Pic()
    r.rect(0, 27, 10, 2, P.WOOD[3])
    r.hl(0, 9, 27, P.WOOD[5])
    p.stamp(r)
    crate(p, 23, 24)
    p.dots([(25, 23), (27, 23)], P.METAL[4])
    return p


def mint(f):
    p = Pic()
    yard(p, 0, 20, 32, 12, SMOOTH, 4, R=P.STONE, seed=131, rag=2)
    contact(p, 1, 30, 26)
    chimney(p, 26, -18, 18, w=4, mat=SMOOTH, b=3)
    wall(p, 2, 3, 28, 22, SMOOTH, 4, foot=(SMOOTH, 2), foot_h=3)
    for x in (4, 25):
        window(p, x, 9, 3, 7, arch=True, frame=P.STONE[1], sill=P.STONE[5])
        p.vl(x + 1, 9, 15, P.METAL[1])
        p.hl(x, x + 2, 12, P.METAL[1])
    r = Pic()
    r.rect(0, 1, 32, 3, P.STONE[5])
    r.hl(0, 31, 3, P.STONE[3])
    p.stamp(r)
    wall(p, 7, -5, 18, 6, SMOOTH, 4)
    for x in range(9, 24, 4):
        p.dots([(x, -3), (x + 1, -3), (x, -2), (x + 1, -2)], P.DEEP[2], P.WINDOW_LIT[1])
    dome(p, 15, 9, -18, -6, P.GOLD, 3, ribs=5, even=True)
    # portico with a huge coin
    for x in (9, 20):
        r = Pic()
        for i, k in enumerate((5, 4, 2)):
            r.vl(x + i, 10, 24, P.STONE[k])
        p.stamp(r)
    door(p, 13, 24, 6, 10, R=P.METAL, i=1, jamb=P.GOLD[2])
    r = Pic()
    r.rect(7, 7, 18, 3, P.STONE[5])
    r.hl(7, 24, 9, P.STONE[3])
    p.stamp(r)
    c = Pic()
    c.ellipse(15.5, 5.5, 5, 5, lambda dx, dy: P.GOLD[5] if dx + dy < -0.9 else P.GOLD[4] if dx * dx + dy * dy > 0.62 else P.GOLD[3])
    c.art(13, 3, "..11..\n.1551.\n155551\n.1111.\n.1551.", P.GOLD, **{"5": P.GOLD[5]})
    p.stamp(c, P.GOLD[0])
    g = [(12, 2), (19, 3), (16, 9), (13, 8)][f]
    p.dots([g, (g[0] + 1, g[1]), (g[0] - 1, g[1]), (g[0], g[1] + 1), (g[0], g[1] - 1)], P.SNOW[5])
    finial(p, 15, -20)
    # strongbox and spilled coins
    r = Pic()
    r.art(2, 24, ".555555.\n54545454\n3cddddc2\n32222221\n3c5dd5c1\n32222221", P.WOOD, **{"5": P.GOLD[4], "4": P.GOLD[5]})
    p.stamp(r)
    p.dots([(11, 29), (12, 30), (14, 30)], P.GOLD[4])
    lantern(p, 8, 14)
    lantern(p, 23, 14)
    hanging(p, 24, 19, 5, 7)
    return p


def finial(p, x, y):
    p.dots([(x, y - 1), (x + 1, y - 1)], P.GOLD[3])
    p.dots([(x, y - 2), (x + 1, y - 2)], P.GOLD[5])
    p.dots([(x, y - 3)], P.GOLD[3])


def add(atlas):
    def four(fn):
        return [fn(i) for i in range(4)]
    emit(atlas, "b/forager", forager(), 2)
    emit(atlas, "b/fishery", fishery(), 2, smoke=(16, -14))
    for s in ("spring", "summer", "autumn", "winter"):
        emit(atlas, f"b/farm/{s}", farm(s), 3)
    emit(atlas, "b/farm", farm("summer"), 3)
    emit(atlas, "b/pasture", four(pasture), 3, 1.5)
    emit(atlas, "b/lumber_camp", lumber_camp(), 2)
    emit(atlas, "b/quarry", quarry(), 2)
    emit(atlas, "b/clay_pit", clay_pit(), 2)
    emit(atlas, "b/mine", four(mine), 2, 5)
    emit(atlas, "b/windmill", four(windmill), 2, 6)
    emit(atlas, "b/sawmill", four(sawmill), 2, 12)
    emit(atlas, "b/brickworks", four(brickworks), 2, 6, smoke=(26, -25))
    emit(atlas, "b/smelter", four(smelter), 2, 6, smoke=(21, -33))
    emit(atlas, "b/toolsmith", four(toolsmith), 2, 7, smoke=(24, -24))
    emit(atlas, "b/weaver", four(weaver), 2, 5, smoke=(5, -15))
    emit(atlas, "b/brewery", four(brewery), 2, 6, smoke=(7, -27))
    emit(atlas, "b/armory", armory(), 2, smoke=(25, -23))
    emit(atlas, "b/mint", four(mint), 2, 4, smoke=(28, -19))
