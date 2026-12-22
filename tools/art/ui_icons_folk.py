"""Icons about people: families, feuds, stones, the gazette and the dilemmas they bring along."""

import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_life as life
import ui_icons_verbs as verbs
import ui_icons_works as works
import ui_parts as parts
from ui_kit import Icon


def heart():
    return Icon().art("""
    .rrr...rrr.
    rrrrr.rrrrr
    r++rrrrrrrr
    r+rrrrrrrrr
    rrrrrrrrrrr
    .rrrrrrrrr.
    ..rrrrrrr..
    ...rrrrr...
    ....rrr....
    .....r.....
    """)


def head(ic, x, y, hair, cloth, r=2.4):
    """Somebody small, from the shoulders up."""
    ic.ell(cloth, x, y + 7, r + 1.6, 3.4, cut=True)
    ic.ell("h", x, y + 1.6, r, r + 0.4, cut=True)
    ic.ell(hair, x, y - 0.4, r, r - 1)
    return ic


def folk():
    ic = Icon()
    head(ic, 11, 3, "d", "b")
    return head(ic, 4.5, 4, "o", "r")


def family():
    ic = Icon()
    head(ic, 3.5, 3, "d", "b")
    head(ic, 11.5, 3, "o", "f")
    return head(ic, 7.5, 7, "t", "r", 1.9)


def feud():
    """Two houses, and what stands between them."""
    ic = Icon()
    for x, c in ((0, "q"), (10, "b")):
        ic.rect("p", x + 1, 8, 4, 6).poly(c, [(x, 8), (x + 2.5, 4), (x + 5, 8)])
    return ic.poly("y", [(9, 1), (5, 8), (8, 8), (6, 14), (11, 6), (8, 6), (10, 1)], cut=True)


def friends():
    ic = Icon()
    for x, c in ((0, "q"), (10, "b")):
        ic.rect("p", x + 1, 9, 4, 6).poly(c, [(x, 9), (x + 2.5, 5), (x + 5, 9)])
    return ic.art("""
    rr.rr
    rrrrr
    .rrr.
    ..r..
    """, 5, 2, cut=True)


def tomb():
    return Icon().ell("s", 7.5, 6, 4.6, 4.6).rect("s", 3, 6, 10, 8).rect("S", 5, 6, 5, 1).rect("S", 5, 8, 5, 1).rect("S", 6, 10, 3, 1).ell("f", 7.5, 14, 6.6, 1.6, cut=True).dot("c", (3, 13), (12, 13))


def statue(someone=True):
    ic = Icon().rect("s", 3, 11, 10, 4).rect("s", 5, 9, 6, 2, lv=5)
    if someone:
        ic.ell("s", 7.5, 6.5, 2.4, 3, cut=True, lv=4).ell("s", 7.5, 2.4, 1.8, 2, cut=True, lv=5)
        return ic.line("s", 10, 5, 13, 2, 1)
    return ic


def gazette():
    return Icon().rect("p", 1, 2, 13, 12).rect("S", 3, 4, 9, 2).rect("S", 3, 8, 4, 4).rect("S", 8, 8, 4, 1).rect("S", 8, 10, 4, 1).rect("S", 8, 12, 3, 1).rect("t", 13, 4, 2, 10, cut=True)


def pin():
    """Somebody whose life one follows."""
    return Icon().line("m", 7, 9, 3, 14, 1).ell("r", 9, 6, 4.6, 4).ell("r", 10.5, 4, 3, 2.6, cut=True, lv=3)


def ladder(ic=None):
    ic = ic or Icon()
    for x in (4, 10):
        ic.rect("w", x, 0, 2, 16)
    for y in (2, 6, 10, 13):
        ic.rect("w", 5, y, 6, 1, lv=4)
    return ic


def bun():
    return Icon().ell("t", 7.5, 9, 6, 4.4).ell("t", 7.5, 7, 4.6, 3, cut=True, lv=4).dot("p", (5, 6), (8, 5), (10, 7), (6, 8))


def cloud():
    return Icon().ell("n", 5, 8, 4, 3.4).ell("n", 10, 7, 4.4, 4.2).rect("n", 3, 9, 11, 3).dot("a", (4, 14), (8, 13), (12, 14), (6, 15), (10, 15))


def broom():
    return Icon().line("w", 12, 1, 7, 8, 2).poly("t", [(6, 7), (9, 10), (6, 15), (1, 11)], cut=True).line("T", 5, 7, 9, 11, 1)


def snail():
    return Icon().ell("e", 7, 8, 5, 4.6).ring("t", 7, 8, 3, 1).rect("p", 2, 12, 12, 2, cut=True).rect("p", 12, 8, 2, 5).dot("k", (13, 8))


def spark():
    return Icon().poly("y", [(9, 0), (3, 9), (7, 9), (5, 15), (13, 6), (9, 6), (11, 0)])


def horn():
    return Icon().poly("g", [(2, 6), (10, 1), (10, 13), (2, 9)]).rect("G", 1, 6, 2, 4, cut=True).rect("y", 12, 3, 2, 1).rect("y", 13, 7, 2, 1).rect("y", 12, 11, 2, 1)


def thistle():
    return Icon().ell("v", 7.5, 4, 3.4, 3).ell("f", 7.5, 7, 3, 2.4, cut=True).rect("F", 7, 9, 2, 6).poly("f", [(7, 13), (1, 9), (4, 14)]).poly("f", [(9, 13), (14, 9), (12, 14)])


def all_icons():
    r, sv, b, u = goods.resources(), goods.services(), works.buildings(), works.units()
    v = verbs.verbs()
    nature = {
        "cheerful": v["happy"], "gloomy": cloud(), "stubborn": life.goat(), "nosy": v["eye"], "dreamy": v["star"], "thrifty": r["gold"], "proud": v["crown"],
        "gentle": sv["beauty"], "prickly": thistle(), "curious": v["search"], "shy": snail(), "loud": horn(), "patient": life.clock(), "reckless": spark(),
        "tidy": broom(), "hungry": bun(),
    }
    fame = {
        "hundredth_tool": works.anvil_hammer(), "twice_wounded": v["armor"], "found_the_ruins": v["explore"], "eldest": life.clock(), "foundling": life.basket(),
        "last_stone": ideas.pyramid(), "fed_the_town": bun(), "sickbed_saint": sv["health"], "full_house": family(), "lone_survivor": v["defend"],
        "camp_breaker": Icon().art(parts.FLAME), "first_scholar": Icon().art(parts.BOOK, 2, 3), "long_road": u["caravan"], "voice_of_faith": sv["faith"],
        "life_of_the_feast": life.note(), "peacemaker": ideas.handshake(),
    }
    dilemma = {"two_fences": ladder(), "across_the_fence": ideas.ring_box(), "empty_plinth": statue(False), "longest_memory": life.clock()}
    return {"nature": nature, "fame": fame, "dilemma": dilemma, "": {"heart": heart(), "folk": folk(), "family": family(), "feud": feud(), "friends": friends(), "tomb": tomb(), "statue": statue(),
                                     "gazette": gazette(), "pin": pin()}}
