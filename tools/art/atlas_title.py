"""The title screen backdrop: dusk over a small town, in five parallax layers. 480x270, exported at 1x.

Every layer repeats horizontally: they are painted on a `Ring`, whose left and right edges are joined.
"""

import math
import random

import palette as P
from lib import Atlas
from ui_kit import Pix, outline

W, H = 480, 270
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
LIT, GLOW = P.WINDOW_LIT, P.FIRE
MG, BL, AU = P.MAGIC, P.BLOSSOM, P.AUTUMN


class Ring(Pix):
    """A canvas that wraps around horizontally, so anything may cross the seam."""

    def __init__(self):
        super().__init__(W, H)

    def dot(self, x, y, c):
        super().dot(x % W, y, c)

    def get(self, x, y):
        return super().get(x % W, y)

    def rect(self, x, y, w, h, c):
        for yy in range(max(0, y), min(H, y + h)):
            for xx in range(x, x + w):
                self.px[xx % W, yy] = c

    def line(self, x0, y0, x1, y1, c, width=1):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(n + 1):
            x, y = round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)
            for k in range(width):
                self.dot(x, y + k, c)

    def ell(self, cx, cy, rx, ry, c):
        for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
            for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
                if ((x - cx) / (rx + 0.35)) ** 2 + ((y - cy) / (ry + 0.35)) ** 2 <= 1:
                    self.dot(x, y, c)


def wave(x, seed, amps):
    """A smooth periodic height: `amps` are the strengths of successive harmonics."""
    rnd = random.Random(seed)
    return sum(a * math.sin(2 * math.pi * (k * x / W + rnd.random())) for k, a in amps)


# Sky


def sky():
    p = Pix(W, H)
    bands = [(0, P.DEEP[0]), (34, MG[0]), (80, MG[1]), (118, BL[0]), (143, BL[1]), (160, BL[2]), (174, AU[3]), (186, AU[4]), (200, AU[4])]
    for y in range(H):
        for x in range(W):
            i = max(k for k, (top, _) in enumerate(bands) if y >= top)
            c = bands[i][1]
            if i + 1 < len(bands):
                top, nxt = bands[i][0], bands[i + 1]
                t = (y - top) / (nxt[0] - top)
                if (t - 0.5) * 2 > (BAYER[y % 4][x % 4] + 0.5) / 16:
                    c = nxt[1]
            p.dot(x, y, c)
    rnd = random.Random(11)
    for _ in range(170):
        x, y = rnd.randrange(W), int(rnd.random() ** 1.5 * 125)
        p.dot(x, y, rnd.choice([MG[3], MG[4], MG[4], P.PLASTER[4]]) if y < 80 else BL[2])
    for x, y in ((60, 40), (150, 22), (228, 58), (300, 18), (438, 46), (20, 78)):
        for d in (1, 2):
            for q in ((x + d, y), (x - d, y), (x, y + d), (x, y - d)):
                p.dot(*q, MG[4] if d == 1 else MG[2])
        p.dot(x, y, P.PLASTER[5])
    # A gibbous moon.
    mx, my, r = 372, 58, 17
    for rr, c in ((r + 9, MG[1]), (r + 4, MG[2])):
        for y in range(my - rr, my + rr + 1):
            for x in range(mx - rr, mx + rr + 1):
                if math.hypot(x - mx, y - my) <= rr and (rr == r + 4 or (x + y) % 2 == 0):
                    p.dot(x, y, c)
    p.ell(mx, my, r, r, P.PLASTER[3])
    p.ell(mx - 1.5, my - 1.5, r - 2, r - 2, P.PLASTER[4])
    p.ell(mx - 4, my - 5, r - 8, r - 9, P.PLASTER[5])
    for x, y, a in ((5, 2, 3), (-6, 6, 2.4), (1, -8, 1.6), (9, -5, 1.6), (0, 10, 1.8), (-9, -2, 1.4)):
        p.ell(mx + x, my + y, a, a, P.PLASTER[3])
        p.ell(mx + x + 0.8, my + y + 0.8, a - 0.9, a - 0.9, P.PLASTER[2])
    # Long evening clouds, lit from below.
    w = Ring()
    rnd = random.Random(5)
    for cx, cy, n in ((10, 128, 90), (210, 112, 70), (330, 137, 100), (100, 150, 80), (440, 123, 60), (180, 96, 40)):
        for i in range(n // 7):
            x = cx + rnd.randint(-n // 2, n // 2)
            rx = rnd.randint(8, 20) * (1.15 - abs(x - cx) / n)
            ry = rnd.choice([1, 2, 2, 3])
            w.ell(x, cy - ry // 2, rx, ry, BL[1] if cy > 120 else BL[0])
    px = w.px
    for x in range(w.w):  # warm undersides
        for y in range(H - 2, 60, -1):
            if px[x, y][3] and not px[x, y + 1][3]:
                w.dot(x, y, AU[4] if y > 140 else BL[3] if y > 120 else BL[2])
                if px[x, y - 1][3] and y > 120:
                    w.dot(x, y - 1, BL[2])
    p.paste(w)
    return p


# Mountains


def ridge(p, peaks, base, lit, dark, snow=None, snowline=0, seed=0):
    """Faceted peaks: (x, height, half width). The western faces catch the last light."""
    rnd = random.Random(seed)
    for cx, height, half in peaks:
        top = base - height
        jag = [rnd.choice([-1, 0, 0, 1]) for _ in range(height + 80)]
        spine = 0.0
        left = right = 0.0
        for y in range(top, H):
            j = y - top
            spine += jag[j % len(jag)] * 0.7 + 0.12
            grow = half / height
            left += grow * rnd.uniform(0.5, 1.5)
            right += grow * rnd.uniform(0.5, 1.5)
            for x in range(int(cx - left), int(cx + right) + 1):
                side = x > cx + spine - 0.18 * j
                c = dark if side else lit
                if snow and y < snowline + ((x * 7) % 11) // 2 + ((x * 3) % 7) // 2:
                    c = snow[1] if side else snow[0]
                p.dot(x, y, c)
            if j % 9 == 5 and j > 10:  # gullies
                gx = int(cx - left * rnd.uniform(0.25, 0.8))
                p.line(gx, y, gx + 3, y + rnd.randint(4, 9), dark)
                gx = int(cx + right * rnd.uniform(0.35, 0.85))
                p.line(gx, y, gx + 4, y + rnd.randint(4, 9), lit)


def mountains():
    p = Ring()
    far = [(10, 62, 74), (95, 78, 80), (180, 55, 72), (358, 60, 70), (440, 72, 80), (272, 88, 92)]
    ridge(p, far, 218, BL[1], BL[0], (BL[3], BL[1]), 155, 1)
    near = [(50, 60, 82), (230, 48, 80), (142, 84, 98), (320, 66, 86), (425, 78, 96)]
    ridge(p, near, 236, MG[2], MG[1], (BL[4], MG[3]), 172, 2)
    out = p
    # Evening mist pooling at the feet.
    for y in range(204, H):
        for x in range(W):
            if (y - 204) / 26 > (BAYER[y % 4][x % 4] + 0.5) / 16:
                out.dot(x, y, BL[0])
    return out


# Hills


def pine(p, x, y, n, dark, lit):
    """A small fir standing on (x, y), `n` px tall."""
    for j in range(n):
        half = (j % 5) * 0.6 + j * 0.22
        for i in range(-int(half), int(half) + 1):
            p.dot(x + i, y - n + j, lit if i <= -int(half) + (j % 5 == 4) else dark)
    p.rect(x, y, 1, 2, dark)


def slope(p, base, seed, amps, body, crest, x0=0):
    """Fills a periodic hill and returns its height function."""
    def top(x):
        return int(base + wave(x + x0, seed, amps))
    for x in range(p.w):
        y = top(x)
        p.rect(x, y, 1, H - y, body)
        p.dot(x, y, crest)
        if (x * 13) % 5 < 3:
            p.dot(x, y + 1, crest)
    return top


def hills():
    p = Ring()
    top = slope(p, 196, 21, [(1, 7), (2, 6), (3, 4), (5, 2)], P.PINE[1], P.PINE[2])
    rnd = random.Random(8)
    for _ in range(150):
        x = rnd.randrange(W)
        y = top(x) + rnd.randint(0, 9)
        n = rnd.randint(7, 13)
        pine(p, x, y, n, P.PINE[0], P.PINE[2])
    top = slope(p, 212, 33, [(1, 5), (2, 7), (4, 3), (7, 1)], P.PINE[0], P.PINE[2])
    # Ploughed strips and hedges on the nearer slope.
    for x in range(p.w):
        y = top(x)
        for k in range(5, 60, 5):
            if x // 60 % 2 and (x * 3 + k) % 9:
                p.dot(x, y + k + (x % 60) // 12, P.PINE[1])
    for _ in range(70):
        x = rnd.randrange(W)
        y = top(x) + rnd.randint(2, 40)
        p.ell(x, y - 1, 2.5, 1.6, P.PINE[1])
        p.dot(x - 1, y - 2, P.PINE[2])
    # Lonely farms with a lit window.
    for x in (30, 92, 265, 400):
        y = top(x) + 8
        cottage(p, x, y, 11, 6, P.ROOF_THATCH)
    return p


# Town


def window(p, x, y, w=2, h=2):
    p.rect(x, y, w, h, LIT[1])
    p.dot(x, y, LIT[2])


def cottage(p, x, y, w, h, roof, windows=2, chimney=True):
    """A house seen from the south, standing on y. Walls in dusk shade, windows glowing."""
    rh = max(4, w // 3)
    wall, shade = P.WOOD[1], P.WOOD[0]
    if chimney:
        p.rect(x + w - 4, y - h - rh - 2, 2, 5, P.STONE[1])
        p.dot(x + w - 4, y - h - rh - 2, P.STONE[2])
    p.rect(x, y - h, w, h, wall)
    p.rect(x + w - 2, y - h, 2, h, shade)
    p.rect(x, y - 1, w, 1, shade)
    for j in range(rh):  # hipped roof
        inset = (rh - 1 - j)
        p.rect(x - 1 + inset, y - h - rh + j, w + 2 - 2 * inset, 1, roof[1] if j % 2 else roof[2])
        p.dot(x - 1 + inset, y - h - rh + j, roof[3])
        p.dot(x + w - inset, y - h - rh + j, roof[0])
    p.rect(x - 1, y - h, w + 2, 1, roof[0])
    for i in range(windows):
        wx = x + 2 + i * max(4, (w - 5) // max(1, windows - 1)) if windows > 1 else x + w // 2 - 1
        if wx + 2 <= x + w - 1:
            window(p, wx, y - h + 2, 2, min(3, h - 3))


def tower(p, x, y, w, h, roof):
    p.rect(x, y - h, w, h, P.STONE[1])
    p.rect(x, y - h, 2, h, P.STONE[2])
    p.rect(x + w - 2, y - h, 2, h, P.STONE[0])
    p.rect(x - 1, y - h, w + 2, 2, P.STONE[2])
    p.rect(x - 1, y - h + 2, w + 2, 1, P.STONE[0])
    if roof:
        n = w + 5
        for j in range(n):
            hw = (w + 3) * (j + 1) // (2 * n) + 0
            cx = x + w // 2
            p.rect(cx - hw, y - h - n + j, 2 * hw + 1, 1, roof[1])
            p.dot(cx - hw, y - h - n + j, roof[3]), p.dot(cx + hw, y - h - n + j, roof[0])
        cx = x + w // 2
        p.rect(cx, y - h - n - 5, 1, 5, P.INK)
        p.rect(cx + 1, y - h - n - 5, 5, 2, P.CLOTH_RED[2]), p.rect(cx + 1, y - h - n - 3, 3, 1, P.CLOTH_RED[2])
    else:
        for i in range(-1, w + 1, 3):
            p.rect(x + i, y - h - 2, 2, 2, P.STONE[2])
    for k in range(6, h - 4, 9):
        window(p, x + w // 2 - 1, y - h + k, 2, 3)


def church(p, x, y):
    cottage(p, x + 9, y, 26, 11, P.ROOF_BLUE, windows=4, chimney=False)
    tower(p, x, y, 10, 25, P.ROOF_BLUE)


def mill(p, x, y):
    for j in range(22):
        hw = 4 + j // 6
        p.rect(x - hw, y - 22 + j, 2 * hw, 1, P.PLASTER[0])
        p.dot(x - hw, y - 22 + j, P.PLASTER[1]), p.rect(x + hw - 2, y - 22 + j, 2, 1, P.WOOD[0])
    for j in range(5):
        p.rect(x - 1 - j, y - 27 + j, 2 + 2 * j, 1, P.ROOF_RED[1])
    window(p, x - 1, y - 14, 2, 3), p.rect(x - 2, y - 5, 3, 5, P.WOOD[0])
    for sx, sy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
        for i in range(2, 15):
            p.dot(x + sx * i, y - 21 + sy * i, P.WOOD[3])
            if i > 4:
                p.dot(x + sx * i + 1, y - 21 + sy * i, P.PLASTER[2]), p.dot(x + sx * i + 2, y - 21 + sy * i, P.PLASTER[1])


def town():
    p = Ring()
    top = slope(p, 226, 44, [(1, 4), (2, 3), (3, 2)], P.PINE[0], P.FOLIAGE[1])
    for x in range(p.w):  # the hill the town climbs
        d = (x - 316) / 118
        rise = int(24 * math.exp(-d * d * 1.6))
        y = top(x) - rise
        p.rect(x, y, 1, H - y, P.PINE[0]), p.dot(x, y, P.FOLIAGE[1])

    def ground(x):
        d = (x - 316) / 118
        return top(x) - int(24 * math.exp(-d * d * 1.6))
    # Keep and towers on the crown of the hill.
    tower(p, 296, ground(300) + 3, 12, 38, P.ROOF_BLUE)
    tower(p, 336, ground(340) + 3, 12, 32, P.ROOF_BLUE)
    tower(p, 311, ground(318) + 4, 22, 28, None)
    p.rect(319, ground(318) - 6, 6, 10, P.WOOD[0]), p.rect(320, ground(318) - 7, 4, 1, P.WOOD[0])
    church(p, 362, ground(372) + 7)
    mill(p, 226, ground(226) + 4)
    mill(p, 60, ground(60) + 4)
    roofs = [P.ROOF_RED, P.ROOF_THATCH, P.ROOF_RED, P.ROOF_BLUE, P.ROOF_RED, P.AUTUMN]
    rnd = random.Random(17)
    rows = [(246, 6, 13, 6, 410), (238, 14, 15, 7, 420), (232, 23, 17, 8, 426)]
    for x0, drop, w, h, x1 in rows:  # back to front
        x = x0
        while x < x1:
            ww = w + rnd.randint(-2, 4)
            if rnd.random() < 0.88:
                cottage(p, x, ground(x) + drop, ww, h + rnd.randint(0, 2), rnd.choice(roofs), windows=rnd.choice([1, 2, 2, 3]), chimney=rnd.random() < 0.6)
            else:
                p.ell(x + 5, ground(x) + drop - 6, 5, 5, P.FOLIAGE[1]), p.ell(x + 4, ground(x) + drop - 8, 3, 2.5, P.FOLIAGE[2])
            x += ww + rnd.randint(1, 5)
    # Outlying farms and trees along the rest of the ridge.
    for x, w in ((18, 15), (92, 17), (120, 12), (168, 14), (452, 16)):
        cottage(p, x, ground(x) + 6, w, 7, rnd.choice(roofs))
    for _ in range(46):
        x = rnd.choice([rnd.randrange(0, 230), rnd.randrange(424, 480)])
        y = ground(x) + rnd.randint(2, 14)
        if rnd.random() < 0.5:
            pine(p, x, y, rnd.randint(9, 16), P.PINE[0], P.PINE[2])
        else:
            p.ell(x, y - 5, 4, 4, P.FOLIAGE[0]), p.ell(x - 1, y - 7, 2.4, 2, P.FOLIAGE[1]), p.rect(x, y - 1, 1, 3, P.WOOD[0])
    # Lanterns on the road down to the camp.
    road = [(330 + int(26 * math.sin(i / 9)) - i // 2, ground(330) + 27 + i) for i in range(0, 40)]
    for i, (x, y) in enumerate(road):
        p.rect(x - 3 - i // 8, y, 7 + i // 4, 1, P.EARTH[2] if (x + y) % 5 else P.EARTH[3])
    for i in (4, 16, 28):
        x, y = road[i]
        for s in (-7 - i // 6, 8 + i // 6):
            p.rect(x + s, y - 7, 1, 7, P.WOOD[0]), p.rect(x + s - 1, y - 9, 3, 3, LIT[0]), p.dot(x + s, y - 8, LIT[2])
    return p


# Foreground


FIRE_AT = (150, 219)


def bough(p, x, y, r, rnd, dark, mid, lit):
    """A clump of leaves as overlapping discs, brighter to the west."""
    p.ell(x, y, r, r * 0.8, dark)
    for _ in range(int(r * 2)):
        a, d = rnd.uniform(0, 6.3), rnd.uniform(0, r * 0.8)
        p.ell(x + d * math.cos(a), y + d * 0.7 * math.sin(a), 2.2, 1.6, mid)
    for _ in range(int(r)):
        a, d = rnd.uniform(2.6, 5.2), rnd.uniform(r * 0.2, r * 0.85)
        p.ell(x + d * math.cos(a), y + d * 0.7 * math.sin(a), 1.2, 0.8, lit)


def oak(p, x, y, h, spread, seed):
    rnd = random.Random(seed)
    bark = [P.INK, P.WOOD[0], P.WOOD[1]]
    for j in range(h):
        half = 4 + 2.5 * (j / h) + (j / h) ** 6 * 8
        sway = int(3 * math.sin(j / 24 + seed))
        p.rect(int(x - half) + sway, y - h + j, int(2 * half), 1, bark[1])
        p.rect(int(x + half * 0.35) + sway, y - h + j, int(half * 0.65), 1, bark[0])
        if j % 7 < 4:
            p.rect(int(x - half * 0.6) + sway, y - h + j, 1, 1, bark[2])
        if j % 11 < 7:
            p.rect(int(x - half) + sway, y - h + j, 1, 1, P.WOOD[2])
    for dx, dy in ((-34, -20), (30, -26), (-16, -36), (14, -40)):
        for w in range(4):
            p.line(x + w - 2, y - h + 16, x + dx + w // 2, y - h + 16 + dy, bark[1])
    for i in range(54):  # the crown fills outwards from its middle, so no clump floats free
        a = i * 2.4
        d = math.sqrt(i / 54)
        bough(p, x + spread * d * math.cos(a), y - h - 12 + spread * 0.45 * d * math.sin(a), rnd.randint(9, 15), rnd, P.PINE[0], P.FOLIAGE[0], P.FOLIAGE[1])


def sitter(p, x, y, cloak, facing, hair):
    """Someone on a log, warmed by the fire on the side they face."""
    near, far = (cloak[4], cloak[1]) if facing > 0 else (cloak[1], cloak[4])
    p.ell(x, y - 6, 4, 5, cloak[2])
    p.rect(x - 4, y - 6, 1, 6, far if facing > 0 else far), p.rect(x + 4 if facing > 0 else x - 4, y - 7, 1, 6, near if facing > 0 else far)
    p.rect(x + (2 if facing > 0 else -6), y - 2, 5, 2, cloak[1])  # knees
    p.rect(x + (6 if facing > 0 else -7), y - 1, 2, 3, P.WOOD[1])
    p.ell(x, y - 14, 2.6, 2.8, P.SKIN[0][2])
    p.rect(x - 3, y - 17, 6, 2, hair), p.rect(x - 3 if facing > 0 else x + 1, y - 16, 3, 5, hair)
    p.dot(x + 2 * facing, y - 14, P.INK), p.rect(x + (3 if facing > 0 else -3), y - 14, 1, 3, P.SKIN[0][3])


def foreground():
    p = Ring()
    rnd = random.Random(3)
    grass = [P.PINE[0], P.FOLIAGE[0], P.FOLIAGE[1], P.FOLIAGE[2]]
    top = slope(p, 243, 71, [(1, 4), (2, 3), (3, 2), (5, 1)], grass[0], grass[1])
    fx, fy = FIRE_AT[0] + 10, FIRE_AT[1] + 27
    # Firelight on the ground: rings of warmer grass.
    for y in range(210, H):
        for x in range(p.w):
            if not p.px[x, y][3]:
                continue
            d = math.hypot((x - fx) / 2.3, y - fy) + BAYER[y % 4][x % 4] * 0.28
            c = P.AUTUMN[2] if d < 8 else P.EARTH[2] if d < 14 else P.FOLIAGE[2] if d < 24 else grass[2] if d < 34 else None
            if c:
                p.dot(x, y, c)
    for _ in range(620):  # blades
        x = rnd.randrange(W)
        y = rnd.randint(top(x), H - 1)
        n, lean = rnd.randint(2, 5), rnd.choice([-1, 0, 1])
        warm = math.hypot((x - fx) / 2.3, y - fy)
        if warm < 13:
            continue
        c = P.FOLIAGE[3] if warm < 24 else rnd.choice(grass[1:3])
        p.line(x, y, x + lean, y - n, c)
    # The oak that frames the scene stands across the seam; a younger one to the right of the fire.
    oak(p, 8, 262, 178, 78, 4)
    oak(p, 446, 256, 150, 44, 9)
    # Bushes, ferns and mushrooms.
    for x, r in ((44, 11), (62, 8), (232, 8), (262, 12), (286, 9), (408, 12), (384, 8), (426, 9), (352, 7)):
        y = top(x) + 9
        bough(p, x, y, r, rnd, P.PINE[0], P.FOLIAGE[0], P.FOLIAGE[1])
        for _ in range(3):
            p.dot(x + rnd.randint(-r + 2, r - 2), y - rnd.randint(0, r // 2), P.CLOTH_RED[3])
    for x, y in ((84, 262), (91, 265), (246, 263), (330, 261), (337, 264)):
        p.rect(x, y - 3, 2, 3, P.PLASTER[3]), p.rect(x - 2, y - 5, 6, 2, P.CLOTH_RED[2]), p.rect(x - 1, y - 6, 4, 1, P.CLOTH_RED[3]), p.dot(x, y - 5, P.PLASTER[5])
    # Camp: ring of stones, logs, two travellers and a pack.
    for i in range(14):
        a = i / 14 * 2 * math.pi
        sx, sy = fx + 13 * math.cos(a), fy + 4.5 * math.sin(a)
        p.ell(sx, sy, 2, 1.4, P.STONE[1]), p.dot(int(sx), int(sy) - 1, P.STONE[4] if math.sin(a) > 0 else P.STONE[2])
    for lx in (-41, 27):
        p.rect(fx + lx, fy + 1, 19, 6, P.WOOD[1]), p.rect(fx + lx, fy + 1, 19, 2, P.WOOD[3]), p.rect(fx + lx, fy + 6, 19, 1, P.INK)
        end = fx + lx + (16 if lx < 0 else 0)
        p.rect(end, fy + 1, 3, 5, P.WOOD[4]), p.rect(end + 1, fy + 3, 1, 1, P.WOOD[2])
    people = Ring()
    sitter(people, fx - 31, fy + 2, P.ROOF_BLUE, 1, P.HAIR[1])
    sitter(people, fx + 36, fy + 2, P.CLOTH_RED, -1, P.HAIR[4])
    p.paste(outline(people.img))
    pack = Ring()
    pack.rect(fx + 53, fy - 5, 9, 9, P.WOOD[2]), pack.rect(fx + 53, fy - 5, 1, 9, P.WOOD[4]), pack.rect(fx + 52, fy - 8, 11, 3, P.ROOF_THATCH[2])
    pack.rect(fx + 55, fy - 8, 1, 12, P.WOOD[0]), pack.rect(fx + 59, fy - 8, 1, 12, P.WOOD[0])
    p.paste(outline(pack.img))
    for dx, dy, c in ((-7, 1, P.WOOD[2]), (-4, 2, P.WOOD[3]), (-1, 0, P.WOOD[1])):  # firewood
        p.line(fx + dx, fy + dy, fx + dx + 9, fy + dy - 2, c, 2)
    return p


def campfire(n=8):
    """Flames with rising sparks, looped."""
    w, h = 21, 28
    out = []
    for f in range(n):
        p = Pix(w, h)
        phase = 2 * math.pi * f / n
        for scale, c in ((1.0, GLOW[2]), (0.74, GLOW[3]), (0.5, GLOW[4]), (0.27, GLOW[5])):
            for x0, tall, rw, off in ((0, 23, 5.4, 0), (-4.6, 13, 3.6, 2.1), (4.8, 15, 3.6, 4.2)):
                t_h = tall * scale * (1 + 0.14 * math.sin(phase + off))
                for j in range(int(t_h)):
                    t = j / t_h  # 0 at the root
                    half = rw * scale * (1 - t) ** 0.75 * (0.8 + 0.6 * t)
                    bend = 1.9 * t * math.sin(phase + off - 4 * t)
                    for x in range(w):
                        if abs(x - 10 - x0 * (0.6 + 0.4 * scale) * (1 - 0.5 * t) - bend) <= half:
                            p.dot(x, h - 2 - j, c)
        for k in range(3):  # sparks
            life = (f / n + k / 3) % 1
            p.dot(int(10 + (k - 1) * 5 + 2 * math.sin(phase + k * 2)), int(h - 14 - life * 13), GLOW[4] if life < 0.6 else GLOW[2])
        out.append(p.img)
    return out


def build():
    atlas = Atlas("title")
    for name, draw in (("sky", sky), ("mountains", mountains), ("hills", hills), ("town", town), ("foreground", foreground)):
        atlas.add(f"title/{name}", draw().img)
    atlas.add("title/campfire", campfire(), fps=10, at=list(FIRE_AT))
    atlas.save()
