"""Icons for ships, their yard, their techs and the people who sail them for a living."""

import ui_parts as parts
from ui_kit import Icon

HULL = """
ww..........ww
wwwwwwwwwwwwww
.wwwwwwwwwwww.
..wwwwwwwwww..
"""
SKULL = """
p......p
.pppppp.
.pkppkp.
.pppppp.
..pkkp..
p..pp..p
"""


def boat(hull="w", trim=None, y=10):
    ic = Icon().art(HULL, 1, y, swap={"w": hull}, cut=True)
    if trim:
        ic.dot(trim, *[(x, y + 1) for x in range(2, 14)])
    return ic.art("aa.aaa.aaa.aaa", 1, y + 4, cut=True)


def sail(ic, rows, x, y, cut=True):
    return ic.art(rows, x, y, cut=cut)


def fishing_boat():
    ic = Icon().rect("w", 5, 1, 1, 10).art("""
    b....
    bbb..
    bbbb.
    bbbbb
    bbbbb
    bbbbb
    """, 6, 2)
    ic.add(boat("e"))
    # The catch, over the side.
    return ic.art("""
    .nnn..n
    nknnnnn
    nnnnnn.
    .nnn..n
    """, 9, 6, cut=True, swap={"n": "m"})


def cog():
    ic = Icon().rect("w", 7, 0, 1, 11).art("""
    bpppbbbppp
    bpppbbbppp
    bpppbbbppp
    bpppbbbppp
    bpppbbbppp
    .pppbbbpp.
    """, 3, 2, cut=True, swap={"b": "r"})
    return ic.add(boat()).art("www\nwww", 1, 8, cut=True)


def trader():
    ic = Icon().rect("w", 7, 0, 1, 11).art("""
    .pppppppp
    pppppppppp
    pppppppppp
    pppppppppp
    pppppppppp
    .pppppppp.
    """, 3, 2, cut=True).add(boat("e", "g"))
    return ic.ell("g", 7.5, 5, 2.2, cut=True).dot("G", (7, 5), (8, 5))


def galley():
    ic = Icon().rect("w", 7, 0, 1, 10).art("""
    rrrrrrrr
    rrrppprr
    rrrppprr
    .rrrrrr.
    .rrrrrr.
    """, 4, 2, cut=True)
    ic.art("""
    w............w
    wwwwwwwwwwwwwwg
    .rrrrrrrrrrrrgg
    """, 0, 9, cut=True)
    for x in (3, 6, 9, 12):
        ic.line("t", x, 12, x - 2, 15)
    return ic


def frigate():
    ic = Icon().rect("w", 3, 1, 1, 9).rect("w", 8, 0, 1, 10).rect("w", 12, 2, 1, 8)
    ic.art("ppp\nppp\n", 2, 2, cut=True).art("pppp\npppp\nppppp\nppppp", 6, 1, cut=True).art("ppp\nppp", 11, 3, cut=True)
    ic.art("pppp\npppp\nbbbb", 1, 5, cut=True).art("ppppp\nbbbbb", 6, 6, cut=True).art("pppp\nbbbb", 11, 6, cut=True)
    ic.add(boat("w", "g", 9))
    return ic.dot("k", (4, 11), (6, 11), (8, 11), (10, 11), (12, 11))


def pirate():
    ic = Icon().rect("w", 7, 0, 1, 11).art("""
    SSSSSSSSSS
    SSSSSSSSSS
    SSSSSSSSSS
    SSSSSSSSSS
    SSSSSSSSSS
    SSSSSSSSSS
    SSSSSSSSS.
    .SSSSSSS..
    """, 3, 1, cut=True)
    return ic.add(boat("d", "r")).art(SKULL, 4, 2)


def shipyard():
    """Ribs on the slip, and the hammer that puts planks on them."""
    ic = Icon()
    for x in (2, 5, 8, 11):
        ic.line("w", x, 5, x + 1, 12)
    ic.art("""
    w...........w
    ww.........ww
    .wwwwwwwwwww.
    ..wwwwwwwww..
    """, 1, 10, cut=True)
    ic.line("t", 1, 15, 14, 15)
    return ic.art("""
    ..mmm....
    .mmmmm...
    ..mmmmm..
    ...wmmmm.
    ..ww.mm..
    .ww......
    ww.......
    """, 6, 1, cut=True)


def shipbuilding():
    """The draught of a ship, drawn in blue."""
    ic = Icon().art("""
    .pppppppppppp.
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    .ppppppppppppp
    """, 1, 2)
    return ic.art("""
    .....b....
    .....bbb..
    .....bbbb.
    .....bbb..
    .....b....
    b....b...b
    bbbbbbbbbb
    .bbbbbbbb.
    """, 3, 4).line("r", 2, 13, 9, 13).art("""
    .mm
    mmm
    wm.
    """, 12, 0, cut=True).line("w", 9, 5, 12, 2)


def compass():
    ic = Icon().ell("g", 7.5, 7.5, 7).ell("p", 7.5, 7.5, 5.3, cut=True)
    ic.dot("k", (7, 2), (8, 2), (7, 13), (8, 13), (2, 7), (2, 8), (13, 7), (13, 8))
    ic.poly("r", [(11, 4), (6, 7), (8, 9)]).poly("b", [(4, 11), (6, 6), (9, 9)])
    return ic.dot("k", (7, 7), (8, 8), (7, 8), (8, 7))


def ship_wheel():
    ic = Icon()
    for a, b in (((7, 0), (7, 15)), ((0, 7), (15, 7)), ((2, 2), (13, 13)), ((13, 2), (2, 13))):
        ic.line("w", *a, *b, 1)
    ic.ring("w", 7.5, 7.5, 5.4, 2, cut=True)
    return ic.ell("g", 7.5, 7.5, 1.8, cut=True)


def cove():
    ic = Icon().rect("w", 2, 1, 2, 14).art("""
    SSSSSSSSSS.
    SSSSSSSSSSS
    SSSSSSSSSSS
    SSSSSSSSSSS
    SSSSSSSSSSS
    SSSSSSSSSSS
    SSSSSSSSSS.
    SSSS..SSS..
    """, 4, 1, cut=True).art(SKULL, 5, 2)
    return ic.art("zzzzzzzzzzzz\naaaaaaaaaaaa", 1, 13, cut=True)


def gangway(out):
    """An arrow into the boat, or out of it."""
    ic = Icon().add(boat("w", "r", 9))
    arrow = Icon()
    if out:
        parts.arrow(arrow, "g", 7, 8, 7, 0, head=3, width=2)
    else:
        parts.arrow(arrow, "f", 7, 0, 7, 8, head=3, width=2)
    return ic.add(arrow, cut=True)


def all_icons():
    unit = {"fishing_boat": fishing_boat(), "transport_cog": cog(), "trade_ship": trader(), "galley": galley(), "frigate": frigate(),
            "pirate_ship": pirate()}
    return {
        "unit": unit,
        "class": {"ship": ship_wheel()},
        "building": {"shipyard": shipyard()},
        "tech": {"shipbuilding": shipbuilding(), "navigation": compass()},
        "poi": {"pirate_cove": cove()},
        "": {"embark": gangway(False), "disembark": gangway(True), "ship": ship_wheel()},
    }
