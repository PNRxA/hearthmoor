"""Icons for the workshop: tools of the map editor, ways to mirror, and what players make."""

from ui_kit import Icon


def brush():
    ic = Icon().line("w", 13, 1, 8, 6, 2).line("m", 8, 6, 6, 8, 3, cut=True)
    return ic.art("""
    ...ll
    .llll
    lllll
    llll.
    lll..
    """, 1, 9, cut=True)


def bucket():
    ic = Icon().ring("M", 8, 5, 5)
    ic.poly("s", [(3, 5), (13, 5), (12, 14), (4, 14)], cut=True).rect("a", 4, 5, 9, 2, cut=True, lv=4)
    return ic.art("""
    aa
    aa
    a.
    a.
    """, 2, 7, cut=True)


def rubber():
    return Icon().poly("c", [(1, 10), (6, 5), (11, 10), (6, 14)]).poly("n", [(6, 5), (10, 1), (15, 6), (11, 10)], cut=True)


def step(up):
    """A hill with the way it goes."""
    ic = Icon().poly("l", [(0, 14), (4, 9), (11, 9), (15, 14)]).rect("e", 0, 14, 16, 1)
    arrow = """
    ...##...
    ..####..
    .######.
    ########
    ...##...
    ...##...
    ...##...
    """
    rows = [r.strip() for r in arrow.split("\n") if r.strip()]
    return ic.art("\n".join(rows if up else rows[::-1]), 4, 1, cut=True, swap={"#": "g" if up else "a"})


def river():
    ic = Icon().rect("l", 0, 1, 16, 14)
    return ic.line("a", 3, 1, 5, 5, 4, lv=3).line("a", 5, 5, 10, 9, 4, lv=3).line("a", 10, 9, 11, 14, 5, lv=3).dot("a", (4, 3), (7, 7), (10, 10), (11, 12), lv=5)


def back_arrow(flip):
    return Icon().art("""
    ....##.......
    ...###.......
    ..####.......
    .#########...
    ###########..
    .##########..
    ..####...###.
    ...###....##.
    ....##....##.
    .........###.
    ....#######..
    ....######...
    """, swap={"#": "g"}, flip=flip)


def pennant(m="r"):
    ic = Icon().rect("w", 4, 1, 2, 14).poly(m, [(6, 2), (14, 5), (6, 9)], cut=True)
    return ic.rect("e", 2, 14, 6, 2, cut=True)


def scroll():
    ic = Icon().rect("p", 2, 2, 12, 12).rect("z", 1, 1, 14, 2, cut=True).rect("z", 1, 13, 14, 2, cut=True)
    return ic.ell("l", 6, 7, 3, 2.4).ell("a", 11, 10, 2, 1.4).dot("r", (6, 7), (10, 5), (11, 6), (10, 7), (12, 5), (12, 7), lv=3)


def crate():
    ic = Icon().rect("w", 1, 4, 14, 11).rect("d", 1, 4, 14, 1).rect("t", 1, 1, 14, 3, cut=True)
    return ic.rect("g", 7, 1, 2, 14, cut=True).rect("d", 1, 9, 5, 1).rect("d", 10, 9, 5, 1)


def bench():
    """A hammer over a map on a table."""
    ic = Icon().rect("p", 2, 8, 12, 4).dot("l", (4, 9), (5, 9), (5, 10), (10, 10), (11, 10)).rect("w", 0, 11, 16, 2, cut=True).rect("d", 1, 13, 2, 3).rect("d", 13, 13, 2, 3)
    return ic.line("w", 4, 8, 10, 2, 2, cut=True).poly("m", [(7, 0), (14, 4), (12, 7), (5, 3)], cut=True)


def parcel(inward):
    ic = Icon().rect("w", 1, 7, 14, 8).rect("d", 1, 11, 14, 1).rect("k", 3, 7, 10, 2)
    rows = ["..##..", "..##..", "..##..", "######", ".####.", "..##.."]
    return ic.art("\n".join(rows if inward else rows[::-1]), 5, 1 if inward else 0, cut=True, swap={"#": "g"})


def mirror(lines, blobs):
    ic = Icon().rect("l", 1, 1, 14, 14, lv=3)
    for x, y in blobs:
        ic.rect("q", x, y, 3, 3, cut=True)
    for k in lines:
        if k == "|":
            ic.rect("n", 7, 1, 2, 14, cut=True)
        elif k == "-":
            ic.rect("n", 1, 7, 14, 2, cut=True)
    return ic


def compass():
    return Icon().ring("g", 7.5, 7.5, 7, 2).poly("r", [(7, 2), (9, 7), (6, 7)]).poly("n", [(6, 8), (9, 8), (8, 13)]).dot("g", (7, 7), (8, 7), (7, 8), (8, 8))


def all_icons():
    a, b, c, d = (3, 3), (10, 3), (3, 10), (10, 10)
    return {"workshop": {
        "bench": bench(), "map": scroll(), "scenario": compass(), "mod": crate(), "take_in": parcel(True), "give_away": parcel(False),
        "ground": brush(), "fill": bucket(), "raise": step(True), "lower": step(False), "river": river(), "clear": rubber(), "start": pennant(),
        "undo": back_arrow(False), "redo": back_arrow(True),
        "none": mirror("", [a]), "left_right": mirror("|", [a, b]), "top_bottom": mirror("-", [a, c]), "both": mirror("|-", [a, b, c, d]),
        "turned": mirror("", [a, d]).ring("n", 7.5, 7.5, 2.4, 1, cut=True), "quarters": mirror("", [a, b, c, d]).ring("n", 7.5, 7.5, 2.4, 1, cut=True),
    }}
