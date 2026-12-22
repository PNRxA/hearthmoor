"""The standard that a town raises beside its hall for the faith it keeps: a banner on a pole, stirring a little. Part of
atlas `fx`."""

import palette as P
from ui_kit import Pix, outline

W, G = P.WOOD, P.GOLD
EMBLEMS = {
    "kept_flame": ("""
    ..y..
    .yy..
    .yyy.
    yywyy
    yywyy
    .yyy.
    """, {"y": P.FIRE[4], "w": P.FIRE[5]}, P.CLOTH_RED),
    "long_river": ("""
    ..ww.
    .ww..
    ww...
    .www.
    ...ww
    ..ww.
    """, {"w": P.WATER[5]}, P.WATER),
    "quiet_orchard": ("""
    .rr..
    rrrr.
    grrrg
    .rrr.
    ..b..
    ..b..
    """, {"r": P.FOLIAGE[5], "g": P.CLOTH_RED[4], "b": P.PLASTER[4]}, P.FOLIAGE),
    "many_doors": ("""
    .ppp.
    ppppp
    pyyyp
    pyyyp
    pyyyp
    pyyyp
    """, {"p": P.MAGIC[4], "y": P.WINDOW_LIT[2]}, P.MAGIC),
    "patient_stone": ("""
    .....
    ..w..
    .www.
    .....
    wwwww
    wwwww
    """, {"w": P.STONE[5]}, P.BLOSSOM),
    "wider_sky": ("""
    ..y..
    ..y..
    yywyy
    .yyy.
    .y.y.
    y...y
    """, {"y": P.GOLD[4], "w": P.GOLD[5]}, P.ROOF_BLUE),
}


def standard(faith, frame):
    art, key, c = EMBLEMS[faith]
    p = Pix(17, 32)
    # The pole, a gilded knob and the crossbar.
    p.rect(8, 3, 2, 28, W[3]), p.rect(8, 3, 1, 28, W[5]), p.rect(3, 5, 12, 1, W[4]), p.rect(8, 1, 2, 2, G[4]), p.dot(8, 1, G[5])
    sway = (0, 1, 1, 0)[frame]
    for j in range(15):
        shift = sway if j > 9 else 0
        # Two tails at the hem.
        for i in range(9):
            if j >= 13 and 5 - (j - 12) < i + 1 < 4 + (j - 12) + 1:
                continue
            shade = 3 if i == 0 else 1 if i == 8 or j == 0 else 2
            p.dot(4 + i + shift, 6 + j, c[shade])
    p.art(art, key, 6, 9)
    p.rect(4, 6, 9, 1, G[3])
    return outline(p.img)


def sprites():
    """Every sprite as (id, frames, ox, oy, fps)."""
    for faith in EMBLEMS:
        yield f"fx/faith/{faith}", [standard(faith, f) for f in range(4)], 9, 31, 2
