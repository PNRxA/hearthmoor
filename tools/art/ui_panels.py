"""Nine-patch frames, buttons and bars.

Edges never change along their length, so stretching and tiling look the same. Only the sprites marked
`tile` have a textured centre, which wants tiling. Margins below are 1x; `add_all` doubles them.
"""

import random

import palette as P
from PIL import Image
from ui_kit import Pix, scale2

W, G, PL = P.WOOD, P.GOLD, P.PLASTER


def ring(p, i, tl, br=None, notch=0):
    """The `i`th rectangle in from the edge, lit from the north-west, with `notch` pixels off each corner."""
    br = br or tl
    x0, y0, x1, y1 = i, i, p.w - 1 - i, p.h - 1 - i
    p.line(x0 + notch, y1, x1 - notch, y1, br)
    p.line(x1, y0 + notch, x1, y1 - notch, br)
    p.line(x0 + notch, y0, x1 - notch, y0, tl)
    p.line(x0, y0 + notch, x0, y1 - notch, tl)


def box(w, h, fill, rings, notch=1):
    """Concentric rings around a flat fill; the outermost corners are clipped by `notch`."""
    p = Pix(w, h, fill)
    for i, r in enumerate(rings):
        ring(p, i, *(r if isinstance(r, tuple) and isinstance(r[0], tuple) else (r,)))
    for i in range(notch):
        for j in range(notch - i):
            for x, y in ((i, j), (w - 1 - i, j), (i, h - 1 - j), (w - 1 - i, h - 1 - j)):
                p.dot(x, y, P.CLEAR)
    if notch:  # close the outline across the clipped corner
        for i in range(notch + 1):
            j = notch - i
            for x, y in ((i, j), (w - 1 - i, j), (i, h - 1 - j), (w - 1 - i, h - 1 - j)):
                p.dot(x, y, rings[0] if isinstance(rings[0][0], int) else rings[0][0])
    return p


def grain(p, x, y, w, h, colors, seed, count, plank=0):
    """Sparse wood grain that wraps, so the centre tiles."""
    rnd = random.Random(seed)
    for _ in range(count):
        gx, gy, n, c = rnd.randrange(w), rnd.randrange(h), rnd.randint(3, 9), rnd.choice(colors)
        for i in range(n):
            p.dot(x + (gx + i) % w, y + gy, c)
    if plank:
        for gy in range(0, h, plank):
            p.rect(x, y + gy, w, 1, W[0])
            p.dot(x + (gy * 5) % w, y + gy + plank // 2, W[0])


BRASS_CORNER = """
kkkkkkkkkk..
k334444443k.
k343333332k.
k433222222k.
k43211kkkk..
k4321k......
k4321k......
k432k.......
k432k.......
k322k.......
.kkk........
"""
BRASS_KEY = {"k": P.INK, **{str(i): G[i] for i in range(6)}}


def corners(p, art, key, inset=0):
    c = Pix(16, 16)
    c.art(art, key)
    x1, y1 = p.w - 16 - inset, p.h - 16 - inset
    # Mirror the shapes but keep the light from the north-west: the far corners are a shade darker.
    dim = {**key, "4": key["3"], "3": key["2"], "2": key["1"]} if "4" in key else key
    d = Pix(16, 16)
    d.art(art, dim)
    p.paste(c, inset, inset)
    p.paste(c.img.transpose(Image.FLIP_LEFT_RIGHT), x1, inset)
    p.paste(c.img.transpose(Image.FLIP_TOP_BOTTOM), inset, y1)
    p.paste(d.img.transpose(Image.ROTATE_180), x1, y1)


def wood():
    p = box(56, 56, W[1], [P.INK, (W[4], W[2]), W[2], W[2], (W[1], W[3]), P.INK], notch=2)
    grain(p, 12, 12, 32, 32, [W[0]], 7, 14, plank=16)
    # Edge rows inside the frame repeat the centre's flat colour, with a soft shadow under the frame.
    for i in (6, 7):
        ring(p, i, W[0], W[1])
    corners(p, BRASS_CORNER, BRASS_KEY)
    for x, y in ((5, 5), (50, 5), (5, 50), (50, 50)):
        p.dot(x, y, G[5])
    return p


def parchment():
    p = box(48, 48, PL[4], [W[1], (PL[2], PL[1]), (PL[5], PL[3]), PL[4]], notch=2)
    rnd = random.Random(3)
    for _ in range(9):
        x, y = 8 + rnd.randrange(31), 8 + rnd.randrange(32)
        p.dot(x, y, PL[3])
        p.dot(x + 1, y, PL[3])
    # Worn corners.
    for fx in (0, 1):
        for fy in (0, 1):
            for x, y, c in ((2, 2, PL[2]), (3, 2, PL[3]), (2, 3, PL[3]), (4, 3, PL[3]), (3, 4, PL[3]), (5, 2, PL[3]), (2, 5, PL[3]),
                            (3, 3, PL[3])):
                p.dot(47 - x if fx else x, 47 - y if fy else y, c)
    return p


def dark():
    p = box(24, 24, W[0], [P.INK, (G[2], G[1]), P.INK], notch=1)
    ring(p, 3, W[1], W[0])
    for x, y in ((2, 2), (21, 2), (2, 21), (21, 21)):
        p.dot(x, y, G[3])
    return p


def tooltip():
    p = box(24, 24, P.INK, [P.INK, (G[3], G[1]), P.INK], notch=2)
    for x, y in ((3, 3), (20, 3), (3, 20), (20, 20)):
        p.dot(x, y, G[2])
    return p


def inset():
    return box(16, 16, W[0], [(P.INK, W[2]), (P.INK, W[1])], notch=0)


def parchment_inset():
    return box(16, 16, PL[3], [(PL[1], PL[5]), (PL[2], PL[3])], notch=0)


def title_ribbon():
    r = P.CLOTH_RED
    p = Pix(56, 22)
    for flip in (0, 1):
        def d(x, y, w, h, c):
            p.rect(55 - x - w + 1 if flip else x, y, w, h, c)
        for y in range(5, 22):  # folded tail with a swallow cut
            cut = min(y - 5, 21 - y) // 2
            d(cut, y, 14 - cut, 1, P.INK)
            if 5 < y < 21:
                d(cut + 1, y, 12 - cut, 1, r[1] if y < 20 else r[0])
        d(2, 7, 11, 1, G[2])
        d(2, 18, 11, 1, G[1])
        for i in range(4):  # shadow triangle behind the front band
            d(8 + i, 18 + i if i < 3 else 20, 5 - i, 1, r[0])
    p.rect(8, 0, 40, 18, P.INK)
    p.rect(9, 1, 38, 16, r[2])
    p.rect(9, 1, 38, 1, r[3])
    p.rect(9, 16, 38, 1, r[1])
    p.rect(9, 3, 38, 1, G[3])
    p.rect(9, 14, 38, 1, G[2])
    p.rect(9, 1, 1, 16, r[3])
    p.rect(46, 1, 1, 16, r[1])
    return p


def card(fill, hi, lo, edge, trim=None, corner=None):
    p = box(24, 24, fill, [edge, (trim or hi, trim or lo), *([(hi, lo)] if trim else [])], notch=2)
    if corner:
        for sx in (0, 1):
            for sy in (0, 1):
                for x, y in ((2, 2), (3, 2), (2, 3), (4, 2), (2, 4), (3, 3)):
                    p.dot(23 - x if sx else x, 23 - y if sy else y, corner)
    return p


def button(ramp, face, trim=None, pressed=False):
    """A carved block with a 2 px lip. Pressed buttons sink onto the lip."""
    w, h = 24, 20
    p = Pix(w, h)
    top = 2 if pressed else 0
    p.rect(1, 0 + top, w - 2, h - top, P.INK)
    p.rect(0, 1 + top, w, h - 2 - top, P.INK)
    bottom = h - 2 if pressed else h - 4
    p.rect(1, 1 + top, w - 2, h - 2 - top, ramp[face - 2] if face >= 2 else P.INK)
    p.rect(1, 1 + top, w - 2, bottom - top, ramp[face])
    if trim:
        p.rect(1, 1 + top, w - 2, bottom - top, trim[1])
        p.rect(1, 1 + top, w - 3, bottom - top - 1, trim[0])
        p.rect(2, 2 + top, w - 4, bottom - top - 2, ramp[face])
    k = 2 if trim else 1
    hi, lo = (ramp[face - 1], ramp[face]) if pressed else (ramp[min(5, face + 1)], ramp[face - 1])
    p.rect(k, k + top, w - 2 * k, 1, hi)
    p.rect(k, bottom + 1 - k, w - 2 * k, 1, lo)
    return p


GREY = [P.INK_SOFT, P.STONE[1], P.STONE[2], P.STONE[3], P.STONE[4], P.STONE[5]]


def tab(active):
    p = Pix(28, 20)
    f, hi, side, edge = (PL[4], PL[5], PL[3], W[1]) if active else (W[1], W[2], W[0], P.INK)
    top = 0 if active else 3
    p.rect(2, top, 24, 20 - top, edge)
    p.rect(1, top + 1, 26, 19 - top, edge)
    p.rect(0, top + 2, 28, 18 - top, edge)
    p.rect(2, top + 1, 24, 19 - top, f)
    p.rect(1, top + 2, 26, 18 - top, f)
    p.rect(3, top + 1, 22, 1, hi)
    p.rect(1, top + 3, 1, 17 - top, hi)
    p.rect(26, top + 3, 1, 17 - top, side)
    if active:
        p.rect(3, 2, 22, 1, G[2])
    else:
        p.rect(0, 19, 28, 1, P.INK)
    return p


def slot():
    p = box(24, 24, W[0], [P.INK, (W[3], W[1]), (P.INK, W[1])], notch=1)
    for x, y in ((1, 1), (22, 1), (1, 22), (22, 22)):
        p.dot(x, y, G[3])
    return p


def bar_bg():
    p = box(12, 8, W[0], [P.INK, (P.INK, W[1])], notch=1)
    p.rect(2, 1, 8, 1, P.INK)
    return p


def bar_fill(ramp, i):
    p = Pix(6, 8)
    p.rect(1, 1, 4, 6, ramp[i])
    p.rect(1, 1, 4, 1, ramp[i + 1])
    p.rect(1, 2, 4, 1, ramp[min(5, i + 2)])
    p.rect(1, 6, 4, 1, ramp[i - 1])
    p.rect(1, 2, 1, 4, ramp[i + 1])
    p.rect(4, 2, 1, 4, ramp[i - 1])
    return p


def scroll_track():
    return box(8, 16, W[0], [P.INK, (P.INK, W[1])], notch=1)


def scroll_grab(face=3):
    p = box(8, 16, G[face - 1], [P.INK, (G[face + 1], G[face - 2])], notch=1)
    return p


def field(focus):
    if focus:
        return box(16, 16, PL[5], [W[0], (G[3], G[3]), (PL[2], PL[4])], notch=1)
    return box(16, 16, PL[4], [W[0], (PL[1], PL[3]), (PL[3], PL[4])], notch=1)


def checkbox(on):
    p = box(12, 12, PL[4], [P.INK, (W[1], W[3]), (PL[2], PL[5])], notch=1)
    if on:
        p.art("""
        .......kk
        ......kGk
        .kk..kGGk
        kGgkkGgk.
        kGggGgk..
        .kGggk...
        ..kGk....
        ...k.....
        """, {"k": P.INK, "G": P.FOLIAGE[4], "g": P.FOLIAGE[3]}, 2, 1)
    return p


def slider_grab():
    p = Pix(10, 12)
    p.art("""
    ..kkkkkk..
    .k455553k.
    k45444432k
    k44333322k
    k443kk322k
    k43k33k22k
    k43k33k22k
    k433kk222k
    k43332221k
    k33222211k
    .k222111k.
    ..kkkkkk..
    """, BRASS_KEY)
    return p


MINIMAP_CORNER = """
..kkkkkkk.......
.k3444443kk.....
k344333333kk....
k443222223334k..
k43255222222k...
k432541kkkkk....
k43221kk........
k4322k..........
k3322k..........
kk332k..........
.kk32k..........
..k32k..........
...k3k..........
....k...........
"""


def minimap_frame():
    p = box(56, 56, P.CLEAR, [P.INK, (W[4], W[2]), W[2], (W[1], W[1]), (G[3], G[1]), P.INK], notch=2)
    corners(p, MINIMAP_CORNER, {**BRASS_KEY, "5": G[5]})
    return p


def notice(ramp, i):
    p = box(28, 20, W[0], [P.INK, (ramp[i], ramp[i - 1]), P.INK], notch=1)
    p.rect(1, 1, 5, 18, ramp[i])
    p.rect(1, 1, 5, 1, ramp[i + 1])
    p.rect(1, 1, 1, 18, ramp[i + 1])
    p.rect(1, 18, 5, 1, ramp[i - 1])
    p.rect(5, 2, 1, 17, ramp[i - 1])
    p.rect(6, 2, 1, 16, P.INK)
    p.dot(0, 0, P.CLEAR), p.dot(1, 1, P.INK), p.dot(1, 18, P.INK)
    return p


def divider():
    p = Pix(48, 5)
    p.rect(0, 2, 48, 1, W[2])
    p.rect(8, 3, 32, 1, PL[2])
    for x0, f in ((0, 0), (47, 1)):
        for x, y in ((2, 1), (3, 0), (4, 1), (2, 3), (3, 4), (4, 3), (1, 2), (3, 2), (5, 2), (3, 1), (3, 3), (2, 2), (4, 2)):
            p.dot(x0 - x if f else x, y, G[2] if (x, y) not in ((3, 2), (3, 1), (2, 2)) else G[4])
        p.dot(x0 - 7 if f else 7, 2, G[2])
    return p


def flourish():
    p = Pix(63, 9)
    c = {"g": G[2], "G": G[4], "w": W[2]}
    half = """
    ...............................g
    ..................ggg.........gG
    .................g...g...gg..gGG
    ...........ggg...g.g.g..g..g.gGG
    wwwwwwwwwwg...ggg..g..gg.gg.gGGG
    ...........ggg...g.g.g..g..g.gGG
    .................g...g...gg..gGG
    ..................ggg.........gG
    ...............................g
    """
    p.art(half, c)
    p.paste(p.img.crop((0, 0, 31, 9)).transpose(Image.FLIP_LEFT_RIGHT), 32, 0)
    return p


def seal():
    r = P.CLOTH_RED
    p = Pix(22, 22)
    p.ell(10.5, 10.5, 9.5, 9, P.INK)
    for x, y in ((3, 3), (18, 4), (2, 15), (17, 18), (9, 20), (20, 11)):
        p.ell(x, y, 1.5, 1.5, P.INK)
    p.ell(10.5, 10.5, 8.5, 8, r[2])
    for x, y in ((4, 4), (17, 5), (3, 15), (16, 17), (9, 18), (18, 11)):
        p.ell(x, y, 1, 1, r[2])
    p.ell(10.5, 10.5, 6, 6, r[1])
    p.ell(11, 11, 5.4, 5.4, r[2])
    for x, y in ((5, 5), (6, 4), (7, 3), (8, 3), (4, 6), (3, 8), (3, 9), (9, 2), (4, 4)):
        p.dot(x, y, r[4])
    p.art("""
    ....3....
    ...33....
    ...343...
    ..3443.3.
    .3.44533.
    .34455431
    .34555431
    ..345431.
    ...3331..
    """, {"1": r[0], "3": r[3], "4": r[4], "5": r[5]}, 6, 6)
    return p


def highlight():
    """Four golden corners around something that wants attention. Nothing in between."""
    p = Pix(24, 24)
    for x, y, dx, dy in ((0, 0, 1, 1), (23, 0, -1, 1), (0, 23, 1, -1), (23, 23, -1, -1)):
        for i in range(8):
            for j in range(4):
                for u, v in ((i, j), (j, i)):
                    edge = i == 7 or j in (0, 3) and u + v > 0
                    p.dot(x + dx * u, y + dy * v, P.INK if edge and not (u in (1, 2) and v in (1, 2)) else G[4 if (dx, dy) != (-1, -1) else 3])
        p.dot(x, y, P.CLEAR)
    return p


def focus():
    """Around whatever has the focus. Gold between two lines of ink, so that it stands out on wood, on paper and on itself."""
    p = Pix(16, 16)
    for inset, c in ((0, P.INK), (1, G[5]), (2, G[3]), (3, P.INK)):
        n = 16 - 2 * inset
        for i in range(n):
            for x, y in ((inset + i, inset), (inset + i, 15 - inset), (inset, inset + i), (15 - inset, inset + i)):
                p.dot(x, y, c)
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15)):
        p.dot(x, y, P.CLEAR)
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
        p.dot(x, y, P.INK)
    return p


def all_panels():
    """id: (image, l, t, r, b, tile)"""
    red = P.CLOTH_RED
    out = {
        "wood": (wood(), 12, 12, 12, 12, True),
        "parchment": (parchment(), 8, 8, 8, 8, True),
        "parchment_inset": (parchment_inset(), 3, 3, 3, 3),
        "dark": (dark(), 5, 5, 5, 5),
        "tooltip": (tooltip(), 5, 5, 5, 5),
        "inset": (inset(), 3, 3, 3, 3),
        "title_ribbon": (title_ribbon(), 16, 5, 16, 6),
        "card": (card(PL[3], PL[5], PL[2], W[1]), 5, 5, 5, 5),
        "card_hover": (card(PL[4], PL[5], PL[3], W[0], G[3]), 5, 5, 5, 5),
        "card_selected": (card(PL[5], PL[5], PL[4], P.INK, G[3], G[2]), 5, 5, 5, 5),
        "card_locked": (card(PL[1], PL[2], PL[0], P.INK_SOFT), 5, 5, 5, 5),
        "button": (button(W, 2), 5, 5, 5, 6),
        "button_hover": (button(W, 2, (G[3], G[2])), 5, 5, 5, 6),
        "button_pressed": (button(W, 2, (G[2], G[1]), True), 5, 6, 5, 5),
        "button_disabled": (button(GREY, 2), 5, 5, 5, 6),
        "button_toggled": (button(W, 3, (G[4], G[2]), True), 5, 6, 5, 5),
        "button_primary": (button(red, 2, (G[3], G[1])), 5, 5, 5, 6),
        "button_primary_hover": (button(red, 2, (G[5], G[3])), 5, 5, 5, 6),
        "button_primary_pressed": (button(red, 2, (G[2], G[1]), True), 5, 6, 5, 5),
        "button_primary_disabled": (button(GREY, 2, (PL[1], PL[0])), 5, 5, 5, 6),
        "tab": (tab(False), 5, 6, 5, 3),
        "tab_active": (tab(True), 5, 6, 5, 3),
        "slot": (slot(), 4, 4, 4, 4),
        "slot_hover": (box(24, 24, W[1], [P.INK, (G[4], G[2]), (P.INK, W[2])]), 4, 4, 4, 4),
        "bar_bg": (bar_bg(), 3, 3, 3, 3),
        "scroll_track": (scroll_track(), 3, 4, 3, 4),
        "scroll_grab": (scroll_grab(), 3, 4, 3, 4),
        "scroll_grab_hover": (scroll_grab(4), 3, 4, 3, 4),
        "input": (field(False), 4, 4, 4, 4),
        "input_focus": (field(True), 4, 4, 4, 4),
        "checkbox_off": (checkbox(False), 0, 0, 0, 0),
        "checkbox_on": (checkbox(True), 0, 0, 0, 0),
        "slider_track": (box(12, 6, W[0], [P.INK, (P.INK, W[1])]), 3, 2, 3, 2),
        "slider_grab": (slider_grab(), 0, 0, 0, 0),
        "minimap_frame": (minimap_frame(), 16, 16, 16, 16),
        "highlight": (highlight(), 8, 8, 8, 8),
        "focus": (focus(), 5, 5, 5, 5),
        "divider": (divider(), 9, 0, 9, 0),
        "flourish": (flourish(), 0, 0, 0, 0),
        "seal": (seal(), 0, 0, 0, 0),
    }
    for name, ramp, i in (("green", P.FOLIAGE, 3), ("gold", G, 3), ("red", red, 2), ("blue", P.ROOF_BLUE, 3), ("violet", P.MAGIC, 2)):
        out[f"bar_fill_{name}"] = (bar_fill(ramp, i), 3, 3, 2, 3)
    for name, ramp, i in (("info", P.ROOF_BLUE, 3), ("good", P.FOLIAGE, 3), ("warning", G, 3), ("danger", red, 2), ("epic", P.MAGIC, 3)):
        out[f"notice_{name}"] = (notice(ramp, i), 8, 4, 4, 4)
    return out


def add_all(atlas):
    for name, (p, l, t, r, b, *tile) in all_panels().items():
        extra = {"tile": True} if tile else {}
        atlas.add(f"panel/{name}", scale2(p.img), l=2 * l, t=2 * t, r=2 * r, b=2 * b, **extra)
