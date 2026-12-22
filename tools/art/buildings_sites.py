"""Construction scaffolds and ruins for every footprint size."""

import palette as P
from buildings_kit import RUBBLE, SMOOTH, Pic, at, emit, nz, yard
from buildings_props import barrel, block, crate, log_pile, pile, plank_stack, rock, sack


def _pole(p, x, y0, y1):
    p.vl(x, y0, y1, P.WOOD[4])
    p.vl(x + 1, y0, y1, P.WOOD[1])


def _deck(p, x0, x1, y):
    r = Pic()
    for x in range(x0, x1 + 1):
        r.dot(x, y, P.WOOD[5 if x % 6 else 3])
        r.dot(x, y + 1, P.WOOD[3 if x % 6 else 2])
    p.stamp(r)


def _ladder(p, x, y0, y1):
    p.vl(x, y0, y1, P.WOOD[5])
    p.vl(x + 4, y0, y1, P.WOOD[3])
    for y in range(y0 + 1, y1, 3):
        p.hl(x + 1, x + 3, y, P.WOOD[4])


def scaffold(size):
    p = Pic()
    s = size * 16
    yard(p, 0, 0, s, s, seed=400 + size, rag=2)
    m = 1 if size == 1 else 3
    base = s - (3 if size == 1 else 6)
    # foundation ring
    for x0, y0, w, h in ((m, m + 2, s - 2 * m, 3), (m, m + 2, 3, base - m - 2), (s - m - 3, m + 2, 3, base - m - 2)):
        r = Pic()
        r.fill(x0, y0, w, h, SMOOTH, 4)
        p.stamp(r)
    # walls rising in uneven courses
    height = (7, 13, 17, 24)[size - 1]
    r = Pic()
    for x in range(m, s - m):
        t = height - (3 * int(3 * nz(x // 4, size)) if size > 1 else 2 * int(2 * nz(x // 4, 1)))
        for j in range(t):
            r.dot(x, base - j, RUBBLE(x, 60 - j, 3 + (j == t - 1)))
    p.stamp(r)
    if size > 1:        # door gap
        cx = s // 2
        r = Pic()
        r.rect(cx - 4, base - 11, 8, 12, P.EARTH[1])
        p.stamp(r, P.WOOD[3])
    # poles, decks and braces
    levels = (1, 2, 2, 3)[size - 1]
    lift = (11, 14, 17, 19)[size - 1]
    top = base - levels * lift - 5
    xs = [m - 1 + round(i * (s - 2 * m) / (size if size > 1 else 1)) for i in range((size if size > 1 else 1) + 1)]
    r = Pic()
    for i, x in enumerate(xs):
        _pole(r, x, top + (i * 5) % 4, s - 2)
    for k in range(levels):
        y = base - (k + 1) * lift
        a, b = xs[k % (len(xs) - 1)], xs[k % (len(xs) - 1) + 1]
        r.line(a + 1, y + lift - 2, b, y + 2, P.WOOD[2])
    p.stamp(r)
    for k in range(levels):
        y = base - (k + 1) * lift
        right = xs[-1] + 2 if k < 2 else xs[-2] + 2
        _deck(p, xs[0] - 1, right, y)
        if size > 1:
            if k == 0:
                block(p, xs[0] + 3, y - 5, 6, 5)
            else:
                sack(p, xs[0] + 4, y - 7)
        if size > 2 and k == 0:
            barrel(p, xs[-1] - 9, y - 8)
    lx = xs[-2] + 3 if size > 1 else 6
    _ladder(p, lx, base - lift - 3, s - 2)
    if levels > 1:
        _ladder(p, xs[0] + 13 if size > 2 else xs[0] + 14, base - 2 * lift - 3, base - lift - 1)
    if size > 2:        # hoist
        r = Pic()
        x, y = xs[-1], top - 4
        r.line(x, y + 6, x - 14, y - 2, P.WOOD[4])
        r.line(x, y + 7, x - 14, y - 1, P.WOOD[2])
        p.stamp(r)
        p.vl(x - 14, y, y + 9, P.PLASTER[3])
        block(p, x - 17, y + 10, 7, 5)
    # materials
    if size > 1:
        plank_stack(p, 1, s - 1, 11, 2)
        pile(p, s - 11, s - 1, 9, 4, P.SAND, size)
    if size > 2:
        crate(p, 16, s - 7)
        log_pile(p, s - 25, s - 1, 3, 2)
    return p


def rubble(size):
    p = Pic()
    s = size * 16
    for y in range(s):      # scorched floor
        for x in range(s):
            e = min(x, s - 1 - x, y, s - 1 - y)
            if e < 3 and nz(x // 2, y // 2, size) < 0.62 - e * 0.18:
                continue
            n = nz(x, y, size, 7)
            soot = nz(x // 5, y // 4, size, 8) > 0.62
            p.dot(x, y, at(P.EARTH, (1 if soot else 2) + (n > 0.85) - (n < 0.1)) if n < 0.98 else P.STONE[2])
    # broken walls: jagged back corner and a stub of the front
    if size > 1:
        def jag(x0, w, base, hi, seed, slope):
            r = Pic()
            for x in range(x0, x0 + w):
                k = (x - x0) / w
                t = round(hi * (1 - k if slope > 0 else k) + 3 * nz(x // 3, seed))
                for j in range(max(1, t)):
                    r.dot(x, base - j, RUBBLE(x, 60 - j, 3 + (j >= t - 1)))
            p.stamp(r)
        jag(2, s // 2, s // 3 + 2, 10 + 3 * size, 1, 1)
        jag(s - 2 - s // 3, s // 3, s // 3 + 4, 7 + 2 * size, 2, -1)
        jag(2, s // 4, s - 5, 6 + 2 * size, 3, 1)
    # charred beams
    for i in range(size * 2 - 1):
        x = 3 + int(nz(i, size, 21) * (s - 16))
        y = 5 + int(nz(i, size, 22) * (s - 12))
        dx, dy = 7 + int(nz(i, 23) * 4 * min(size, 3)), int((nz(i, 24) - 0.5) * 14)
        dx = min(dx, s - 4 - x)
        dy = max(2 - y, min(s - 5 - y, dy))
        r = Pic()
        r.line(x, y, x + dx, y + dy, P.WOOD[3])
        r.line(x, y + 1, x + dx, y + dy + 1, P.WOOD[1])
        r.dots([(x + dx, y + dy), (x + dx, y + dy + 1)], P.INK_SOFT)
        p.stamp(r)
    # tumbled stone
    n = (3, 6, 12, 20)[size - 1]
    for i in range(n):
        x = 1 + int(nz(i, size, 31) * (s - 10))
        y = 4 + int((i + nz(i, size, 32)) / n * (s - 10))
        k = nz(i, 33)
        if k < 0.4:
            rock(p, x, y)
        elif k < 0.7:
            rock(p, x, y, big=False)
        else:
            block(p, x, y, 6, 4)
    for i in range(size * 3):       # roof tiles and a few embers
        x, y = 3 + int(nz(i, 41, size) * (s - 6)), 3 + int(nz(i, 42, size) * (s - 6))
        p.dots([(x, y), (x + 1, y)], P.ROOF_RED[3])
        p.dot(x + 1, y + 1, P.ROOF_RED[1])
        if i % 3 == 0:
            q = (3 + int(nz(i, 43, size) * (s - 6)), 5 + int(nz(i, 44, size) * (s - 8)))
            p.dot(*q, P.FIRE[3], P.FIRE[4])
    return p


def add(atlas):
    for s in range(1, 5):
        emit(atlas, f"b/scaffold/{s}", scaffold(s), s, night=False)
        emit(atlas, f"b/rubble/{s}", rubble(s), s)
