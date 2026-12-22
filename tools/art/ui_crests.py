"""Culture crests, 32x32, on shields of each people's own shape. Fields and charges use the TEAM key colours."""

import palette as P
from ui_kit import Pix, outline

T, G = P.TEAM, P.GOLD
# Upper-left halves of the shield outlines (mirrored), as points on a 32x32 canvas.
SHAPES = {
    "aldermoor": [(3, 2), (15, 2), (15, 30), (11, 27), (6, 22), (3, 16)],
    "sunhaven": [(3, 5), (6, 3), (10, 5), (15, 1), (15, 30), (11, 28), (5, 23), (3, 17)],
    "frostvale": "round",
    "rivermark": [(4, 2), (15, 2), (15, 30), (13, 28), (6, 27), (3, 24), (5, 15), (3, 7)],
    "ironhold": [(6, 1), (15, 1), (15, 30), (8, 27), (2, 20), (2, 6)],
    "starfall": [(15, 1), (15, 30), (13, 29), (2, 17), (2, 14), (13, 2)],
}
CHARGES = {
    "aldermoor": """
    ......##......
    ...###**###...
    ..#****####*..
    .#**#####*##..
    .#*###**#####.
    #**##**######o
    #*######**###o
    .####o##*##oo.
    ..#oo####ooo..
    ....oo##o.....
    ......##......
    ......#o......
    ......#o......
    .....##oo.....
    ...###.#.oo...
    """,
    "sunhaven": """
    .......#.......
    .......#.......
    ..#....#....#..
    ...#.......#...
    .....#####.....
    ....#**####....
    ...#**######...
    ##.#*#######.##
    ...########o...
    ....######o....
    .....###oo.....
    ...#.......o...
    ..#....#....o..
    .......#.......
    .......o.......
    """,
    "frostvale": """
    #............#
    ##..........##
    ###..####..#o#
    #*########o#o#
    .#*######*##o.
    .##*####*###o.
    .#..####..##o.
    .##..##..###o.
    ..########oo..
    ...##**##o....
    ....#**#o.....
    ....#..#o.....
    .....##o......
    """,
    "rivermark": """
    .....####......
    ....#**##o.....
    ...###..##.....
    ......####.....
    .....###o......
    ....##o........
    ....#*#####....
    ....#***####...
    .....#***####..
    ......####ooo..
    .......#.o.....
    .......#.o.....
    .##..##..##..##
    #..##..##..##..
    .##..##..##..##
    """,
    "ironhold": """
    ...#**###.....
    ...#*###o.....
    ......#o......
    ..............
    ###########...
    .##**********#
    ..##########oo
    ...#######oo..
    .....###o.....
    .....#*#o.....
    ....#*##oo....
    ..##*####ooo..
    ..########oo..
    """,
    "starfall": """
    .......#.......
    .......#.......
    ......#*#......
    ......#*#......
    .#...#**##...#.
    ..###*****###..
    ...##******#...
    #####**#**######
    ...##*****##o..
    ..###**####oo..
    .#...#*##o...o.
    ......#*o......
    ......##o......
    .......#.......
    .......o.......
    """,
}


def shape(name):
    m = Pix(32, 32)
    if SHAPES[name] == "round":
        m.ell(15.5, 15.5, 14, 14, P.INK)
    else:
        half = SHAPES[name]
        m.poly(half, P.INK)
        m.poly([(31 - x, y) for x, y in half], P.INK)
    return {(x, y) for y in range(32) for x in range(32) if m.px[x, y][3]}


def shrink(cells):
    return {(x, y) for x, y in cells if {(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)} <= cells}


def field(name, x, y):
    """Division of the field: the two darker team tones."""
    pattern = {
        "aldermoor": x > 15,
        "sunhaven": (x - 15.5) * (y - 15.5) > 0,
        "frostvale": (x + y) // 5 % 2 == 0,
        "rivermark": y > 20,
        "ironhold": abs(x - 15.5) < 5.5,
        "starfall": y < x,
    }[name]
    return T[1] if pattern else T[2]


def crest(name):
    p = Pix(32, 32)
    outer = shape(name)
    rim = shrink(outer)
    inner = shrink(rim)
    body = shrink(shrink(inner))
    for c in outer:
        p.dot(*c, P.INK)
    for x, y in rim:
        lit = (x - 1, y) not in rim or (x, y - 1) not in rim
        shade = (x + 1, y) not in rim or (x, y + 1) not in rim
        p.dot(x, y, G[4] if lit and not shade else G[1] if shade else G[2])
    for c in inner - shrink(inner):
        p.dot(*c, G[2])
    for c in shrink(inner) - body:
        p.dot(*c, P.INK)
    for x, y in body:
        top = (x, y - 1) not in body or (x - 1, y) not in body
        p.dot(x, y, T[0] if top else field(name, x, y))
    charge = Pix(32, 32)
    rows = [r for r in CHARGES[name].split("\n") if r.strip()]
    w = max(len(r.strip()) for r in rows)
    charge.art(CHARGES[name], {"#": T[3], "*": P.PLASTER[5], "o": P.PLASTER[2]}, 16 - w // 2, {"aldermoor": 7, "ironhold": 8}.get(name, 16 - len(rows) // 2))
    p.paste(outline(charge.img, T[0], diagonal=True))
    return p


def add_all(atlas, scale2):
    for name in SHAPES:
        atlas.add(f"crest/{name}", scale2(crest(name).img))
