"""Atlas `fx`: particles, projectiles, markers, weather and status badges."""

import math

import fx_faith
import fx_folk
import fx_life
import lib
import palette as P

TAU = math.tau
WHITE = P.SNOW[5]


# --- helpers ---------------------------------------------------------------------------------

def noise(i, j=0):
    """Repeatable pseudo-random number in 0..1."""
    n = (i * 374761393 + j * 668265263 + 1013904223) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 0xFFFF


BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))


def dither(x, y):
    return (BAYER[y % 4][x % 4] + 0.5) / 16


def alpha(c, a):
    return c[:3] + (a,)


def put(im, x, y, c):
    x, y = round(x), round(y)
    if 0 <= x < im.width and 0 <= y < im.height:
        im.putpixel((x, y), c)


def art(rows, colors):
    im = lib.canvas(max(map(len, rows)), len(rows))
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch not in ". ":
                im.putpixel((x, y), colors[ch])
    return im


def outline(im, ink=P.INK):
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            if im.getpixel((x, y))[3]:
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 <= x + dx < im.width and 0 <= y + dy < im.height and im.getpixel((x + dx, y + dy))[3]:
                    out.putpixel((x, y), ink)
                    break
    return out


def billow(im, blobs, ramp, a=255, holes=0.0, seed=0):
    """Round puffs merged into one shaded cloud, lit from the north-west. `holes` dissolves it."""
    for y in range(im.height):
        for x in range(im.width):
            best, tone = 0, 0
            for bx, by, r in blobs:
                if r <= 0:
                    continue
                dx, dy = (x + 0.5 - bx) / r, (y + 0.5 - by) / r
                inside = 1 - math.hypot(dx, dy)
                if inside > best:
                    best, tone = inside, 0.5 - (dx + dy) * 0.42
            if best > 0 and dither(x + seed, y) * (1 - best * 0.5) + noise(x, y + seed * 31) * 0.15 >= holes:
                c = ramp[max(0, min(len(ramp) - 1, int(tone * len(ramp))))]
                put(im, x, y, alpha(c, a))
    return im


# --- particles -------------------------------------------------------------------------------

def smoke():
    out = []
    ramp = [P.STONE[3], P.STONE[4], P.STONE[5], P.SNOW[4]]
    for f in range(8):
        t = f / 7
        im = lib.canvas(18, 22)
        cx, cy = 9 + math.sin(t * 4) * 1.3, 18 - t * 11
        r = 2.2 + t * 3.4
        blobs = [(cx, cy, r), (cx - r * 0.7, cy + r * 0.35, r * 0.68), (cx + r * 0.75, cy + r * 0.2, r * 0.6),
                 (cx + r * 0.2, cy - r * 0.6, r * 0.6)]
        out.append(billow(im, blobs, ramp, int(240 - 110 * t), max(0, t - 0.4) * 0.95, f))
    return out


def puff(ramp, w=18, h=14, n=6, spread=5.0, size=3.0, count=5, seed=3, rise=2.0):
    """A quick burst that opens up and dissolves."""
    out = []
    for f in range(n):
        t = f / (n - 1)
        im = lib.canvas(w, h)
        blobs = []
        for k in range(count):
            ang = TAU * (k + noise(seed, k) * 0.6) / count
            d = spread * (1 - (1 - t) ** 2)
            blobs.append((w / 2 + math.cos(ang) * d, h * 0.62 + math.sin(ang) * d * 0.5 - rise * t,
                          size * (0.55 + 0.6 * math.sin(math.pi * min(1, t + 0.25))) * (0.8 + 0.4 * noise(k, seed))))
        out.append(billow(im, blobs, ramp, 255, max(0, t - 0.35) * 1.25, f))
    return out


def fire(w=14, h=20, n=6):
    out = []
    layers = [(1.0, P.FIRE[1]), (0.84, P.FIRE[2]), (0.62, P.FIRE[3]), (0.42, P.FIRE[4]), (0.2, P.FIRE[5])]
    for f in range(n):
        ph = TAU * f / n
        im = lib.canvas(w, h)
        for scale, c in layers:
            for tongue, (tx, th, tw, shift) in enumerate(((0, 1.0, 1.0, 0), (-3.1, 0.62, 0.55, 2.1), (3.2, 0.7, 0.55, 4.2))):
                tall = (h - 3) * th * scale * (0.88 + 0.12 * math.sin(ph * (1 + tongue % 2) + shift))
                for j in range(int(tall)):
                    v = j / tall
                    half = 4.3 * tw * scale ** 0.7 * (1 - v) ** 0.75 * (0.75 + 0.9 * v if v < 0.35 else 1.07 - 0.2 * v)
                    cx = w / 2 + tx + math.sin(ph + shift - v * 4.0) * 1.5 * v
                    for x in range(w):
                        if abs(x + 0.5 - cx) < half:
                            put(im, x, h - 2 - j, c)
        for k in range(3):      # embers
            t = (f / n + k / 3) % 1
            put(im, w / 2 + (k - 1) * 4 + math.sin(ph + k) * 1.2, h - 8 - t * 11, P.FIRE[4 if t < 0.5 else 3])
        out.append(im)
    return out


def arrow():
    """Points east; rotate to the flight direction."""
    return outline(art(["..............", ".BB.......N...", "..bzZZZZZZNOO.", ".bb.......M...", ".............."],
                       {"B": P.PLASTER[4], "b": P.PLASTER[3], "z": P.WOOD[2], "Z": P.WOOD[4], "M": P.METAL[2], "N": P.METAL[4], "O": P.METAL[5]}))


def boulder():
    base = ["..OONN..", ".ONNNMM.", "ONNMNMML", "NNNNMMLL", "NMNMMLML", "MNMMLLLK", ".MLMLLK.", "..LLKK.."]
    c = {"O": P.STONE[5], "N": P.STONE[4], "M": P.STONE[3], "L": P.STONE[2], "K": P.STONE[1]}
    out = []
    for f in range(4):
        im = lib.canvas(10, 10)
        im.paste(art(base, c), (1, 1))
        for x, y in ((3, 3), (4, 3), (5, 6), (2, 5)):      # cracks turn with the spin, the light does not
            dx, dy = x - 3.5, y - 3.5
            for _ in range(f):
                dx, dy = -dy, dx
            put(im, 4.5 + dx, 4.5 + dy, P.STONE[1])
        out.append(outline(im))
    return out


def sparkle():
    c = {"o": P.GOLD[3], "y": P.GOLD[4], "W": P.GOLD[5], "X": WHITE}
    return [art(r, c) for r in (
        [".........", ".........", ".........", ".........", "....W....", ".........", ".........", ".........", "........."],
        [".........", ".........", ".........", "....W....", "...WXW...", "....W....", ".........", ".........", "........."],
        [".........", "....y....", "....W....", "....X....", ".yWXXXWy.", "....X....", "....W....", "....y....", "........."],
        ["....y....", "....W....", "..y.X.y..", "...WXW...", "yWXXXXXWy", "...WXW...", "..y.X.y..", "....W....", "....y...."],
        ["....o....", ".........", "..W...W..", "....y....", "o..y.y..o", "....y....", "..W...W..", ".........", "....o...."],
        [".........", ".o.....o.", ".........", ".........", ".........", ".........", ".........", ".o.....o.", "........."])]


def coin():
    c = {"g": P.GOLD[1], "G": P.GOLD[2], "Y": P.GOLD[3], "W": P.GOLD[4], "X": P.GOLD[5]}
    faces = (["..WWYY..", ".WXYYYG.", "WXYGGYGG", "WYGYYYYG", "WYGYYYGG", "YYYGGYGg", ".YYYYGg.", "..GGgg.."],
             ["...WYY..", "..WXYYG.", ".WXYGYGg", ".WYGYYGg", ".WYGYYGg", ".YYYGYGg", "..YYYGg.", "...GGg.."],
             ["...WG...", "..WYGg..", "..XYGg..", "..WYGg..", "..WYGg..", "..WYGg..", "..YYGg..", "...Gg..."],
             ["...Xg...", "...Wg...", "...Yg...", "...Yg...", "...Yg...", "...Yg...", "...Yg...", "...Gg..."])
    frames = []
    for i in (0, 1, 2, 3, 2, 1):
        im = lib.canvas(10, 10)
        im.paste(art(faces[i], c), (1, 1))
        frames.append(outline(im))
    return frames


def splash():
    out = []
    for f in range(6):
        t = f / 5
        im = lib.canvas(20, 16)
        ring(im, 10, 12, 2 + 7 * t, 1 + 2.4 * t, P.WATER[5] if t < 0.7 else P.WATER[4], gaps=0.3 if t > 0.7 else 0)
        for k in range(7):
            a = math.pi * (0.12 + 0.76 * k / 6)
            v = 5 + 4 * noise(k, 5)
            x, y = 10 + math.cos(a) * v * t * 1.1, 12 - math.sin(a) * v * 2.6 * t * (1.15 - t)
            if 0 < t < 0.95:
                put(im, x, y, WHITE)
                if t < 0.7:
                    put(im, x, y + 1, P.WATER[5]), put(im, x + (1 if k > 3 else -1), y + 1, P.WATER[4])
        if f < 2:
            for j in range(3 + 3 * f):
                for i in range(-1, 2 if f else 1):
                    put(im, 10 + i, 12 - j, WHITE if j > 1 else P.WATER[5])
        out.append(im)
    return out


def heal():
    """Rising green crosses."""
    out = []
    for f in range(8):
        im = lib.canvas(22, 26)
        for x, start in ((5, 0), (16, 3), (10, 5)):
            t = ((f - start) % 8) / 7
            y = 21 - t * 17
            arm = 0 if t > 0.88 else 1 if t < 0.15 or t > 0.7 else 2
            for i in range(-arm, arm + 2):
                for k in (0, 1):
                    c = WHITE if arm == 2 and i in (0, 1) else P.MEADOW[5] if i + k < 1 else P.FOLIAGE[5]
                    put(im, x + i, round(y) + k, c)
                    put(im, x + k, round(y) + i, c)
        out.append(outline(im, P.FOLIAGE[1]))
    return out


# --- markers ---------------------------------------------------------------------------------

def ring(im, cx, cy, rx, ry, c, gaps=0.0, phase=0.0, dashes=8):
    """A one pixel ellipse; `gaps` is the share of the circumference left open."""
    steps = int(rx * 12) + 16
    for i in range(steps):
        a = i / steps
        if gaps and (a * dashes + phase) % 1 < gaps:
            continue
        put(im, math.floor(cx + math.cos(a * TAU) * (rx - 0.01)), math.floor(cy + math.sin(a * TAU) * (ry - 0.01)), c)


def ping():
    out = []
    for f in range(10):
        t = f / 9
        im = lib.canvas(40, 30)
        for delay, c in ((0.0, WHITE), (0.3, P.SNOW[3])):
            u = (t - delay) / 0.7
            if 0 <= u <= 1:
                fade = max(0, u - 0.6)
                ring(im, 20, 15, 2 + 17 * u, 1.4 + 12 * u, c, gaps=fade * 1.6, dashes=16)
                if u < 0.6:
                    ring(im, 20, 15, 1 + 17 * u, 0.6 + 12 * u, c)
        if t < 0.7:
            for x, y in ((0, 0), (1, 0), (0, 1), (1, 1)):
                put(im, 19 + x, 14 + y, WHITE)
        out.append(im)
    return out


def select_ring(size):
    """Marching ellipse on the ground, white so it can be tinted, over a dark rim."""
    w, h = size + 4, round(size * 0.72) + 4
    out = []
    dashes = {16: 4, 32: 8, 48: 12, 64: 16}[size]
    for f in range(4):
        im = lib.canvas(w, h)
        ring(im, w / 2, h / 2 + 1, size / 2, (h - 4) / 2, alpha(P.INK, 150))
        ring(im, w / 2, h / 2, size / 2, (h - 4) / 2, P.SNOW[2])
        ring(im, w / 2, h / 2, size / 2, (h - 4) / 2, WHITE, gaps=0.5, phase=f / 4, dashes=dashes)
        out.append(im)
    return out


def select_box(size):
    """Corner brackets that breathe, for buildings."""
    out = []
    arm = 4 if size == 16 else 6 if size == 32 else 8
    for grow in (0, 1, 2, 1):
        im = lib.canvas(size + 10, size + 10)
        a, b = 3 - grow, size + 6 + grow
        for cx, sx in ((a, 1), (b, -1)):
            for cy, sy in ((a, 1), (b, -1)):
                for i in range(arm):
                    for k in (0, 1):
                        if i or k:      # rounded tip
                            put(im, cx + sx * i, cy + sy * k, WHITE if k == 0 else P.SNOW[3])
                            put(im, cx + sx * k, cy + sy * i, WHITE if k == 0 else P.SNOW[3])
        out.append(outline(im))
    return out


def flag():
    out = []
    for f in range(6):
        im = lib.canvas(20, 26)
        for y in range(3, 25):
            put(im, 3, y, P.WOOD[4]), put(im, 4, y, P.WOOD[2])
        for x, y, c in ((3, 1, 5), (4, 1, 3), (3, 2, 4), (4, 2, 2)):
            put(im, x, y, P.GOLD[c])
        for x in range(13):
            wave = math.sin(TAU * (f / 6) - x * 0.62) * min(1.6, x * 0.3)
            slope = math.cos(TAU * (f / 6) - x * 0.62) * min(1, x * 0.25)
            tall = 9
            for j in range(tall):
                if x > 9 and abs(j - 4) < x - 9:      # swallow tail
                    continue
                tone = 2 + (slope > 0.45) - (slope < -0.45)
                if j == tall - 1 and tone > 1:
                    tone -= 1
                if j in (3, 4, 5) and tone < 3 and x < 10:
                    tone += j == 4
                put(im, 5 + x, 4 + j + round(wave), P.TEAM[tone])
        out.append(outline(im))
    return out


# --- weather and sky -------------------------------------------------------------------------

def rain():
    im = lib.canvas(4, 10)
    for y in range(10):
        put(im, 3 - y // 3, y, alpha(P.WATER[5] if y > 3 else P.WATER[4], 110 + y * 14))
    return im


def snow():
    c = {"X": WHITE, "o": P.SNOW[3]}
    return [art(r, c) for r in ([".....", ".....", "..X..", ".....", "....."], [".....", "..X..", ".XXo.", "..o..", "....."],
                                [".....", ".XX..", ".XXo.", "..o..", "....."], ["..X..", ".oXo.", "XXXXX", ".oXo.", "..X.."])]


def leaf():
    c = {"a": P.AUTUMN[1], "b": P.AUTUMN[2], "c": P.AUTUMN[3], "d": P.AUTUMN[4]}
    return [art(r, c) for r in (
        ["......", "..cd..", ".bccd.", ".abc..", "a.....", "......"],
        ["......", "......", ".ccdd.", "abbcc.", "......", "......"],
        ["......", ".dc...", ".dccb.", "..cba.", ".....a", "......"],
        ["..d...", "..dc..", "..cb..", "..cb..", "..a...", "......"],
        ["......", "...dc.", ".dccb.", ".cba..", "a.....", "......"],
        ["......", "......", "dccb..", ".ccbba", "......", "......"])]


def cloud_shadow(w=176, h=112):
    im = lib.canvas(w, h)
    blobs = [(88, 60, 46, 32), (52, 66, 36, 24), (128, 64, 36, 24), (74, 40, 30, 22), (110, 42, 30, 20), (30, 74, 20, 13), (152, 74, 18, 12)]
    for y in range(h):
        for x in range(w):
            v = max(1 - math.hypot((x - bx) / rx, (y - by) / ry) for bx, by, rx, ry in blobs)
            v += math.sin(x * 0.19 + y * 0.07) * 0.025 + math.sin(y * 0.23 - x * 0.11) * 0.025
            if v * 5.0 > dither(x, y):
                put(im, x, y, alpha(P.INK_SOFT, 72))
    return im


def bird():
    c = {"k": P.INK_SOFT, "K": P.INK}
    return [art(r, c) for r in (
        ["k.......k", ".kk...kk.", "...kKk...", "....K....", "........."],
        [".........", "kkkk.kkkk", "...kKk...", "....K....", "........."],
        [".........", "...kKk...", ".kkkKkkk.", "k...K...k", "........."],
        [".........", "kkkk.kkkk", "...kKk...", "....K....", "........."])]


# --- impacts and magic -----------------------------------------------------------------------

def hit():
    out = []
    for f in range(4):
        im = lib.canvas(17, 17)
        for k in range(8):
            a = TAU * k / 8 + 0.2
            reach = (3, 6, 7.5, 8)[f] * (1 if k % 2 else 0.68)
            start = (0, 0, 3.5, 6)[f]
            for s in range(int(start * 2), int(reach * 2) + 1):
                d = s / 2
                c = WHITE if d < reach * 0.55 and f < 2 else P.FIRE[5] if f < 2 else P.FIRE[4] if f == 2 else P.FIRE[3]
                put(im, 8 + math.cos(a) * d, 8 + math.sin(a) * d, c)
        if f < 2:
            for x in range(-1 - f, 2 + f):
                for y in range(-1 - f, 2 + f):
                    if abs(x) + abs(y) <= 1 + f:
                        put(im, 8 + x, 8 + y, WHITE)
        out.append(im)
    return out


def explosion():
    out = []
    n = 9
    for f in range(n):
        t = f / (n - 1)
        im = lib.canvas(52, 48)
        cx, cy = 26, 28
        grow = 1 - (1 - t) ** 3
        puffs = []
        for k in range(10):
            a = TAU * (k + 0.5 * noise(k, 11)) / 10
            d = (5 + 11 * grow) * (0.75 + 0.35 * noise(k, 12))
            puffs.append((cx + math.cos(a) * d, cy + math.sin(a) * d * 0.72 - 7 * t, (4.5 + 5 * math.sin(math.pi * min(1, t * 0.8 + 0.2))) * (0.7 + 0.4 * noise(k, 13))))
        if f == 0:
            billow(im, [(cx, cy, 9)], [P.FIRE[4], P.FIRE[5]])
            billow(im, [(cx, cy, 6)], [WHITE])
        else:
            smoky = [P.STONE[0], P.STONE[1], P.STONE[2], P.STONE[3]]
            hot = [P.FIRE[1], P.FIRE[2], P.FIRE[3], P.FIRE[4]]
            billow(im, puffs + [(cx, cy - 5 * t, 8 + 5 * grow)], hot if t < 0.4 else smoky, 255, max(0, t - 0.5) * 1.7, f)
            if t < 0.75:
                core = 1 - t / 0.75
                billow(im, [(x * 0.6 + cx * 0.4, y * 0.6 + cy * 0.4, r * core) for x, y, r in puffs[::3]] + [(cx, cy, 11 * core)],
                       [P.FIRE[3], P.FIRE[4], P.FIRE[5], WHITE] if t < 0.4 else [P.FIRE[1], P.FIRE[2], P.FIRE[3]])
        for k in range(9):      # debris
            a = TAU * noise(k, 21)
            d = 24 * grow * (0.6 + 0.4 * noise(k, 22))
            x, y = cx + math.cos(a) * d, cy + math.sin(a) * d * 0.7 - 26 * t * (1 - t)
            if 0.1 < t < 0.85:
                put(im, x, y, P.FIRE[4] if t < 0.5 else P.EARTH[1])
                put(im, x + 1, y, P.FIRE[3] if t < 0.5 else P.EARTH[0])
        out.append(im)
    return out


def magic():
    """A turning rune circle with light rising out of it."""
    out = []
    for f in range(8):
        im = lib.canvas(28, 30)
        ring(im, 14, 23, 11, 5.5, P.MAGIC[2])
        ring(im, 14, 23, 11, 5.5, P.MAGIC[4], gaps=0.55, phase=f / 8, dashes=6)
        ring(im, 14, 23, 7, 3.4, P.MAGIC[3], gaps=0.4, phase=-f / 8, dashes=4)
        for k in range(7):      # beams, brightest at the foot
            a = TAU * k / 7 + 0.3
            t = (f / 8 + noise(k, 41)) % 1
            x, y = 14 + math.cos(a) * 9, 23 + math.sin(a) * 4.4 - t * 15
            long = round(5 * math.sin(math.pi * t)) + 1
            for j in range(long):
                put(im, x, y + j, P.MAGIC[5 if j < 2 else 4 if j < 4 else 3])
        for k in range(3):
            t = (f / 8 + k / 3) % 1
            x, y = 8 + noise(k, 31) * 12, 20 - t * 17
            put(im, x, y, WHITE)
            if 0.2 < t < 0.75:
                for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    put(im, x + i, y + j, P.MAGIC[4])
        out.append(im)
    return out


def zzz():
    small, big = ["ZZZ", ".Z.", "ZZZ"], ["ZZZZ", "..Z.", ".Z..", "ZZZZ"]
    out = []
    for f in range(8):
        im = lib.canvas(18, 20)
        for k in range(2):
            t = (f / 8 + k / 2) % 1
            rows = small if t < 0.4 else big
            x, y = 2 + t * 9 + math.sin(t * TAU) * 1, 15 - t * 13
            for j, row in enumerate(rows):
                for i, ch in enumerate(row):
                    if ch == "Z":
                        put(im, round(x) + i, round(y) + j, WHITE if t < 0.8 else P.SNOW[2])
        out.append(outline(im))
    return out


def light(size=96):
    """Stepped pool of light: multiply or add it, tint it freely."""
    im = lib.canvas(size, size)
    bands = 7
    for y in range(size):
        for x in range(size):
            d = math.hypot(x + 0.5 - size / 2, y + 0.5 - size / 2) / (size / 2)
            level = math.floor((1 - d) * bands + dither(x, y) * 0.55)
            if d < 1 and level > 0:
                im.putpixel((x, y), alpha(WHITE, round(210 * (min(level, bands) / bands) ** 1.5)))
    return im


# --- badges ----------------------------------------------------------------------------------

BADGE_COLORS = {
    "W": WHITE, "w": P.SNOW[3], "#": P.INK, "o": P.INK_SOFT, "r": P.CLOTH_RED[2], "R": P.CLOTH_RED[3], "g": P.GOLD[2], "G": P.GOLD[3],
    "Y": P.GOLD[4], "s": P.SKIN[0][2], "S": P.SKIN[0][3], "z": P.WOOD[2], "Z": P.WOOD[3], "@": P.WOOD[4], "y": P.WOOD[1], "b": P.ROOF_BLUE[2],
    "f": P.FIRE[2], "F": P.FIRE[3], "h": P.FIRE[4], "H": P.FIRE[5], "u": P.FOLIAGE[3], "U": P.FOLIAGE[4], "V": P.FOLIAGE[5], "d": P.FOLIAGE[1],
    "1": P.TEAM[0], "2": P.TEAM[1], "3": P.TEAM[2], "4": P.TEAM[3],
}
BADGES = {  # 9x9 pictograms on a coloured disc
    "no_workers": (P.CLOTH_RED, ["...SSS...", "...S#S...".replace("#", "S"), "...SSs...", "..WWWWw..", ".WWWWWWw.", ".WWWWWww.", ".........", ".........", "........."]),
    "missing_input": (P.AUTUMN, ["...WWw...", "...WWw...", "...WWw...", "...WWw...", ".........", "...WWw...", ".Z.....z.", ".ZZZzzzy.", ".zzyyyyy."]),
    "storage_full": (P.GOLD, [".........", "..@ZZ....", "..Zzy....", "..zyy....", ".........", "@ZZ.@ZZ..", "Zzy.Zzy..", "zyy.zyy..", "........."]),
    "paused": (P.ROOF_BLUE, [".........", ".WWw.WWw.", ".WWw.WWw.", ".WWw.WWw.", ".WWw.WWw.", ".WWw.WWw.", ".WWw.WWw.", ".........", "........."]),
    "burning": (P.FIRE, ["....h....", "...hh..h.", ".h.hHh.h.", ".hhHHhhh.", "hhHHHHhh.", "hHHWWHHh.", "hHWWWWHh.", ".HWWWWH..", "..HWWH..."]),
    "upgrade": (P.FOLIAGE, ["....W....", "...WWW...", "..WWWWW..", ".WWWWWWW.", "...WWw...", "...WWw...", "...WWw...", "...www...", "........."]),
    "settle": (P.WATER, ["..@4433..", "..@43332.", "..@33322.", "..@3322..", "..Z......", "..Z......", "..Z......", ".UZVUu...", "UUUUuuu.."]),
}


def badge(name):
    ramp, icon = BADGES[name]
    size = 15
    im = lib.canvas(size + 2, size + 5)
    c = size / 2 + 1
    for y in range(size + 2):
        for x in range(size + 2):
            dx, dy = x + 0.5 - c, y + 0.5 - c
            d = math.hypot(dx, dy)
            if d <= 7.5:
                rim = d > 6.4
                im.putpixel((x, y), (ramp[4] if dx + dy < 0 else ramp[2]) if rim else ramp[1])
    for i in range(3):      # pointer
        for x in range(-2 + i, 3 - i):
            put(im, 8 + x, 16 + i, ramp[2])
    glyph = art(icon, BADGE_COLORS)
    plate = lib.canvas(im.width, im.height)
    plate.alpha_composite(glyph, (4, 4))
    im.alpha_composite(outline(plate))
    return outline(im)


def captain():
    """The star over a squad that a hero leads."""
    key = {"G": P.GOLD[3], "Y": P.GOLD[4], "W": P.GOLD[5], "g": P.GOLD[2]}
    im = lib.canvas(11, 11)
    im.alpha_composite(art(["....Y....", "....Y....", "...YWG...", "YYYWWGGGg", ".YWWGGGg.", "..YGGGg..", "..YGgGg..", ".YGg.gGg.", ".gg...gg."], key), (1, 1))
    return outline(im)


def rank(n):
    """Stacked gold chevrons; the third rank adds a star."""
    im = lib.canvas(11, 17)
    base = 15
    for k in range(min(n, 2)):
        for x in range(-4, 5):
            y = base - 3 * k - 4 + abs(x) * 0.5
            put(im, 5 + x, math.floor(y), P.GOLD[5] if x < 0 else P.GOLD[4])
            put(im, 5 + x, math.floor(y) + 1, P.GOLD[3] if x < 0 else P.GOLD[2])
    if n == 3:
        for j, row in enumerate(["..X..", "XXXYY", ".XYY.", ".X.Y."]):
            for i, ch in enumerate(row):
                if ch != ".":
                    put(im, 3 + i, 1 + j, P.GOLD[5] if ch == "X" else P.GOLD[3])
    return outline(im)


# --- atlas -----------------------------------------------------------------------------------

def sprites():
    """Every sprite as (id, frames, ox, oy, fps)."""
    def mid(frames):
        im = frames[0] if isinstance(frames, list) else frames
        return im.width // 2, im.height // 2

    dusty = [P.EARTH[2], P.EARTH[3], P.EARTH[4], P.EARTH[5]]
    yield "fx/smoke", smoke(), 9, 19, 7
    yield "fx/fire", fire(), 7, 18, 10
    yield "fx/dust", puff(dusty, 18, 12, 6, 5.5, 2.4, 5, 3, 1.0), 9, 9, 12
    yield "fx/puff", puff([P.STONE[3], P.STONE[4], P.STONE[5], WHITE], 24, 20, 7, 7.0, 4.0, 7, 8, 3.0), 12, 13, 12
    yield "fx/blood_puff", puff(P.CLOTH_RED[1:4], 16, 14, 5, 5.0, 2.0, 6, 5, 1.5), 8, 8, 14
    yield "fx/arrow", arrow(), 7, 2, 0
    centred = [("boulder", boulder(), 10), ("sparkle", sparkle(), 10), ("coin", coin(), 10), ("ping", ping(), 14), ("snow", snow(), 0),
               ("leaf", leaf(), 6), ("cloud_shadow", cloud_shadow(), 0), ("bird", bird(), 7), ("hit", hit(), 16), ("rain", rain(), 0),
               ("light", light(), 0)]
    for name, frames, fps in centred:
        yield f"fx/{name}", frames, *mid(frames), fps
    yield "fx/splash", splash(), 10, 12, 12
    yield "fx/heal", heal(), 11, 24, 8
    yield "fx/flag", flag(), 4, 25, 8
    yield "fx/explosion", explosion(), 26, 30, 14
    yield "fx/magic", magic(), 14, 24, 10
    yield "fx/zzz", zzz(), 3, 19, 5
    for size in (16, 32, 48, 64):
        ring_frames, box_frames = select_ring(size), select_box(size)
        yield f"fx/select_ring/{size}", ring_frames, *mid(ring_frames), 8
        yield f"fx/select_box/{size}", box_frames, 5, 5, 5      # anchor: north-west corner of the footprint
    for name in BADGES:
        yield f"badge/{name}", badge(name), 8, 19, 0
    for n in (1, 2, 3):
        yield f"badge/rank{n}", rank(n), 5, 16, 0
    yield "badge/captain", captain(), 5, 10, 0


def build():
    atlas = lib.Atlas("fx")
    for sid, frames, ox, oy, fps in (*sprites(), *fx_life.sprites(), *fx_faith.sprites(), *fx_folk.sprites()):
        atlas.add(sid, frames, ox, oy, fps)
    atlas.save()
