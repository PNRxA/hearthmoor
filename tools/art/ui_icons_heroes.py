"""Icons for heroes: their crafts and callings, what they know, pack and find, and where they go."""

import ui_icons_folk as folk
import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_life as life
import ui_icons_verbs as verbs
import ui_icons_wild as wild
import ui_icons_works as works
from ui_kit import Icon


def star(m="g", x=1, y=1):
    return Icon().art("""
    ......a......
    ......a......
    .....aaa.....
    .....a+a.....
    aaaaaa+aaaaaa
    .aaa++++aaaa.
    ..aaa+++aaa..
    ...aaaaaaa...
    ...aaaaaaa...
    ..aaaa.aaaa..
    ..aaa...aaa..
    .aa.......aa.
    """, x, y, swap={"a": m})


def heroes():
    """A cloak, a staff and a star to go by."""
    return (Icon().line("w", 13, 3, 13, 15, 2).ell("h", 6.5, 5, 2.6, 2.8).poly("r", [(4, 7), (9, 7), (12, 15), (1, 15)], cut=True)
            .poly("d", [(2, 5), (6, 0), (11, 5)], cut=True).rect("d", 1, 4, 11, 1).rect("g", 6, 8, 2, 2, cut=True).dot("y", (13, 1), (12, 2), (14, 2), (13, 2)).dot("Y", (13, 2)))


def expedition():
    """A pack, a rolled blanket and a pan."""
    return (Icon().rect("w", 3, 5, 10, 9).rect("d", 3, 5, 10, 4, cut=True).rect("g", 7, 8, 2, 2, cut=True).ell("r", 7.5, 3, 6, 1.9, cut=True).dot("g", (3, 3), (12, 3))
            .rect("t", 1, 9, 2, 5, cut=True).ell("m", 13.5, 11.5, 1.8, 2.2, cut=True))


def fist():
    return Icon().rect("h", 3, 4, 9, 7).rect("h", 4, 10, 7, 2).rect("H", 2, 8, 6, 2, cut=True).dot("x", (5, 5), (7, 5), (9, 5), (5, 6), (7, 6), (9, 6)).rect("r", 4, 12, 7, 3, cut=True)


def book(m="b", mark=True):
    ic = Icon().poly(m, [(1, 3), (7, 4), (7, 14), (1, 13)]).poly(m, [(14, 3), (8, 4), (8, 14), (14, 13)]).poly("p", [(2, 2), (7, 4), (7, 12), (2, 11)], cut=True).poly("p", [(13, 2), (8, 4), (8, 12), (13, 11)], cut=True)
    for y in (5, 7, 9):
        ic.line("x", 3, y, 5, y + 1).line("x", 12, y, 10, y + 1)
    return ic.rect("r", 9, 11, 1, 4) if mark else ic


def mask():
    return Icon().poly("V", [(1, 4), (14, 4), (13, 10), (9, 9), (7, 9), (2, 10)]).ell("k", 4.5, 6.5, 1.8, 1).ell("k", 10.5, 6.5, 1.8, 1).dot("g", (7, 5), (8, 5)).line("r", 1, 4, 0, 9).line("r", 14, 4, 15, 9)


def captain():
    return Icon().ell("m", 7.5, 7, 5, 5).rect("m", 2, 7, 11, 6).rect("k", 4, 8, 7, 2).rect("k", 7, 8, 1, 5).rect("g", 7, 3, 2, 4, cut=True).ell("r", 8, 2, 4, 1.8, cut=True)


def ranger():
    return Icon().line("d", 4, 1, 10, 5, 2).line("d", 10, 5, 10, 10, 2).line("d", 10, 10, 4, 14, 2).line("n", 4, 2, 4, 14).line("w", 1, 8, 14, 8).poly("m", [(12, 5), (15, 8), (12, 11)], cut=True).dot("r", (1, 7), (1, 9), (2, 7), (2, 9))


def scholar():
    return book("V").ring("g", 5, 6, 3, 1).ring("g", 11, 6, 3, 1).dot("g", (8, 5), (7, 5))


def cross(m="f"):
    return Icon().ell("p", 7.5, 7.5, 6.6, 6.6).rect(m, 6, 3, 4, 10, cut=True).rect(m, 3, 6, 10, 4)


def rogue():
    return Icon().ell("S", 7.5, 7, 6, 6.6).ell("k", 7.5, 8.5, 4, 4).poly("S", [(1, 9), (4, 12), (4, 15), (0, 15)]).poly("S", [(14, 9), (11, 12), (11, 15), (15, 15)]).dot("y", (5, 8), (6, 8), (9, 8), (10, 8)).dot("Y", (6, 8), (10, 8))


def envoy():
    return Icon().rect("p", 3, 2, 9, 11).ell("p", 3.5, 2.5, 1.8, 1.8, cut=True).ell("p", 11.5, 12.5, 1.8, 1.8, cut=True).line("x", 5, 5, 10, 5).line("x", 5, 7, 10, 7).line("x", 5, 9, 8, 9).ell("r", 10, 11, 2.4, 2.4, cut=True).dot("g", (10, 11), (9, 10))


def ropes():
    return Icon().ring("t", 6.5, 9, 5.6, 2).ring("t", 6.5, 9, 3, 1).line("t", 10, 5, 13, 2, 2).line("m", 12, 1, 15, 1).line("m", 15, 1, 15, 4).line("m", 11, 1, 11, 3)


def lantern(m="y"):
    return Icon().ring("m", 7.5, 3, 2.6, 1).rect("M", 4, 4, 8, 2, cut=True).rect("M", 4, 13, 8, 2).rect(m, 5, 6, 6, 7).rect("M", 4, 6, 1, 7).rect("M", 11, 6, 1, 7).poly("Y" if m == "y" else "n", [(7, 12), (7, 8), (8, 7), (9, 9), (9, 12)])


def bottle(m="r"):
    return Icon().rect("w", 6, 1, 4, 2).rect("n", 6, 3, 4, 3).ell("n", 7.5, 10, 5, 4.8).ell(m, 7.5, 11, 4, 3.4, lv=3).dot("n", (5, 8), (5, 9), (6, 7), lv=5)


def wares():
    return Icon().ell("t", 7.5, 10, 6, 5).poly("t", [(4, 6), (3, 2), (7, 4), (11, 2), (11, 6)], cut=True).rect("r", 4, 5, 8, 2, cut=True).ell("g", 11.5, 12.5, 2.2, 2.2, cut=True)


def blankets():
    return Icon().rect("r", 1, 9, 12, 3).rect("b", 1, 12, 12, 3, cut=True).rect("p", 3, 9, 1, 3).rect("p", 9, 9, 1, 3).rect("g", 3, 12, 1, 3).rect("g", 9, 12, 1, 3).ell("p", 9, 6, 3, 2.4, cut=True).ring("p", 12, 6, 2, 1).dot("n", (8, 1), (9, 2), (8, 3), (10, 1), lv=5)


def cloak(m="F"):
    return Icon().poly(m, [(5, 2), (10, 2), (14, 14), (1, 14)]).line(m, 4, 5, 3, 13, lv=1).line(m, 8, 5, 8, 13, lv=1).rect("g", 6, 2, 3, 2, cut=True)


def pendant(m="a"):
    return Icon().line("g", 2, 1, 7, 9).line("g", 13, 1, 8, 9).ell("g", 7.5, 11, 3.6, 3.6, cut=True).ell(m, 7.5, 11, 2, 2, cut=True)


def sword():
    return Icon().line("m", 13, 1, 6, 8, 2).line("n", 13, 1, 6, 8, lv=5).line("g", 3, 7, 8, 12, 2, cut=True).line("w", 4, 11, 2, 13, 2).ell("g", 1.5, 14, 1.2, 1.2)


def thumb():
    return Icon().poly("p", [(1, 3), (14, 1), (14, 13), (1, 15)]).line("a", 3, 11, 7, 8).line("a", 7, 8, 13, 9).ell("H", 7.5, 7, 2.8, 4, cut=True).ring("x", 7.5, 6, 1.9, 1).dot("H", (7, 6), (8, 6))


def moth_cloak():
    ic = cloak("V")
    for x, y in ((5, 6), (9, 9), (4, 11), (11, 13), (8, 5)):
        ic.dot("p", (x - 1, y - 1), (x + 1, y - 1), (x, y))
    return ic


def bell():
    return Icon().rect("g", 7, 0, 2, 2).ell("g", 7.5, 6, 4, 4.4).rect("g", 4, 6, 8, 5).rect("g", 2, 11, 12, 2, cut=True).line("G", 9, 4, 7, 8).line("G", 7, 8, 9, 11)


def ladle():
    return Icon().line("w", 13, 1, 7, 9, 2).ell("w", 5, 11, 4.4, 3, cut=True).ell("d", 5, 10, 3, 1.4).dot("y", (4, 10), (5, 10), (2, 5), (4, 3), (6, 5))


def nine_key():
    return Icon().ring("g", 5, 5, 4.4, 2).line("g", 8, 8, 14, 14, 2).line("g", 12, 12, 14, 10, 2, cut=True).line("g", 10, 10, 12, 8, 2).dot("r", (5, 5), (4, 5), (5, 4))


def button():
    return Icon().ell("d", 7.5, 7.5, 6.6, 6.6).ring("w", 7.5, 7.5, 6.6, 1).dot("k", (6, 6), (9, 6), (6, 9), (9, 9), (5, 6), (10, 6), (5, 9), (10, 9)).line("p", 6, 6, 9, 9)


def dial():
    return Icon().ell("g", 7.5, 8, 6.4, 6.4).ell("p", 7.5, 8, 4.8, 4.8, cut=True).poly("r", [(7, 8), (11, 4), (9, 9)]).poly("V", [(8, 8), (4, 12), (6, 7)]).rect("g", 6, 0, 3, 2)


def rain_coat():
    ic = cloak("b").line("k", 7, 5, 7, 13)
    return ic.dot("n", (1, 3), (1, 4), (13, 3), (13, 4), (3, 0), (3, 1), (12, 6), (5, 9), (5, 10), (10, 11), (10, 12), lv=5)


def tin_crown():
    return Icon().poly("m", [(1, 12), (1, 4), (4, 8), (7, 2), (8, 2), (11, 8), (14, 4), (14, 12)]).rect("M", 1, 12, 14, 2, cut=True).dot("r", (7, 9), (8, 9)).dot("k", (4, 10), (11, 10))


def needle():
    return Icon().line("n", 13, 1, 3, 13, lv=5).line("n", 13, 2, 4, 13, lv=3).dot("k", (12, 3)).line("a", 14, 1, 15, 6).line("a", 15, 6, 10, 9).dot("n", (3, 3), (2, 4), (4, 4), (3, 5), (11, 13), (10, 14), (12, 14), (11, 15), lv=5)


def whistle():
    return Icon().rect("p", 1, 5, 9, 4).ell("p", 10.5, 9, 4, 4, cut=True).ell("k", 10.5, 9, 1.4, 1.4).rect("k", 4, 5, 2, 2).ring("r", 14, 4, 1.8, 1).line("a", 1, 12, 4, 13).line("a", 4, 13, 7, 12)


def glove():
    return Icon().rect("d", 4, 6, 8, 6).rect("d", 4, 2, 2, 5).rect("d", 7, 1, 2, 6).rect("d", 10, 2, 2, 5).line("d", 3, 9, 1, 6, 2).rect("w", 3, 12, 10, 3, cut=True).dot("i", (6, 8), (9, 10), (10, 7))


def dice():
    return Icon().rect("p", 1, 6, 8, 8).rect("B", 8, 2, 7, 7, cut=True).dot("k", (3, 8), (6, 11), (3, 11), (6, 8), (5, 10), (10, 4), (12, 6), (13, 7), (10, 7), (13, 4)).dot("a", (9, 13), (10, 14), (12, 12))


def long_horn():
    return Icon().poly("p", [(1, 3), (5, 1), (10, 6), (13, 12), (9, 14), (6, 9)]).ell("d", 11, 13, 3, 1.8, cut=True).rect("g", 1, 1, 3, 3, cut=True).line("g", 7, 5, 5, 8)


def sleeping_mask():
    return Icon().ell("p", 7.5, 7, 5.6, 6.8).line("k", 4, 6, 6, 7).line("k", 9, 7, 11, 6).rect("k", 7, 10, 2, 1).line("C", 7, 7, 7, 9).dot("n", (13, 1), (14, 1), (14, 2), (13, 3), (14, 3), lv=5)


def boots():
    return Icon().rect("d", 2, 2, 4, 9).rect("d", 2, 10, 7, 3).rect("w", 1, 13, 8, 2).rect("w", 8, 1, 4, 9, cut=True).rect("w", 8, 9, 7, 3).rect("d", 8, 12, 7, 2, cut=True).rect("t", 2, 2, 4, 1).rect("t", 8, 1, 4, 1).dot("g", (4, 6), (10, 5))


def jar():
    return Icon().rect("w", 5, 0, 6, 2).rect("B", 3, 3, 10, 12).ell("V", 7.5, 9, 4, 5).dot("Y", (7, 9), (8, 9), (7, 8), (7, 10), (6, 9), (9, 9), (7, 6), (7, 12), (4, 9), (11, 9)).dot("n", (4, 4), (4, 5), lv=5)


def ember():
    return Icon().ell("S", 3.5, 12, 3, 2.6).ell("S", 12, 12, 3, 2.6).ell("S", 7.5, 13.5, 3, 2, cut=True).add(wild.flame(7.5, 0.72), 0, 1)


def hall():
    return Icon().rect("s", 1, 6, 4, 9).rect("s", 10, 3, 5, 12).rect("s", 5, 11, 5, 4).rect("k", 6, 12, 3, 3).rect("k", 12, 6, 1, 3).poly("q", [(9, 4), (15, 0), (15, 4)], cut=True).dot("l", (2, 5), (5, 10), (3, 5), (1, 12))


def cave():
    return Icon().ell("e", 7.5, 12, 7.4, 9).ell("k", 7.5, 13, 4.4, 6).dot("y", (6, 11), (9, 11)).poly("E", [(5, 8), (6, 11), (7, 7)]).poly("E", [(9, 7), (9, 10), (10, 8)]).dot("l", (3, 5), (4, 4), (10, 3))


def wreck():
    return wild.waves(Icon().poly("w", [(0, 6), (3, 8), (13, 9), (15, 5), (12, 14), (3, 14)]).line("d", 7, 9, 10, 0, 2).line("w", 6, 3, 13, 5).poly("p", [(7, 4), (12, 5), (9, 8)], cut=True).rect("k", 5, 10, 2, 2), 12)


def shrine():
    return Icon().ell("l", 7.5, 15, 8, 4).rect("s", 4, 5, 2, 7).rect("s", 10, 5, 2, 7).poly("q", [(1, 5), (7, 1), (8, 1), (14, 5)], cut=True).rect("y", 7, 8, 2, 4).dot("Y", (7, 9), (8, 9)).rect("p", 6, 12, 4, 1).rect("p", 5, 13, 6, 1)


def tower():
    return Icon().rect("s", 5, 4, 6, 11).rect("S", 4, 2, 2, 3).rect("S", 7, 2, 2, 3).rect("s", 10, 3, 2, 2).rect("y", 7, 6, 2, 2).rect("k", 7, 12, 2, 3).line("k", 9, 8, 10, 11).dot("l", (5, 12), (5, 11), (6, 13), (3, 14), (12, 14))


def barrow():
    return Icon().ell("l", 7.5, 14, 7.6, 9).rect("s", 4, 8, 2, 7, cut=True).rect("s", 10, 8, 2, 7, cut=True).rect("s", 3, 6, 10, 2, cut=True).rect("k", 6, 9, 4, 6).dot("f", (4, 13), (2, 11), (12, 11))


def isles():
    return wild.waves(Icon().ell("g", 11, 5, 3.2, 3.2, lv=4).ell("z", 5, 11, 4.4, 2).line("w", 5, 10, 6, 4).ell("f", 4, 4, 2.6, 1.3).ell("f", 8, 4, 2.4, 1.3), 11)


def long_road():
    return Icon().ell("l", 7.5, 13, 8, 7).poly("e", [(7, 6), (8, 6), (10, 9), (7, 11), (13, 15), (3, 15), (4, 11), (8, 9)]).rect("w", 11, 2, 2, 8).rect("w", 9, 3, 6, 2, cut=True)


def scrap():
    return Icon().poly("p", [(1, 2), (6, 3), (9, 1), (14, 3), (12, 7), (14, 13), (8, 12), (4, 14), (2, 9)]).line("r", 4, 11, 7, 8).line("r", 7, 8, 9, 9).line("r", 9, 9, 11, 5).dot("k", (4, 5), (5, 6), (4, 7), (6, 5))


def odds():
    return dice()


def add_on(base, mark, scale=None):
    return base.add(mark, 0, 0, cut=True)


def all_icons():
    boot = boots()
    return {
        "": {"heroes": heroes(), "expedition": expedition(), "relic": jar(), "map_piece": scrap(), "odds": odds(), "captain_star": star()},
        "craft": {"might": fist(), "lore": book(), "wilds": wild.leaf(), "guile": mask(), "heart": wild.heart()},
        "calling": {"captain": captain(), "ranger": ranger(), "scholar": scholar(), "healer": cross(), "rogue": rogue(), "envoy": envoy()},
        "knack": {
            "hold_the_line": verbs.shield(), "quick_march": boot, "first_through": sword(), "old_soldier": captain(),
            "reads_the_ground": wild.prints(), "short_cuts": long_road(), "night_eyes": wild.eye(), "cold_camp": ideas.campfire(),
            "old_alphabets": ideas.quill(), "margin_notes": book("r"), "knows_the_worth": ideas.hole_coin(), "thinks_aloud": verbs.bubble(),
            "clean_bandages": cross(), "kitchen_garden": ideas.sprout(), "still_awake": lantern(), "field_hospital": bottle(),
            "soft_boots": boot, "deep_pockets": wares(), "back_door": verbs.key(), "knows_a_fence": mask(),
            "easy_manner": wild.heart("c"), "knows_the_innkeeper": ideas.hops(), "letters_of_passage": verbs.envelope(), "open_doors": nine_key(),
            "thick_skin": verbs.breastplate(), "quick_study": ideas.owl(), "every_trade": ideas.trowel(), "song_of_their_own": folk.horn(),
        },
        "kit": {"ropes": ropes(), "lamps": lantern(), "remedies": bottle(), "wares": wares(), "blankets": blankets()},
        "slot": {"hand": fist(), "worn": cloak(), "charm": pendant()},
        "relic": {
            "low_tide_lantern": lantern("a"), "borrowed_sword": sword(), "mapmakers_thumb": thumb(), "moth_cloak": moth_cloak(), "tongueless_bell": bell(),
            "saints_ladle": ladle(), "ninth_key": nine_key(), "giants_button": button(), "widows_compass": dial(), "coat_of_old_rain": rain_coat(),
            "book_of_margins": book("r"), "tin_crown": tin_crown(), "frost_needle": needle(), "whale_whistle": whistle(), "smiths_glove": glove(),
            "drowned_dice": dice(), "shepherds_horn": long_horn(), "sleeping_mask": sleeping_mask(), "long_road_boots": boot, "star_in_a_jar": jar(),
            "first_ember": ember(),
        },
        "quest": {
            "fallen_hall": hall(), "deep_cave": cave(), "wreck": wreck(), "hill_shrine": shrine(), "old_tower": tower(), "barrow": barrow(),
            "far_isles": isles(), "long_road": long_road(), "first_fire": ember(),
        },
        "deed": {"the_first_hearth": ember()},
    }
