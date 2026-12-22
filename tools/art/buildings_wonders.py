"""The six wonders: one 4x4 plot each, as tall as the frame allows."""

import math

import palette as P
from buildings_civic import finial, steps
from buildings_kit import (BLUE, COBBLE, SMOOTH, STUCCO, Pic, ashlar, at, contact, cone, dome, door, emit, flag, gable_wall, hanging,
                           lantern, nz, roof_ew, roof_ns, tiles, tower, wall, window, yard)
from buildings_props import bush, cypress, fire, flowers, pot, tree

BRONZE = [P.WOOD[0], P.GOLD[0], P.GOLD[1], P.GOLD[2], P.GOLD[3], P.GOLD[4]]
STAIN = (P.MAGIC[1], P.ROOF_BLUE[2], P.CLOTH_RED[3])


def big_column(p, x, y0, y1, w=4):
    r = Pic()
    for i in range(w):
        r.vl(x + i, y0, y1, P.SNOW[5 if i == 0 else 4 if i == 1 else 3 if i < w - 1 else 1])
    r.hl(x - 1, x + w, y0, P.GOLD[4])
    r.hl(x - 1, x + w, y0 + 1, P.GOLD[2])
    r.hl(x - 1, x + w, y1 - 1, P.SNOW[5])
    r.hl(x - 1, x + w, y1, P.SNOW[2])
    p.stamp(r, P.STONE[1])


def ledge(p, x0, x1, y, h=3, R=P.SNOW, gold=False):
    r = Pic()
    r.rect(x0, y, x1 - x0 + 1, h, R[4])
    r.hl(x0, x1, y, R[5])
    r.hl(x0, x1, y + h - 1, R[2])
    if gold:
        for x in range(x0 + 2, x1 - 1, 4):
            r.dots([(x, y + 1), (x + 1, y + 1)], P.GOLD[3])
    p.stamp(r, P.STONE[1])


# ---------------------------------------------------------------- the great archive

def great_library(f):
    p = Pic()
    yard(p, 0, 34, 64, 30, SMOOTH, 4, R=P.STONE, seed=301, rag=3)
    contact(p, 1, 62, 54)
    # rotunda
    tower(p, 31, 17, -34, 4, SMOOTH, 4, curve=2, even=True)
    for x, w in ((18, 1), (22, 2), (27, 2), (33, 3), (39, 2), (44, 2)):
        window(p, x, -28, w, 12, arch=True, frame=P.STONE[1], sill=P.GOLD[3], glass=STAIN)
    ledge(p, 13, 50, -37, 4, gold=True)
    dome(p, 31, 17, -62, -38, P.WATER, 3, ribs=7, even=True, curve=2)
    for x in range(16, 48, 4):
        p.dot(x, -39 + round(2 * math.sqrt(max(0, 1 - ((x - 31.5) / 17) ** 2))), P.GOLD[4])
    # lantern of learning on the crown
    r = Pic()
    r.rect(28, -72, 8, 9, P.SNOW[4])
    r.vl(35, -72, -64, P.SNOW[2])
    p.stamp(r)
    p.rect(30, -70, 4, 6, P.INK)
    fire(p, 30, -65, f, 4)
    dome(p, 31, 5, -78, -73, P.GOLD, 3, even=True, spec=False)
    finial(p, 31, -79)
    # wings
    for x0, x1 in ((1, 19), (44, 62)):
        wall(p, x0, 10, x1 - x0 + 1, 44, SMOOTH, 4, foot=(SMOOTH, 3), foot_h=4)
        for x in (x0 + 3, x0 + 8, x0 + 13):
            window(p, x, 16, 3, 9, arch=True, frame=P.STONE[1], sill=P.STONE[5])
            window(p, x, 34, 3, 9, arch=True, frame=P.STONE[1], sill=P.STONE[5])
            for i, c in enumerate((P.CLOTH_RED, P.GOLD, P.PINE)):   # shelves behind the glass
                p.dots([(x + i, 41), (x + i, 42)], c[2 + (x + i) % 2], P.CLOTH_RED[1 + i % 2])
        ledge(p, x0, x1, 28, 3)
        roof_ew(p, x0 - 2, x1 + 2, -8, 10, BLUE, 3, back=0, hip=6, hip_back=6)
        finial(p, x0 + 4, -9)
        finial(p, x1 - 5, -9)
    # portico
    wall(p, 15, 12, 34, 38, SMOOTH, 1)
    door(p, 27, 49, 10, 24, R=P.WOOD, i=2, jamb=P.GOLD[3], step=False)
    p.vl(31, 26, 49, P.WOOD[0])
    p.vl(32, 26, 49, P.WOOD[0])
    for y in (31, 38):
        p.dots([(29, y), (34, y)], P.GOLD[4])
    lantern(p, 24, 28)
    lantern(p, 39, 28)
    for x in (14, 20, 40, 46):
        big_column(p, x, 14, 50)
    ledge(p, 11, 52, 7, 6, gold=True)
    gable_wall(p, 31, 20, -11, 0.75, 6, STUCCO, 5, even=True)
    # an open book in the pediment
    b = Pic()
    b.art(23, -4, ".55555.55555.\n5555554555555.\n5444454544445.\n5555554555555.\n5444454544445.\n5555554555555.\n.33333233333.", P.PLASTER)
    b.outline(P.CLOTH_RED[1])
    p.blit(b, 2)
    roof_ns(p, 31, 23, -15, 0.75, 9, BLUE, 3, even=True, barge=P.GOLD)
    finial(p, 31, -16)
    # stairs with stone owls
    steps(p, 17, 46, 51, 5, P.SNOW, grow=1)
    for x in (8, 49):
        r = Pic()
        r.rect(x, 55, 7, 6, P.STONE[4])
        r.hl(x, x + 6, 55, P.STONE[5])
        p.stamp(r)
        r = Pic()
        r.art(x, 45, "4.....4\n4444443\n4141143\n4442443\n3444432\n3434332\n3343432\n.33332.\n..2.2..", P.GOLD, **{"1": P.INK})
        p.stamp(r)
    for x in (2, 60):
        cypress(p, x, 62, 18)
    flag(p, 3, 1, f, h=22, w=9, tall=6)
    flag(p, 60, 1, f + 1, h=22, w=9, tall=6)
    return p


# ---------------------------------------------------------------- the colossus

def limb(p, pts, R=BRONZE, b=3, seed=0):
    """Tapered, cylindrically shaded body part through [(x, y, radius), ...]."""
    r = Pic()
    best = {}
    for (x0, y0, r0), (x1, y1, r1) in zip(pts, pts[1:]):
        lx, ly = x1 - x0, y1 - y0
        ll = lx * lx + ly * ly
        m = max(r0, r1) + 1
        for y in range(math.floor(min(y0, y1) - m), math.ceil(max(y0, y1) + m) + 1):
            for x in range(math.floor(min(x0, x1) - m), math.ceil(max(x0, x1) + m) + 1):
                t = max(0, min(1, ((x - x0) * lx + (y - y0) * ly) / ll)) if ll else 0
                rad = r0 + (r1 - r0) * t
                dx, dy = x - (x0 + lx * t), y - (y0 + ly * t)
                d = math.hypot(dx, dy) / rad
                if d <= 1 and (d < best.get((x, y), (9,))[0]):
                    best[x, y] = (d, (dx + dy * 0.6) / rad)
    for q, (d, s) in best.items():
        i = b + (2 if s < -0.72 else 1 if s < -0.25 else 0 if s < 0.3 else -1 if s < 0.7 else -2)
        r.dot(*q, at(R, i))
    p.stamp(r, R[0])


def colossus(f):
    p = Pic()
    yard(p, 0, 30, 64, 34, COBBLE, 4, R=P.STONE, seed=311, rag=3)
    # reflecting basin around the plinth
    r = Pic()
    r.ellipse(31.5, 46, 30, 16, P.STONE[5])
    p.stamp(r)
    r = Pic()
    r.ellipse(31.5, 46, 27, 13.4, lambda dx, dy: None)
    for y in range(32, 61):
        for x in range(4, 60):
            if ((x - 31.5) / 27.3) ** 2 + ((y - 46) / 13.6) ** 2 <= 1:
                n = nz((x + f * 2) // 4, y, 3)
                r.dot(x, y, P.WATER[2] if y < 36 else P.WATER[5] if n > 0.93 else P.WATER[4] if n > 0.72 else P.WATER[3])
    p.stamp(r, P.STONE[2])
    for y in range(47, 60):     # broken golden reflection
        for x in range(26, 39):
            if (y + f) % 3 and nz(x // 3, y, f) > 0.6:
                p.dot(x, y, P.GOLD[4 if y % 2 else 3])
    # stepped plinth
    for x0, x1, y0, y1 in ((10, 53, 30, 50), (14, 49, 18, 40)):
        r = Pic()
        r.fill(x0, y0, x1 - x0 + 1, y1 - y0 + 1, SMOOTH, 3)
        r.rect(x0, y0, x1 - x0 + 1, 5, P.STONE[4])
        r.hl(x0, x1, y0 + 5, P.STONE[5])
        r.shade([(x, y) for x in range(x1 - 3, x1 + 1) for y in range(y0 + 5, y1 + 1)])
        p.stamp(r)
    r = Pic()       # bronze relief of a sun over waves
    r.rect(22, 27, 20, 10, P.GOLD[1])
    p.stamp(r, P.GOLD[3])
    p.art(26, 28, ".....45.....\n..4.4554.4..\n...455554...\n4.45555554.4\n............\n.44..44..44.\n4..44..44..4", P.GOLD)
    for x in (16, 45):
        hanging(p, x, 26, 3, 11, emblem=False)
    # cape behind the figure
    r = Pic()
    for y in range(-34, 17):
        w = 9 + (y + 34) * 0.17
        for x in range(round(33 - w), round(34 + w)):
            k = (x + (y // 9)) % 5
            r.dot(x, y, P.WATER[1 + (k in (1, 2)) + (k == 2 and x < 32)])
    p.stamp(r)
    # legs, planted wide
    limb(p, [(27, -4, 5), (25, 7, 4), (24, 9, 3.4), (23, 18, 3)])
    limb(p, [(37, -4, 5), (39, 7, 4), (40, 9, 3.4), (41, 18, 3)], b=3)
    for x, s in ((22, -1), (42, 1)):
        limb(p, [(x, 20, 2.6), (x + 2 * s, 21, 2.2)])
        p.hl(x - 3, x + 3, 13, P.GOLD[5])
    # greave ridges
    p.vl(23, 9, 17, P.GOLD[4])
    p.vl(40, 9, 17, P.GOLD[4])
    # skirt of leather strips
    r = Pic()
    for y in range(-13, 1):
        w = 8 + (y + 13) * 0.32
        for x in range(round(32 - w), round(33 + w)):
            k = (x + 40) % 4
            r.dot(x, y, at(BRONZE, 1 if k == 3 else (4 if x < 29 else 3 if x < 36 else 2) - (y > -2)))
    p.stamp(r, BRONZE[0])
    # torso
    limb(p, [(32, -31, 10.5), (32, -24, 9.5), (32, -14, 7.2)])
    p.dots([(x, -28 + (abs(x - 32) < 3)) for x in range(25, 40) if x != 32], BRONZE[2])
    p.vl(32, -33, -17, BRONZE[2])
    for y in (-24, -20):
        p.hl(29, 35, y, BRONZE[2])
    p.rect(24, -14, 17, 2, P.GOLD[5])
    p.hl(24, 40, -12, P.GOLD[1])
    p.art(30, -15, ".55.\n5325\n5235\n.55.", P.GOLD)
    # shield arm
    limb(p, [(43, -34, 4.6), (47, -25, 3.6), (46, -15, 3)])
    r = Pic()
    r.ellipse(50, -14, 9, 11, lambda dx, dy: P.TEAM[3] if dx + dy < -0.75 and dx * dx + dy * dy < 0.66 else
              P.GOLD[4] if dx * dx + dy * dy > 0.7 and dx < 0.1 else P.GOLD[2] if dx * dx + dy * dy > 0.7 else P.TEAM[1] if dx + dy > 0.6 else P.TEAM[2])
    r.art(46, -19, "....5....\n.5..5..5.\n..54445..\n..44544..\n555454555\n..44544..\n..54445..\n.5..5..5.\n....5....", P.GOLD)
    p.stamp(r, BRONZE[0])
    # torch arm raised to the north-west
    limb(p, [(21, -34, 4.8), (13, -42, 3.6), (13, -54, 3)])
    # shoulders
    limb(p, [(22, -34, 5), (23, -33, 4.6)])
    limb(p, [(42, -34, 5), (41, -33, 4.6)])
    # head, helm and rays
    for k in range(7):
        a = math.pi * (0.12 + 0.76 * k / 6)
        x, y = 32 - math.cos(a) * 14, -47 - math.sin(a) * 13
        q = Pic()
        q.line(32 - math.cos(a) * 6, -47 - math.sin(a) * 6, x, y, P.GOLD[4], 2)
        p.stamp(q, BRONZE[0])
        p.dot(round(x), round(y), P.GOLD[5])
    limb(p, [(32, -40, 3.6), (32, -38, 4)])
    limb(p, [(32, -48, 6.6), (32, -45, 5.6)])
    r = Pic()       # crest helm
    for y in range(-56, -47):
        w = math.sqrt(max(0, 1 - ((y + 48) / 8.6) ** 2)) * 7.4
        for x in range(round(32 - w), round(32 + w) + 1):
            r.dot(x, y, P.GOLD[5] if x < 28 else P.GOLD[4] if x < 34 else P.GOLD[3] if x < 37 else P.GOLD[2])
    r.hl(25, 39, -48, P.GOLD[2])
    p.stamp(r, BRONZE[0])
    p.rect(28, -46, 2, 1, P.INK)
    p.rect(34, -46, 2, 1, P.INK)
    p.dots([(28, -47), (29, -47), (34, -47), (35, -47)], BRONZE[1])
    p.vl(32, -46, -44, P.GOLD[5])
    p.dot(33, -44, BRONZE[2])
    p.hl(30, 34, -41, BRONZE[1])
    for x, y in ((26, -42), (27, -40), (28, -39), (30, -38), (32, -38), (34, -38), (36, -39), (37, -40), (38, -42), (29, -40), (31, -39), (33, -39), (35, -40)):
        p.dot(x, y, BRONZE[2 if x > 32 else 3])
    # torch
    r = Pic()
    r.art(9, -66, "555555554\n.4444443.\n..44433..\n...443...\n...443...\n...443...\n...443...\n...443...\n...432...\n...432...\n...432...\n...432...", P.GOLD)
    p.stamp(r, BRONZE[0])
    limb(p, [(13, -56, 3), (14, -56, 3)])
    p.dots([(11, -55), (13, -55), (15, -55)], BRONZE[2])
    big_fire(p, 13, -67, 5, 13, f)
    # verdigris
    for x, y in ((26, -26), (37, -8), (25, 3), (41, 4), (38, -20), (24, -8), (46, -22), (33, -4), (16, -44)):
        p.dots([(x, y), (x, y + 1)], P.WATER[4 if x < 32 else 3])
    return p


def big_fire(p, cx, y0, hw, h, f):
    """Tall flame standing on row y0."""
    r = Pic()
    for y in range(h):
        t = y / h
        sway = math.sin(t * 4 + f * math.pi / 2) * 1.6 * t
        w = hw * (1 - t) ** 0.7 * (0.75 + 0.35 * math.sin(math.pi * min(1, t * 1.5 + 0.2)))
        for x in range(math.floor(cx - w + sway), math.ceil(cx + w + sway) + 1):
            d = abs(x - cx - sway) / max(w, 0.7) + t * 0.55
            if abs(x - cx - sway) > w + 0.3:
                continue
            c = P.FIRE[5 if d < 0.35 else 4 if d < 0.75 else 3 if d < 1.1 else 2]
            r.dot(x, y0 - y, c, c)
    s = Pic()
    s.blit(r)
    s.outline(P.FIRE[1])
    p.blit(s)
    x = cx + (f * 3 - 4)
    p.dots([(x, y0 - h - f), (cx - 3 + f, y0 - h + 2 - f * 2)], P.FIRE[4], P.FIRE[4])


# ---------------------------------------------------------------- the hanging gardens

def hanging_gardens(f):
    p = Pic()
    yard(p, 0, 40, 64, 24, SMOOTH, 3, R=P.SAND, seed=321, rag=3)
    block = ashlar(P.SAND, 5, 9)
    tiers = [(1, 62, 56), (7, 56, 36), (13, 50, 16), (19, 44, -4)]
    for k, (x0, x1, yb) in enumerate(tiers):
        top = yb - 19
        r = Pic()
        r.fill(x0, top + 5, x1 - x0 + 1, yb - top - 4, block, 3)
        for y in range(top - 6, top + 5):       # planted terrace seen from above
            for x in range(x0, x1 + 1):
                n = nz(x, y, k)
                r.dot(x, y, at(P.FOLIAGE, 3 + (n > 0.75) - (n < 0.25)))
        r.hl(x0, x1, top + 5, P.SAND[5])
        r.hl(x0, x1, top + 6, P.SAND[4])
        r.hl(x0, x1, top + 7, P.SAND[1])
        r.hl(x0, x1, yb, P.SAND[1])
        r.shade([(x, y) for x in range(x1 - 2, x1 + 1) for y in range(top + 5, yb + 1)])
        p.stamp(r)
        # arcade
        n = (x1 - x0 + 1) // 10
        for i in range(n):
            ax = x0 + 3 + round(i * (x1 - x0 - 10) / max(1, n - 1))
            if abs(ax + 2.5 - 31.5) < 5:
                continue
            for y in range(top + 10, yb):
                for x in range(ax, ax + 6):
                    d = math.hypot(x - ax - 2.5, min(0, y - top - 13))
                    if d < 3.2:
                        p.dot(x, y, P.INK if d < 2.6 and x > ax else P.INK_SOFT, P.WINDOW_LIT[0] if y > yb - 5 and x > ax else None)
            p.hl(ax, ax + 5, top + 9, P.ROOF_BLUE[4])
            p.dot(ax + 2, top + 9, P.GOLD[4])
        # trees and flowers on the terrace
        seedbase = k * 7
        for i, x in enumerate(range(x0 + 4, x1 - 2, 9)):
            if abs(x - 31.5) < 6:
                continue
            kind = (i + k) % 3
            if kind == 0:
                cypress(p, x, top + 1, 13)
            elif kind == 1:
                tree(p, x, top + 2, 4, P.BLOSSOM if k % 2 else P.FOLIAGE, 3, dots=None if k % 2 else P.AUTUMN[3], seed=seedbase + i)
            else:
                bush(p, x - 4, top - 4, 9, 7, P.FOLIAGE, dots=P.MAGIC[3] if k % 2 else P.CLOTH_RED[3], seed=seedbase + i)
        flowers(p, x0 + 1, top + 1, x1 - x0 - 1, 4, k, 0.3)
        # vines spilling over the parapet
        for x in range(x0, x1 + 1):
            if abs(x - 31.5) < 5:
                continue
            m = nz(x // 3, k, 5)
            drop = round(2 + 9 * m * nz(x, k, 6)) if m > 0.32 else 1
            for j in range(drop):
                q = nz(x, j, k, 8)
                c = at(P.FOLIAGE, 4 - (j > 1) - (j > drop - 2) + (q > 0.85))
                if q < 0.1:
                    c = (P.BLOSSOM[3], P.MAGIC[4], P.GOLD[4], P.CLOTH_RED[3])[k]
                p.dot(x, top + 4 + j, c)
    # crowning pavilion
    wall(p, 24, -44, 16, 20, block, 3)
    for x in range(28, 36):
        for y in range(-38, -24):
            if math.hypot(x - 31.5, min(0, y + 34)) < 4:
                p.dot(x, y, P.ROOF_BLUE[0] if y < -30 else P.WATER[3])
    for x in (23, 38):
        big_column(p, x, -44, -25, 3)
    ledge(p, 21, 42, -48, 4, P.SAND, gold=True)
    dome(p, 31, 9, -63, -49, P.ROOF_BLUE, 3, ribs=5, even=True)
    finial(p, 31, -64)
    palm(p, 20, -23, 1)
    palm(p, 44, -23, 2)
    # the cascade
    for y in range(-27, 57):
        w = 3
        for x in range(31 - w + 0, 33 + w):
            level = next((t for t in tiers if t[2] - 25 <= y <= t[2]), None)
            pool = level and y < level[2] - 13
            ph = (y - f * 2 + (x * 5) % 7) % 8
            edge = x in (31 - w, 32 + w)
            c = P.WATER[2] if edge else P.WATER[5 if ph < 2 else 4 if ph < 5 else 3]
            if pool:
                c = P.WATER[3] if nz(x, y, f) < 0.8 else P.WATER[5]
            p.dot(x, y, c)
    for _, _, yb in tiers:
        for x in range(27, 37):
            if nz(x, yb, f) > 0.3:
                p.dot(x, yb - (nz(x, f) > 0.6), P.SNOW[5])
            if nz(x, yb, f, 2) > 0.65:
                p.dot(x, yb - 2, P.WATER[5])
    r = Pic()
    r.ellipse(31.5, 59, 13, 4, lambda dx, dy: P.WATER[4] if nz(int(dx * 9 + f), int(dy * 5), 3) > 0.7 else P.WATER[3])
    p.stamp(r, P.SAND[4])
    p.dots([(27, 58), (30, 57), (33, 57), (35, 58), (31, 59)], P.SNOW[5])
    for x in (12, 47):
        pot(p, x, 58)
        bush(p, x - 2, 52, 9, 7, dots=P.BLOSSOM[3], seed=x)
    for x in (4, 54):
        hanging(p, x, 45, 5, 9)
    return p


def palm(p, x, y, seed):
    r = Pic()
    for j in range(13):
        r.dot(x + round(math.sin(j / 5) * (1 if seed % 2 else -1)), y - j, P.EARTH[4 if j % 2 else 3])
        r.dot(x + 1 + round(math.sin(j / 5) * (1 if seed % 2 else -1)), y - j, P.EARTH[2])
    p.stamp(r)
    cx, cy = x + (1 if seed % 2 else 0), y - 13
    r = Pic()
    for a, n in ((-0.2, 8), (0.5, 7), (1.1, 5), (2.0, 5), (2.65, 7), (3.35, 8), (4.2, 5), (5.2, 5)):
        for d in range(n):
            px = cx + math.cos(a) * d
            py = cy - math.sin(a) * d * 0.6 + (d / 4) ** 2
            r.dot(round(px), round(py), P.PINE[4 if d % 2 else 3])
            r.dot(round(px), round(py) + 1, P.PINE[2])
    p.stamp(r)


# ---------------------------------------------------------------- the grand cathedral

def spire(p, cx, hw, base, top, R=BLUE):
    cone(p, cx, hw, top, base, R, 3, curve=1, even=True)
    finial(p, cx, top - 1)


def lancet(p, x, y, w=3, h=12, glass=STAIN):
    window(p, x, y, w, h, arch=True, frame=P.STONE[1], sill=P.STONE[5], glass=glass)
    cols = (P.CLOTH_RED[3], P.GOLD[4], P.ROOF_BLUE[4], P.MAGIC[3], P.WATER[4])
    for j in range(1, h):
        for i in range(w):
            c = cols[int(nz(i, j // 2, x) * 5)]
            p.dot(x + i, y + j, c if (i + j) % 3 else P.MAGIC[1], c)


def grand_cathedral(f):
    p = Pic()
    yard(p, 0, 40, 64, 24, SMOOTH, 4, R=P.STONE, seed=331, rag=3)
    contact(p, 2, 61, 58)
    # crossing spire and choir behind the nave
    tower(p, 31, 7, -52, -14, SMOOTH, 4, curve=1, even=True)
    for x in (27, 31, 35):
        lancet(p, x, -46, 2, 10)
    ledge(p, 23, 40, -55, 3, P.STONE, gold=True)
    spire(p, 31, 9, -56, -96)
    for x in (23, 39):
        spire(p, x, 2, -54, -66)
    # transept arms and flying buttresses
    for x0, x1 in ((0, 10), (53, 63)):
        wall(p, x0, 4, x1 - x0 + 1, 52, SMOOTH, 3, foot=(SMOOTH, 2), foot_h=3)
        lancet(p, x0 + 4, 14, 3, 14)
        lancet(p, x0 + 4, 36, 3, 14)
        roof_ew(p, x0 - 1, x1 + 1, -8, 4, BLUE, 3, back=1)
    # nave front
    gable_wall(p, 31, 14, -26, 1.1, 57, SMOOTH, 4, even=True, foot=(SMOOTH, 3), foot_h=3)
    roof_ns(p, 31, 16, -30, 1.1, 16, BLUE, 3, even=True, barge=P.GOLD)
    finial(p, 31, -31)
    p.art(29, -20, "..44..\n..44..\n555554\n..44..\n..44..\n..44..", P.GOLD)
    # rose window
    r = Pic()

    def rose(dx, dy):
        d, a = math.hypot(dx, dy), math.atan2(dy, dx)
        petal = int((a + math.pi) / (2 * math.pi) * 12 + 0.5) % 12
        if d < 0.2:
            return P.GOLD[5]
        if 0.52 < d < 0.62:
            return P.STONE[1]
        ramp = (P.CLOTH_RED, P.ROOF_BLUE, P.MAGIC)[petal % 3]
        return ramp[3] if d < 0.52 else (P.GOLD, P.MAGIC, P.WATER)[petal % 3][4]
    r.ellipse(31.5, 0.5, 9, 9, rose)
    for q in list(r.p):
        if r.p[q] != P.STONE[1]:
            r.dot(*q, r.p[q], r.p[q])
    p.blit(_ring(31.5, 0.5, 11))
    p.blit(r)
    ledge(p, 18, 45, 13, 3, P.STONE, gold=True)
    # gallery of saints
    for x in range(20, 44, 4):
        p.rect(x, 18, 3, 7, P.STONE[1])
        p.art(x, 19, ".5.\n444\n544\n443\n.4.\n.3.", P.PLASTER)
    p.hl(18, 45, 25, P.STONE[5])
    p.hl(18, 45, 26, P.STONE[2])
    # great recessed portal
    for i, c in enumerate((P.STONE[5], P.STONE[2], P.GOLD[3], P.STONE[1], P.WOOD[2])):
        w = 9.5 - i * 1.1
        for y in range(27, 58):
            for x in range(20, 44):
                if math.hypot(x - 31.5, min(0, y - 38)) <= w and (y >= 38 or math.hypot(x - 31.5, y - 38) <= w):
                    p.dot(x, y, c)
    for x in range(27, 37):
        for y in range(42, 58):
            p.dot(x, y, P.WOOD[1 if x in (31, 32) else 3 if x % 2 else 2])
        p.dot(x, 41, P.GOLD[3])
    for y in range(34, 41):
        for x in range(27, 37):
            if math.hypot(x - 31.5, y - 38) < 4.6:
                c = (P.GOLD[4], P.CLOTH_RED[3], P.ROOF_BLUE[4])[int(nz(x // 2, y // 2, 4) * 3)]
                p.dot(x, y, c, c)
    p.dots([(30, 50), (33, 50)], P.GOLD[5])
    # twin towers
    for x0 in (7, 43):
        wall(p, x0, -38, 14, 96, SMOOTH, 4, foot=(SMOOTH, 3), foot_h=4, east=2)
        for bx in (x0 - 1, x0 + 11):     # buttresses
            r = Pic()
            r.rect(bx, -34, 4, 92, P.STONE[4])
            r.vl(bx, -34, 57, P.STONE[5])
            r.rect(bx + 2, -34, 2, 92, P.STONE[3 if bx < x0 else 2])
            for y in (-34, 0, 30):
                r.rect(bx, y, 4, 2, P.STONE[5])
                r.hl(bx, bx + 3, y + 2, P.STONE[2])
            p.stamp(r)
            q = Pic()
            q.art(bx, -41, "..4.\n.44.\n.43.\n443.\n4433\n4332", P.STONE)
            p.stamp(q)
        for y in (-12, 24):
            p.hl(x0 + 3, x0 + 10, y, P.STONE[5])
            p.hl(x0 + 3, x0 + 10, y + 1, P.STONE[1])
        lancet(p, x0 + 5, -32, 4, 16)
        lancet(p, x0 + 5, -4, 4, 18)
        door(p, x0 + 4, 57, 6, 13, R=P.WOOD, i=2, jamb=P.GOLD[3], step=False)
        hanging(p, x0 + 5, 29, 4, 11, emblem=False)
        spire(p, x0 + 6, 8, -40, -76)
        # belfry gablets on the spire
        for y in (-52,):
            p.rect(x0 + 6, y, 2, 4, P.INK)
            p.hl(x0 + 6, x0 + 7, y - 1, P.GOLD[4])
    steps(p, 20, 43, 58, 3, P.STONE)
    c = P.FIRE[4 + f % 2]
    for x in (22, 41):
        p.dot(x, 52 - f % 2, c, c)
        p.dot(x, 53, P.FIRE[3], P.FIRE[4])
        p.vl(x, 54, 57, P.GOLD[2])
    return p


def _ring(cx, cy, r):
    q = Pic()
    q.ellipse(cx, cy, r, r, lambda dx, dy: P.STONE[5] if dx + dy < 0 else P.STONE[2])
    return q.outline()


# ---------------------------------------------------------------- the sky observatory

def orbit(p, cx, cy, rx, ry, tilt, front, R=P.GOLD, planet=None, ph=0):
    """Half of a tilted brass ring; `front` picks the near half."""
    q = Pic()
    ct, st = math.cos(tilt), math.sin(tilt)
    for k in range(400):
        a = 2 * math.pi * k / 400
        if (math.sin(a) > 0) != front:
            continue
        x, y = math.cos(a) * rx, math.sin(a) * ry
        q.dot(round(cx + x * ct - y * st), round(cy + x * st + y * ct), R[4 if math.cos(a) < 0.2 else 3])
    p.blit(q.outline(P.WOOD[0]))
    if planet:
        a = ph
        if (math.sin(a) > 0) == front:
            x, y = math.cos(a) * rx, math.sin(a) * ry
            px, py = round(cx + x * ct - y * st), round(cy + x * st + y * ct)
            b = Pic()
            b.ellipse(px, py, planet[1], planet[1], lambda dx, dy: planet[0][5 if dx + dy < -0.7 else 4 if dx + dy < 0.5 else 2])
            b.outline()
            for u, c in b.p.items():
                p.dot(*u, c, c if c != P.INK else None)


def sky_observatory(f):
    p = Pic()
    n = 8
    yard(p, 0, 38, 64, 26, SMOOTH, 3, R=P.STONE, seed=341, rag=3)
    contact(p, 2, 61, 57)
    night = tiles(P.MAGIC)
    # ring hall with corner domes
    wall(p, 3, 26, 58, 30, SMOOTH, 4, foot=(SMOOTH, 3), foot_h=4)
    for x in (13, 19, 41, 47):
        window(p, x, 33, 3, 12, arch=True, frame=P.STONE[1], sill=P.GOLD[3], glass=(P.MAGIC[1], P.ROOF_BLUE[2], P.MAGIC[4]))
    ledge(p, 2, 61, 24, 4, P.STONE, gold=True)
    # tower
    tower(p, 31, 14, -32, 30, SMOOTH, 4, curve=2, even=True, taper=2)
    for y in (-14, 6):
        for x in range(17, 47):
            d = (x - 31.5) / 14
            if abs(d) < 0.94:
                p.dot(x, y + round(2 * math.sqrt(1 - d * d)), P.GOLD[4 if d < 0.2 else 2])
                p.dot(x, y + 1 + round(2 * math.sqrt(1 - d * d)), P.MAGIC[1])
    for x, w in ((21, 2), (30, 4), (40, 2)):
        for y in (-27, -7, 13):
            window(p, x, y, w, 9, arch=True, frame=P.STONE[1], sill=P.STONE[5], glass=(P.MAGIC[1], P.ROOF_BLUE[2], P.MAGIC[4]))
    # constellation frieze
    for x, y in ((25, -30), (28, -31), (35, -31), (38, -30)):
        p.dot(x, y + 1, P.GOLD[4])
    # portal
    wall(p, 23, 32, 18, 25, SMOOTH, 5, foot=(SMOOTH, 3), foot_h=3)
    door(p, 27, 56, 10, 18, R=P.MAGIC, i=1, jamb=P.GOLD[3], step=False)
    p.vl(31, 40, 56, P.MAGIC[0])
    p.vl(32, 40, 56, P.MAGIC[0])
    p.art(28, 43, "..4..4..\n.44..44.\n44....44\n44....44\n.44..44.\n..4..4..", P.GOLD)
    gable_wall(p, 31, 9, 26, 0.7, 33, SMOOTH, 5, even=True)
    roof_ns(p, 31, 11, 23, 0.7, 5, night, 2, even=True, barge=P.GOLD)
    for cx in (7, 55):
        tower(p, cx, 6, 16, 56, SMOOTH, 4, curve=2, even=True)
        for y in (22, 38):
            window(p, cx, y, 2, 8, arch=True, frame=P.STONE[1], sill=P.STONE[5], glass=(P.MAGIC[1], P.ROOF_BLUE[2], P.MAGIC[4]))
        ledge(p, cx - 7, cx + 8, 13, 3, P.STONE)
        dome(p, cx, 7, 2, 12, P.MAGIC, 2, ribs=3, even=True)
        finial(p, cx, 1)
    # rear half of the orrery, the dome, then the near half
    cy = -48
    a = 2 * math.pi * f / n
    bodies = ((30, 9, -0.35, (P.WATER, 2.4), a), (25, 7, 0.45, (P.FIRE, 1.9), -a + 2))
    for rx, ry, tilt, body, ph in bodies:
        orbit(p, 31.5, cy, rx, ry, tilt, False, planet=body, ph=ph)
    ledge(p, 13, 50, -36, 5, P.STONE, gold=True)
    dome(p, 31, 17, -64, -37, P.MAGIC, 2, ribs=6, even=True, curve=2)
    for x, y in ((22, -52), (24, -46), (19, -43), (41, -50), (44, -43), (38, -42), (26, -57), (27, -41)):   # inlaid stars
        c = P.GOLD[5 if (x + f) % 4 == 0 else 4]
        p.dot(x, y, c, c)
        if (x + f) % 4 == 0:
            p.dots([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], P.GOLD[3])
    # open slit with the great telescope
    r = Pic()
    for y in range(-64, -38):
        for x in range(30, 37):
            r.dot(x + (y + 38) // 9, y, P.INK if x > 30 else P.INK_SOFT)
    r.outline(P.GOLD[3])
    for q, c in r.p.items():
        if q in p.p:
            p.dot(*q, c)
    r = Pic()
    for i in range(30):
        x, y = 32 + i * 0.55, -42 - i * 0.95
        w = 2 if i < 12 else 3 if i < 25 else 4
        for k in range(-w, w + 1):
            c = P.GOLD[5 if k == -w + 1 else 4 if k < 0 else 3 if k < w - 1 else 1]
            if i in (12, 13, 25, 26):
                c = P.WOOD[3 if k < 1 else 1]
            r.dot(round(x + k * 0.87), round(y + k * 0.5), c)
            r.dot(round(x + k * 0.87), round(y + k * 0.5) + 1, c)
    p.stamp(r)
    for k in range(-3, 4):
        c = P.WATER[5 if k < 0 else 4]
        p.dot(round(49 + k * 0.87), round(-71 + k * 0.5), c, P.SNOW[5])
    for rx, ry, tilt, body, ph in bodies:
        orbit(p, 31.5, cy, rx, ry, tilt, True, planet=body, ph=ph)
    steps(p, 24, 39, 57, 3, P.STONE)
    for x in (16, 45):
        bush(p, x, 52, 7, 6, P.PINE, dots=P.MAGIC[4], seed=x)
    hanging(p, 24, 38, 2, 12, emblem=False)
    hanging(p, 38, 38, 2, 12, emblem=False)
    return p


# ---------------------------------------------------------------- the hearth tree

def leaf_blob(p, cx, cy, rx, ry, seed, b=3, R=P.FOLIAGE, blossom=0.05):
    r = Pic()
    for y in range(math.floor(cy - ry - 1), math.ceil(cy + ry + 2)):
        for x in range(math.floor(cx - rx - 1), math.ceil(cx + rx + 2)):
            dx, dy = (x - cx) / rx, (y - cy) / ry
            a = math.atan2(dy, dx)
            edge = 1 + 0.07 * math.sin(a * 9 + seed) + 0.05 * math.sin(a * 5 + seed * 2)
            if math.hypot(dx, dy) > edge:
                continue
            # overlapping leaf clumps, each lit on its upper-left
            row = (y + 200) // 4
            col = (x + (row % 2) * 3 + 200) // 6
            lx, ly = (x + (row % 2) * 3 + 200) % 6, (y + 200) % 4
            lit = -(dx * 0.8 + dy) + (nz(col, row, seed) - 0.5) * 0.7
            i = b + (2 if lit > 1.05 else 1 if lit > 0.45 else 0 if lit > -0.25 else -1 if lit > -0.85 else -2)
            if (ly == 3 and lx not in (2, 3)) or (ly == 2 and lx == 0):
                i -= 1
            elif ly == 0 and 1 < lx < 4 and lit > 0:
                i += 1
            r.dot(x, y, at(R, i))
            n = nz(x, y, seed, 3)
            if n < blossom / 3 and lit > -0.6:     # blossom sprays
                c = (P.GOLD, P.BLOSSOM)[int(nz(x, y, seed, 4) * 2)]
                r.dots([(x, y), (x + 1, y)], c[4])
                r.dot(x, y - 1, c[5])
    p.stamp(r, P.PINE[0])


def world_tree(f):
    p = Pic()
    # sacred glade
    for y in range(30, 64):
        for x in range(0, 64):
            d = math.hypot((x - 31.5) / 32, (y - 46) / 18) + (nz(x // 2, y // 2, 5) - 0.5) * 0.12
            if d < 1:
                n = nz(x, y, 6)
                p.dot(x, y, at(P.MEADOW, 3 + (n > 0.88) - (n < 0.1) - (d > 0.9)))
    flowers(p, 5, 44, 54, 17, 5, 0.06, (P.GOLD[5], P.BLOSSOM[4], P.MAGIC[4]))
    # far canopy
    for i, (x, y, rx, ry) in enumerate(((14, -48, 17, 13), (49, -50, 17, 13), (31, -64, 19, 13), (4, -32, 14, 11), (59, -34, 14, 11))):
        leaf_blob(p, x, y, rx, ry, i, 2)
    # trunk: flaring roots, twisted bark
    r = Pic()
    for y in range(-34, 57):
        if y < 20:
            half = 9 + max(0, (-14 - y)) * 0.35 + max(0, y) * 0.12
        else:
            half = 11.4 + ((y - 20) / 36) ** 2.6 * 17
        for x in range(math.floor(31.5 - half), math.ceil(31.5 + half) + 1):
            d = (x - 31.5) / half
            if y > 46 and nz(int(d * 6 + 20), 9) * 11 < y - 47:     # split into separate roots
                continue
            tw = math.sin((d * 5.5) + y * 0.07) + 0.35 * math.sin(d * 13 - y * 0.12)
            i = 3 + (1 if d < -0.35 else 0 if d < 0.35 else -1) + (tw > 0.85) - (tw < -0.55) - (d > 0.8)
            r.dot(x, y, at(P.WOOD, i))
    p.stamp(r)
    for x0, y0, x1, y1, w in ((24, -18, 6, -34, 4), (39, -20, 58, -36, 4), (30, -26, 26, -48, 4)):       # boughs
        limb(p, [(x0, y0, w), (x1, y1, w - 2)], P.WOOD, 3)
    # moss on the lit side
    for i in range(46):
        y = int(nz(i, 1) * 70) - 18
        x = 21 + int(nz(i, 2) * 5)
        if p.p.get((x, y)) in P.WOOD:
            p.dots([(x, y), (x + 1, y)], P.FOLIAGE[4 if i % 3 else 5])
    # the hearth within the hollow
    for i, c in enumerate((P.WOOD[5], P.WOOD[0], P.FIRE[0])):
        w = 8.5 - i * 1.4
        for y in range(18, 52):
            for x in range(22, 42):
                if ((x - 31.5) / w) ** 2 + (min(0, y - 33) / (w * 1.5)) ** 2 <= 1 and y < 52 - i:
                    p.dot(x, y, c, P.FIRE[1] if i == 2 else None)
    for y in range(24, 50):
        for x in range(26, 38):
            if math.hypot((x - 31.5) / 5.6, (y - 42) / 13) < 0.9:
                p.dot(x, y, P.FIRE[1], P.FIRE[2])
    big_fire(p, 31, 48, 5, 17, f)
    r = Pic()
    for x in range(24, 40):
        r.rect(x, 49, 1, 3, P.STONE[4 if x % 4 else 2])
        r.dot(x, 49, P.STONE[5])
    p.stamp(r)
    # carved runes glowing up the trunk
    for i, (x, y) in enumerate(((31, 12), (31, 3), (31, -6), (31, -15))):
        c = P.GOLD[5 if (i + f) % 4 < 2 else 3]
        glyph = ((0, -1), (0, 0), (0, 1), (0, 2), (1 - i % 2 * 2, 0 if i < 2 else 1), (2 - i % 2 * 4, -1 if i < 2 else 2))
        for q in ((x + gx, y + gy) for gx, gy in glyph):
            p.dot(*q, c, c)
    # near canopy
    near = ((9, -26, 14, 10), (54, -28, 14, 10), (21, -40, 15, 11), (43, -42, 15, 11), (32, -55, 17, 12), (31, -34, 12, 8))
    for i, (x, y, rx, ry) in enumerate(near):
        leaf_blob(p, x, y, rx, ry, i + 10, 3, blossom=0.07)
    # lanterns on long cords
    for i, (x, y0, y1) in enumerate(((3, -18, 6), (11, -16, -4), (18, -28, 3), (46, -30, 4), (53, -18, -5), (61, -20, 5))):
        s = round(math.sin(f * math.pi / 2 + i))
        p.vl(x, y0, y1 - 1, P.GOLD[1])
        q = Pic()
        q.art(x - 1 + (s if y1 > 0 else 0), y1, "343\n454\n454\n.3.", P.GOLD)
        for u in list(q.p):
            q.dot(*u, q.p[u], P.WINDOW_LIT[2] if q.p[u] in (P.GOLD[5], P.GOLD[4]) else P.WINDOW_LIT[1])
        p.stamp(q)
    # drifting motes
    for i in range(16):
        x = 2 + int(nz(i, 31) * 60)
        y = int(nz(i, 32) * 110) - 64 - f * 2 + round(math.sin(i + f) * 1)
        c = (P.GOLD[5], P.GOLD[4], P.BLOSSOM[5])[i % 3]
        if (i + f) % 4:
            p.dot(x, y, c, c)
    # standing stones and offerings
    for x, y, h in ((3, 47, 11), (12, 56, 9), (47, 56, 9), (56, 47, 11)):
        r = Pic()
        for j in range(h):
            w = 5 if j > 1 else 3
            for i in range(w):
                r.dot(x + i + (0 if j > 1 else 1), y - h + j, at(P.STONE, 5 - i + (i == 4) if i < 3 else 2))
        p.stamp(r)
        c = P.WATER[5 if (f + x) % 4 < 2 else 4]
        p.dots([(x + 2, y - h + 3), (x + 1, y - h + 4), (x + 3, y - h + 4), (x + 2, y - h + 6)], c, c)
    for i in range(4):
        p.hl(28 - (i % 2), 35 + (i % 2), 54 + i * 3, P.STONE[5])
        p.hl(28 - (i % 2), 35 + (i % 2), 55 + i * 3, P.STONE[3])
    flag(p, 9, 62, f, h=20, w=8, tall=5)
    flag(p, 51, 62, f, h=20, w=8, tall=5)
    return p


def add(atlas):
    def loop(fn, n=4):
        return [fn(i) for i in range(n)]
    emit(atlas, "b/great_library", loop(great_library), 4, 6)
    emit(atlas, "b/colossus", loop(colossus), 4, 6)
    emit(atlas, "b/hanging_gardens", loop(hanging_gardens), 4, 7)
    emit(atlas, "b/grand_cathedral", loop(grand_cathedral), 4, 5)
    emit(atlas, "b/sky_observatory", loop(sky_observatory, 8), 4, 4)
    emit(atlas, "b/world_tree", loop(world_tree), 4, 5)
