"""The HEARTHMOOR logo: chiselled golden letters on a carved beam, with a fire burning in the first O."""

import random

import palette as P
from ui_kit import Pix, outline

W, H = 238, 74
G, WD, S, F = P.GOLD, P.WOOD, P.STONE, P.FIRE
CAP = 30  # letter height
STEM = 6


def _stem(p, x, h, w=STEM):
    """An upright with flared slab ends."""
    p.rect(x, 0, w, h, P.INK)
    for y, e in ((0, 2), (1, 2), (2, 1), (h - 3, 1), (h - 2, 2), (h - 1, 2)):
        p.rect(x - e, y, w + 2 * e, 1, P.INK)


def letter(ch, h=CAP):
    ink = P.INK
    if ch == "H":
        p = Pix(23, h)
        _stem(p, 2, h), _stem(p, 15, h)
        p.rect(8, h // 2 - 3, 7, 5, ink)
        p.poly([(10, h // 2 - 3), (11, h // 2 - 5), (12, h // 2 - 5), (13, h // 2 - 3)], ink)
        p.poly([(10, h // 2 + 1), (11, h // 2 + 3), (12, h // 2 + 3), (13, h // 2 + 1)], ink)
    elif ch == "E":
        p = Pix(19, h)
        _stem(p, 2, h)
        p.rect(2, 0, 15, 5, ink), p.rect(2, h - 5, 16, 5, ink), p.rect(8, h // 2 - 2, 6, 4, ink)
        p.poly([(13, 4), (18, 0), (18, 9)], ink), p.rect(15, 0, 3, 8, ink)
        p.poly([(13, h - 5), (18, h - 9), (18, h - 1)], ink), p.rect(16, h - 8, 3, 8, ink)
        p.rect(13, h // 2 - 5, 3, 10, ink)
    elif ch == "A":
        p = Pix(25, h)
        p.poly([(10, 0), (14, 0), (23, h - 1), (16, h - 1), (11, 9), (7, h - 1), (2, h - 1)], ink)
        p.rect(9, 0, 7, 2, ink), p.rect(7, h - 11, 11, 4, ink)
        for x in (0, 14):
            p.rect(x, h - 2, 10 if x else 9, 2, ink), p.rect(x + 1, h - 3, 7, 1, ink)
    elif ch == "R":
        p = Pix(23, h)
        p.ell(12, 8, 8, 8.4, ink), p.ell(11, 8, 2.6, 3.2, P.CLEAR)
        p.rect(2, 0, 10, 5, ink), p.rect(2, 12, 11, 5, ink)
        p.poly([(9, 15), (15, 15), (22, h - 1), (15, h - 1)], ink), p.rect(14, h - 2, 9, 2, ink)
        _stem(p, 2, h)
    elif ch == "T":
        p = Pix(23, h)
        _stem(p, 8, h)
        p.rect(0, 0, 23, 5, ink), p.rect(0, 0, 3, 9, ink), p.rect(20, 0, 3, 9, ink), p.rect(3, 5, 1, 2, ink), p.rect(19, 5, 1, 2, ink)
    elif ch == "M":
        p = Pix(31, h)
        _stem(p, 2, h), _stem(p, 23, h)
        p.poly([(2, 0), (9, 0), (15, 15), (21, 0), (28, 0), (17, 25), (13, 25)], ink)
        _stem(p, 23, h), _stem(p, 2, h)
    else:  # O
        p = Pix(26, h)
        p.ell(12.5, h / 2 - 0.5, 12.2, h / 2 - 0.8, ink)
        p.ell(12.5, h / 2 - 0.5, 5.4, h / 2 - 7, P.CLEAR)
    return p


def chisel(mask, ramp=G):
    """Cuts a mask into a bevelled letter: light bands on the face, a V-groove, and a deep wooden side."""
    w, h = mask.w, mask.h
    solid = {(x, y) for y in range(h) for x in range(w) if mask.px[x, y][3]}

    def shrink(c):
        return {(x, y) for x, y in c if {(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)} <= c}
    core = shrink(shrink(solid))
    out = Pix(w, h)
    for x, y in solid:
        lit = (x, y - 1) not in solid or (x - 1, y) not in solid
        shade = (x, y + 1) not in solid or (x + 1, y) not in solid
        level = 4 if y < h * 0.4 else 3
        if lit and not shade:
            level = 5
        elif shade:
            level = 1 if not lit else 3
        elif (x, y) in core:
            level = 2 if (x - 1, y) not in core or (x, y - 1) not in core else level
        out.dot(x, y, ramp[level])
    return out


def fire(w=17, h=34):
    """The hearth fire: nested tongues, hottest at the root."""
    p = Pix(w, h)
    c = w // 2
    for k, (scale, color) in enumerate(((1.0, F[2]), (0.76, F[3]), (0.52, F[4]), (0.28, F[5]))):
        top = h - 1 - int((h - 2) * scale)
        r = (c - 0.2) * scale
        for x0, dy, rw in ((0, 0, 1.0), (-0.45, 9, 0.55), (0.5, 6, 0.5)):
            tip = top + int(dy * scale)
            for y in range(tip, h):
                t = (y - tip) / max(1, h - 1 - tip)  # 0 at the tip, 1 at the root
                half = r * rw * min(1.0, 1.5 * t) * (1 if t < 0.75 else 1 - (t - 0.75) * 1.4)
                bend = 1.6 * scale * (1 if (y // 4 + k) % 2 else -1) * (1 - t)
                for x in range(w):
                    if abs(x - c - x0 * r - bend) <= half:
                        p.dot(x, y, color)
    return p


def logo():
    p = Pix(W, H)
    base = 56  # baseline of the letters
    # The beam the letters stand on, with a carved vine.
    p.rect(10, base + 1, W - 20, 10, WD[2])
    p.rect(10, base + 1, W - 20, 1, WD[4]), p.rect(10, base + 2, W - 20, 1, WD[3]), p.rect(10, base + 9, W - 20, 2, WD[1])
    rnd = random.Random(2)
    for _ in range(46):
        x = rnd.randrange(12, W - 26)
        p.rect(x, base + 3 + rnd.randrange(6), rnd.randint(4, 12), 1, WD[1])
    for x0 in (6, W - 18):  # brass caps
        p.rect(x0, base, 12, 12, G[2])
        p.rect(x0, base, 12, 1, G[4]), p.rect(x0, base, 1, 12, G[4]), p.rect(x0, base + 11, 12, 1, G[1]), p.rect(x0 + 11, base, 1, 12, G[1])
        p.rect(x0 + 4, base + 4, 4, 4, G[4]), p.rect(x0 + 5, base + 5, 3, 3, G[1])
    beam = outline(p.img)
    # Letters.
    text, x = Pix(W, H), 10
    hearth = None
    for i, ch in enumerate("HEARTHMOOR"):
        h = CAP + 8 if i == 0 else CAP
        face = chisel(letter(ch, h))
        if ch == "O" and hearth is None:
            hearth = (x, base - h)
        text.paste(face, x, base - h)
        x += face.w - (3 if ch in "AT" else 2)
    side = Pix(W, H)  # extrusion, down and to the right
    for d, c in ((3, WD[0]), (2, WD[1]), (1, WD[1])):
        for yy in range(H):
            for xx in range(W):
                if text.px[xx, yy][3]:
                    side.dot(xx + (d + 1) // 2, yy + d, c)
    side.paste(text)
    out = Pix(W, H)
    out.paste(beam)
    out.paste(outline(outline(side.img), P.INK, sides="nw"))
    # A stone hearth ring in the first O with the fire climbing out of it.
    ox, oy = hearth
    out.ell(ox + 12.5, oy + CAP / 2 - 0.5, 6.4, CAP / 2 - 5.4, P.INK)
    out.ell(ox + 12.5, oy + CAP / 2 - 0.5, 5.4, CAP / 2 - 6.4, F[0])
    flame = Pix(W, H)
    flame.paste(fire(15, 40), ox + 5, oy + CAP - 7 - 40)
    out.paste(outline(flame.img, F[0]))
    for x0, y0 in ((ox + 6, oy + CAP - 8), (ox + 11, oy + CAP - 7), (ox + 16, oy + CAP - 8)):  # logs
        out.rect(x0, y0, 5, 3, WD[2]), out.rect(x0, y0, 5, 1, WD[4]), out.rect(x0 + 4, y0 + 1, 1, 2, WD[0])
    for sx, sy, c in ((ox + 4, 8, F[4]), (ox + 21, 12, F[3]), (ox + 19, 3, F[4]), (ox + 1, 16, F[3])):
        out.dot(sx, sy, c)
    # Ivy on the tall H.
    leaf = P.FOLIAGE
    for lx, ly in ((9, 24), (13, 30), (9, 37), (14, 44), (9, 50), (16, 53), (22, 55), (30, 54)):
        out.art("""
        .kkk.
        kabbk
        kbbck
        .kck.
        ..k..
        """, {"k": P.INK, "a": leaf[5], "b": leaf[4], "c": leaf[2]}, lx - 2, ly - 2)
    return out


def app_icon():
    """64x64: a cottage whose whole front is a burning hearth, in a brass frame."""
    p = Pix(64, 64)
    night = P.MAGIC
    p.rect(3, 0, 58, 64, P.INK), p.rect(0, 3, 64, 58, P.INK), p.rect(1, 1, 62, 62, P.INK)
    p.rect(3, 1, 58, 62, G[2]), p.rect(1, 3, 62, 58, G[2]), p.rect(2, 2, 60, 60, G[2])
    p.rect(3, 1, 58, 1, G[4]), p.rect(1, 3, 1, 58, G[4]), p.rect(3, 62, 58, 1, G[1]), p.rect(62, 3, 1, 58, G[1])
    p.rect(4, 4, 56, 56, P.INK)
    view = Pix(54, 54, night[0])
    view.ell(27, 35, 26, 26, night[1]), view.ell(27, 37, 20, 20, night[2])
    p.paste(view, 5, 5)
    for x, y in ((9, 9), (20, 12), (50, 8), (55, 19), (13, 24), (44, 13), (54, 33), (8, 36)):
        p.dot(x, y, P.PLASTER[5])
    p.rect(5, 52, 54, 7, P.FOLIAGE[1]), p.rect(5, 52, 54, 1, P.FOLIAGE[3])
    house = Pix(64, 64)
    house.rect(43, 14, 6, 14, S[2]), house.rect(43, 14, 1, 14, S[4]), house.rect(48, 14, 1, 14, S[1]), house.rect(42, 13, 8, 2, S[3])
    house.rect(15, 32, 34, 23, S[3]), house.rect(15, 32, 2, 23, S[4]), house.rect(46, 32, 3, 23, S[2])
    for y in range(36, 55, 5):
        house.rect(15, y, 34, 1, S[2])
        for x in range(18 + (y // 5 % 2) * 4, 49, 8):
            house.rect(x, y - 4, 1, 4, S[2])
    red = P.ROOF_RED
    for j in range(22):
        hw = 1 + j
        house.rect(32 - hw, 12 + j, 2 * hw, 1, red[2 + (j % 4 < 2)])
        house.rect(32 - hw, 12 + j, 2, 1, red[4]), house.rect(31 + hw - 1, 12 + j, 2, 1, red[1])
    house.rect(10, 33, 44, 2, red[1])
    p.paste(outline(house.img))
    p.ell(31.5, 42, 12, 12, P.INK), p.rect(19, 42, 26, 14, P.INK)
    p.ell(31.5, 42, 11, 11, S[5]), p.rect(20, 42, 24, 13, S[4])
    p.ell(31.5, 43, 10, 9.5, P.INK), p.rect(21, 43, 22, 13, P.INK)
    p.ell(31.5, 43, 9, 8.5, F[0]), p.rect(22, 43, 20, 12, F[0])
    flame = Pix(64, 64)
    flame.paste(fire(17, 25), 23, 29)
    p.paste(outline(flame.img, F[0]))
    for x, w in ((23, 9), (32, 9), (28, 8)):
        y = 52 if x != 28 else 50
        p.rect(x, y, w, 3, WD[2]), p.rect(x, y, w, 1, WD[4]), p.rect(x + w - 1, y + 1, 1, 2, WD[0])
    return p
