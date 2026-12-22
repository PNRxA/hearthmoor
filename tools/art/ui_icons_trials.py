"""Icons for scenarios, medals and the choices for a new world."""

import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_sea as sea
import ui_icons_verbs as verbs
import ui_icons_works as works
import ui_parts as parts
from ui_kit import Icon


def medal(m, ribbon="b"):
    ic = Icon().poly(ribbon, [(3, 0), (7, 0), (9, 6), (6, 7)]).poly(ribbon, [(12, 0), (8, 0), (6, 6), (9, 7)], lv=1 if ribbon == "b" else None)
    return ic.ell(m, 7.5, 10, 4.6, 4.6, cut=True).art("""
    ..+..
    .+++.
    +++++
    .+++.
    .+.+.
    """, 5, 8, swap={"+": m})


def land(*blobs):
    """Land on a square of sea."""
    ic = Icon().rect("a", 1, 1, 14, 14, lv=2)
    ic.dot("a", (3, 3), (4, 3), (11, 13), (12, 13), (12, 2), lv=4)
    for m, cx, cy, rx, ry in blobs:
        ic.ell(m, cx, cy, rx, ry)
    return ic


def maps():
    peaks = land(("l", 7.5, 8, 5.6, 5.4)).poly("S", [(3, 11), (6, 4), (9, 11)], cut=True).poly("S", [(7, 12), (10, 6), (13, 12)], cut=True).dot("n", (6, 5), (6, 6), (5, 6), (10, 7), (10, 8))
    return {
        "continent": land(("z", 7.5, 7.5, 6, 5.4), ("l", 7.5, 7, 5, 4.4)).dot("f", (6, 6), (7, 6), (9, 8), (10, 8), (5, 9)),
        "islands": land(("l", 4.5, 4.5, 2.6, 2), ("l", 11, 6, 2, 2.6), ("l", 5, 11, 2.4, 2), ("z", 11.5, 12, 1.4, 1)),
        "two_lands": land(("l", 3.6, 7.5, 2.2, 5.6), ("l", 11.6, 7.5, 2.2, 5.6)),
        "highlands": peaks,
    }


def oath():
    """A turnip, crossed out."""
    ic = Icon().ell("c", 7, 9.5, 4, 3.6).rect("v", 4, 6, 7, 2, lv=3).line("l", 7, 5, 4, 1, 2).line("l", 7, 5, 10, 1, 2).dot("c", (7, 14))
    return ic.line("r", 1, 14, 14, 1, 2, cut=True, lv=3)


def two_roofs():
    return Icon().poly("q", [(0, 7), (4, 2), (8, 7)]).rect("p", 1, 7, 6, 6).poly("B", [(8, 9), (12, 4), (15, 9)], cut=True).rect("p", 9, 9, 6, 4).dot("y", (3, 9), (4, 9), (11, 10), (12, 10)).rect("a", 7, 13, 9, 2, cut=True)


def here():
    """Look, down there."""
    return Icon().rect("g", 5, 1, 6, 6).poly("g", [(1, 7), (14, 7), (8, 14), (7, 14)]).rect("g", 6, 2, 1, 7, lv=5)


def all_icons():
    v, u, b, sky = verbs.verbs(), works.units(), works.buildings(), goods.seasons_and_sky()
    return {
        "medal": {"bronze": medal("O", "b"), "silver": medal("m", "b"), "gold": medal("g", "r")},
        "map": maps(),
        "temperament": {"gentle": ideas.handshake(), "mixed": v["neutral"], "fierce": ideas.crossed_swords()},
        "might": {"timid": u["raider_archer"], "usual": u["raider"], "bold": u["warlord"]},
        "pace": {"relaxed": verbs.hourglass(), "normal": v["play"], "brisk": v["fast"]},
        "scenario": {
            "long_winter": sky["season"]["winter"], "golden_isles": sea.trader(), "high_walls": b["wall"], "ploughless": oath(),
            "two_hearths": two_roofs(), "last_ember": Icon().art(parts.FLAME), "first_hearth": b["house"],
        },
        "": {"scenarios": medal("g", "r"), "learn": works.mortarboard(), "here": here()},
    }
