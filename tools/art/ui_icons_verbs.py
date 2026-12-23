"""Icons for orders, status and small controls: everything that is not a content id."""

import ui_icons_goods as goods
import ui_icons_ideas as ideas
import ui_icons_works as works
import ui_parts as parts
from ui_kit import Icon


def face(mood, m="g"):
    ic = Icon().ell(m, 7.5, 7.5, 6.6)
    eyes = {"happy": [(4, 6), (5, 5), (6, 6), (9, 6), (10, 5), (11, 6)], "neutral": [(5, 5), (5, 6), (10, 5), (10, 6)],
            "unhappy": [(5, 6), (5, 7), (10, 6), (10, 7)], "angry": [(4, 4), (5, 5), (6, 6), (9, 6), (10, 5), (11, 4), (5, 7), (10, 7), (5, 6), (10, 6)]}[mood]
    mouth = {"happy": "k......k\nkkkkkkkk\n.krrrrk.\n..kkkk..", "neutral": "\n.kkkkkk.", "unhappy": ".\n..kkkk..\n.k....k.",
             "angry": "..kkkk..\n.knnnnk.\n.kkkkkk."}[mood]
    ic.dot("k", *eyes)
    y = {"happy": 8, "neutral": 10, "unhappy": 10, "angry": 9}[mood]
    ic.art("\n".join(r.replace(" ", ".") for r in mouth.split("\n") if r), 4, y)
    if mood == "unhappy":
        ic.dot("a", (11, 9), (11, 8))
    return ic


def glyph(art, m, cut=False):
    return Icon().art(art, swap={"#": m})


CHECK = """
...........##
..........###
.........####
........####.
##.....####..
###...####...
####.####....
.#######.....
..#####......
...###.......
....#........
"""
CROSS = """
##.......##
###.....###
####...####
.####.####.
..#######..
...#####...
..#######..
.####.####.
####...####
###.....###
##.......##
"""
ARROW_UP = """
.....##.....
....####....
...######...
..########..
.##########.
############
....####....
....####....
....####....
....####....
....####....
....####....
"""
PLAY = """
##........
####......
######....
########..
##########
##########
########..
######....
####......
##........
"""
FAST = """
#.....#......
##....##.....
###...###....
####..####...
#####.#####..
######.######
######.######
#####.#####..
####..####...
###...###....
##....##.....
#.....#......
"""
SLOW = """
##.#.......
##.##......
##.###.....
##.####....
##.#####...
##.#####...
##.####....
##.###.....
##.##......
##.#.......
"""
FASTER = """
#...#...#....
##..##..##...
###.###.###..
####.###.###.
####.###.####
####.###.####
####.###.###.
###.###.###..
##..##..##...
#...#...#....
"""


def turn(art):
    """Rotates ascii art a quarter turn clockwise."""
    rows = [r.strip() for r in art.split("\n") if r.strip()]
    w = max(map(len, rows))
    rows = [r.ljust(w, ".") for r in rows]
    return "\n".join("".join(rows[len(rows) - 1 - y][x] for y in range(len(rows))) for x in range(w))


def badge(m, art, ink="n"):
    return Icon().ell(m, 7.5, 7.5, 6.6).art(art, swap={"#": ink})


INFO = "##\n##\n..\n##\n##\n##\n##\n##"
BANG = "##\n##\n##\n##\n##\n..\n##\n##"
QUESTION = ".####.\n##..##\n....##\n...##.\n..##..\n......\n..##.."


def triangle(m):
    return Icon().art("""
    ......##......
    .....####.....
    .....####.....
    ....######....
    ....##kk##....
    ...###kk###...
    ...###kk###...
    ..####kk####..
    ..####kk####..
    .############.
    .#####kk#####.
    ##############
    ##############
    """, swap={"#": m})


def magnifier(mark=None):
    ic = Icon().line("w", 9, 9, 13, 13, 3).ell("g", 6, 6, 5.2, cut=True).ell("B", 6, 6, 3.6)
    ic.dot("n", (4, 4), (5, 3), (4, 5))
    if mark:
        ic.rect("k", 4, 6, 5, 1)
        if mark == "+":
            ic.rect("k", 6, 4, 1, 5)
    return ic


def bubble(m="n"):
    return Icon().art("""
    .############.
    ##############
    ##############
    ##kk##kk##kk##
    ##kk##kk##kk##
    ##############
    ##############
    .############.
    ...####.......
    ...###........
    ...#..........
    """, swap={"#": m})


def hourglass():
    return Icon().art("""
    wwwwwwwwwww
    .BBBBBBBBB.
    .BBBBBBBBB.
    .BgggggggB.
    ..BgggggB..
    ...BgggB...
    ....BgB....
    ....BgB....
    ...BBgBB...
    ..BBBgBBB..
    .BBBgggBBB.
    .BgggggggB.
    wwwwwwwwwww
    """)


def raised_flag(m="r"):
    return Icon().rect("w", 2, 1, 2, 14).art("""
    ccc.........
    ccccccc..cc.
    cccccccccccc
    cccccccccccc
    cccccccccccc
    ccccccccccc.
    ..cccccc....
    """, 4, 2, swap={"c": m}).erase((15, 3), (15, 4), (15, 5), (15, 6), (15, 7)).art("ggg\nggg", 1, 1).rect("e", 1, 14, 6, 1)


def boot(wing=False):
    ic = Icon().art("""
    ...wwwwww....
    ...wwwwww....
    ...dddddd....
    ....wwwww....
    ....wwwww....
    ....wwwww....
    ....wwwww....
    ....wwwwwww..
    ....wwwwwwwww
    ....wwwwwwwww
    ....kkkkkkkkk
    """, 1, 3)
    if wing:
        ic.art("""
        nn......
        .nnnn...
        nnnnnn..
        ..nnnnn.
        .nnnnnn.
        ....nnn.
        """, 1, 6, cut=True)
    return ic


def skull():
    return Icon().art("""
    ...nnnnnn...
    ..nnnnnnnn..
    .nnnnnnnnnn.
    .nnnnnnnnnn.
    .nkkknnkkkn.
    .nkkknnkkkn.
    .nkkknnkkkn.
    .nnnnkknnnn.
    ..nnnnnnnn..
    ..nnnnnnnn..
    ..nknkknkn..
    ..nnnnnnnn..
    """)


def people(n):
    small = """
    ..HHH..
    .HHHHH.
    .hhhhh.
    .hhhhh.
    ..hhh..
    .ccccc.
    ccccccc
    ccccccc
    """
    ic = Icon()
    if n == 3:
        ic.art(small, 1, 1, swap={"H": "d", "c": "f"}).art(small, 8, 1, swap={"H": "o", "c": "r"})
        return ic.art(small, 4, 6, swap={"H": "w", "c": "b"}, cut=True).rect("b", 4, 14, 7, 1)
    ic.art(small, 7, 2, swap={"H": "o", "c": "r"}).rect("r", 7, 10, 7, 3)
    return ic.art(small, 2, 5, swap={"H": "d", "c": "b"}, cut=True).rect("b", 2, 13, 7, 2)


def shield(m="b", mark="g"):
    return Icon().art("""
    mmmmmmmmmmmm
    mccccccccccm
    mccccccccccm
    mccccccccccm
    mccccccccccm
    mccccccccccm
    mccccccccccm
    mccccccccccm
    .mccccccccm.
    ..mccccccm..
    ...mccccm...
    ....mmmm....
    """, swap={"c": m})


def dove():
    return Icon().art("""
    .......nn.....
    ......nnn.....
    .....nnnn.....
    ....nnnnn..nn.
    n...nnnnn.nnkn
    nn..nnnnnnnnng
    nnn.nnnnnnnnn.
    .nnnnnnnnnnn..
    ..nnnnnnnnn...
    ....nnnnn.....
    ......ff......
    ....fffff.....
    .....f.ff.....
    """)


def verbs():
    b, u, t, s = works.buildings(), works.units(), ideas.techs(), goods.services()
    v = {}
    # Realm
    v["population"] = people(3)
    v["housing"] = b["house"]
    v["workers"] = Icon().art("""
    ....gggg....
    ..gggggggg..
    .gggggggggg.
    gggggggggggg
    ...hhhhhh...
    ...hkhhkh...
    ...hhhhhh...
    ....hhhh....
    ..bbbwwbbb..
    .bbbbwwbbbb.
    bbbbbwwbbbbb
    bbbbbwwbbbbb
    """, swap={"g": "t"})
    v["builders"] = Icon().art(parts.HAMMER, 1, 1).art("qqqqqqq\nqqqqqqq\nqqqqqqq", 7, 11, cut=True)
    v["happiness"] = v["happy"] = face("happy")
    v["neutral"], v["unhappy"], v["angry"] = face("neutral", "t"), face("unhappy", "o"), face("angry", "r")
    v["health"] = s["health"]
    v["knowledge"] = ideas.lamp()
    v["culture"] = s["leisure"]
    v["score"] = laurel()
    v["land"] = folded_map()
    v["wealth"] = goods.chest(True)
    v["might"] = b["armory"]
    v["wonders"] = ideas.pyramid()
    v["upkeep"] = Icon().ell("g", 5.5, 5.5, 4.8).ell("G", 5.5, 5.5, 3).art(ARROW_DOWN_SMALL, 7, 6, swap={"#": "r"}, cut=True)
    v["storage"] = b["storehouse"]
    v["protected"] = shield("b").art("""
    .....nn
    ....nnn
    nn.nnn.
    nnnnn..
    .nnn...
    ..n....
    """, 5, 5)
    v["fertility"] = t["agriculture"]
    v["growth"] = Icon().art("""
    ..HHHH..
    .HHHHHH.
    .hhhhhh.
    .hhhhhh.
    ..hhhh..
    .bbbbbb.
    bbbbbbbb
    bbbbbbbb
    bbbbbbbb
    """, 1, 5, swap={"H": "d"}).art("""
    ..##..
    ..##..
    ######
    ######
    ..##..
    ..##..
    """, 9, 1, swap={"#": "f"}, cut=True)
    # Rulers and people
    v["crown"] = ideas.ages()["crown"]
    v["human"] = parts.person("b").art("g.g.g\nggggg", 5, 1, cut=True)
    v["steward"] = key()
    v["ai"] = Icon().art("""
    ......gg......
    ......MM......
    ..MMMMMMMMMM..
    .MMMMMMMMMMMM.
    .MMaaMMMMaaMM.
    gMMaaMMMMaaMMg
    gMMMMMMMMMMMMg
    .MMMMMMMMMMMM.
    .MMkMkMkMkMMM.
    ..MMMMMMMMMM..
    ....MMMMMM....
    ..MMMMMMMMMM..
    """, swap={"M": "m"}).dot("a", (4, 6), (10, 6), lv=5)
    v["fallen"] = skull()
    v["host"] = b["town_center"]
    v["co_rule"] = people(2)
    v["players"] = people(3)
    # Diplomacy
    v["war"] = ideas.crossed_swords()
    v["peace"] = dove()
    v["alliance"] = ideas.handshake()
    v["pact"] = ideas.scroll_sealed()
    v["trade"] = s["trade"]
    v["gift"] = Icon().art("""
    ..ggg..ggg..
    ..g..gg..g..
    ...gggggg...
    rrrrrggrrrrr
    rrrrrggrrrrr
    """, 2, 1).art("""
    rrrrggrrrr
    rrrrggrrrr
    rrrrggrrrr
    gggggggggg
    rrrrggrrrr
    rrrrggrrrr
    """, 3, 7, cut=True)
    v["offer"] = envelope()
    v["opinion"] = Icon().art(parts.HEART)
    # Windows
    v["chat"] = bubble()
    v["settings"] = parts.gear(Icon(), "m", 7.5, 7.5, 6.8, hole=2.2)
    v["menu"] = Icon().rect("p", 2, 2, 12, 3).rect("p", 2, 7, 12, 3).rect("p", 2, 12, 12, 3)
    v["research"] = t["writing"]
    v["diplomacy"] = Icon().line("w", 3, 1, 3, 14).line("w", 12, 1, 12, 14).art("bbbbb\nbbbbb\nbbgbb\nbbbbb\nbb.bb\nb...b", 4, 2).art(
        "rrrrr\nrrrrr\nrrgrr\nrrrrr\nrr.rr\nr...r", 7, 6, cut=True)
    v["policy"] = Icon().art(parts.SCROLL, 2, 1)
    v["build"] = Icon().art(parts.HAMMER, 1, 1, cut=True)
    v["market"] = b["market"]
    v["objectives"] = Icon().art("""
    pppppppppppp
    pppppppppppp
    pgppxxxxxxpp
    pppppppppppp
    pgppxxxxxxpp
    pppppppppppp
    pgppxxxxpppp
    pppppppppppp
    pgppxxxxxxpp
    pppppppppppp
    pppppppppppp
    """, 2, 3).rect("w", 5, 1, 6, 3, cut=True).dot("g", (7, 2), (8, 2)).art("...f\nf.f.\n.f..", 3, 5)
    v["festival"] = Icon().line("w", 1, 3, 14, 3).art("rrr\nrrr\n.r.", 1, 4).art("ggg\nggg\n.g.", 6, 4, swap={"g": "g"}).art("bbb\nbbb\n.b.", 11, 4).art("""
    .oooo.
    oooooo
    oyyyyo
    oyyyyo
    oooooo
    .oooo.
    """, 5, 9, cut=True).dot("f", (2, 10), (12, 12)).dot("r", (12, 9), (3, 13)).dot("v", (13, 14), (1, 12))
    v["dilemma"] = Icon().art(parts.SCROLL, 2, 1, swap={"x": "p"}).art(QUESTION, 5, 4, swap={"#": "r"})
    v["town"] = b["town_center"]
    v["star"] = Icon().art(parts.STAR)
    v["save"] = Icon().art(parts.BOOK, 1, 2, swap={"r": "b"}).art("rr\nrr\nrr\nrr\nrr\nrr\nr.", 9, 1, cut=True)
    v["trash"] = Icon().art("""
    ....MMMM....
    MMMMMMMMMMMM
    MMMMMMMMMMMM
    """, 2, 1).art("""
    MMMMMMMMMM
    MM-MMM-MMM
    MM-MMM-MMM
    MM-MMM-MMM
    MM-MMM-MMM
    MM-MMM-MMM
    MM-MMM-MMM
    MMMMMMMMMM
    .MMMMMMMM.
    """, 3, 5, cut=True)
    page = "ppppppppp\nppppppppp\npxxxxxxpp\nppppppppp\npxxxxxppp\nppppppppp\npxxxxxxpp\nppppppppp\npxxxxpppp\nppppppppp"
    v["copy"] = Icon().art(page, 5, 1).art(page, 1, 5, cut=True)
    v["search"], v["zoom_in"], v["zoom_out"] = magnifier(), magnifier("+"), magnifier("-")
    v["info"] = badge("b", INFO)
    v["warning"] = triangle("g")
    v["danger"] = Icon().art("""
    ....rrrrrr....
    ...rrrrrrrr...
    ..rrrrrrrrrr..
    .rrrrrrrrrrrr.
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    rrrrrrrrrrrrrr
    .rrrrrrrrrrrr.
    ..rrrrrrrrrr..
    ...rrrrrrrr...
    ....rrrrrr....
    """).art(BANG, swap={"#": "n"})
    v["good"] = badge("f", "......##\n.....##.\n##..##..\n.####...\n..##....")
    v["epic"] = Icon().ell("v", 7.5, 7.5, 6.6).art("...#...\n...#...\n..###..\n#######\n..###..\n.##.##.\n.#...#.", swap={"#": "y"})
    v["help"] = badge("b", QUESTION)
    v["unknown"] = badge("S", QUESTION)
    v["exit"] = Icon().art("""
    wwwwwwww
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wkkkkkkw
    wwwwwwww
    """, 1, 2)
    parts.arrow(v["exit"], "g", 5, 7, 14, 7, head=3, cut=True)
    speaker = """
    ....gg
    ...ggg
    gggggg
    gggggg
    gggggg
    gggggg
    ...ggg
    ....gg
    """
    v["sound"] = Icon().art(speaker, 1, 4).art("..n..\nn..n.\n.n..n\n.n..n\n.n..n\n.n..n\nn..n.\n..n..", 9, 4)
    v["mute"] = Icon().art(speaker, 1, 4, swap={"g": "s"}).art("#...#\n##.##\n.###.\n##.##\n#...#", 9, 6, swap={"#": "r"})
    v["music"] = Icon().art("""
    ....vvvvvvvv
    ....vvvvvvvv
    ....vv....vv
    ....vv....vv
    ....vv....vv
    ....vv....vv
    ....vv....vv
    .vvvvv.vvvvv
    vvvvvvvvvvvv
    vvvvv.vvvvv.
    .vvv...vvv..
    """)
    # Time
    v["pause"] = Icon().rect("p", 3, 2, 4, 12).rect("p", 9, 2, 4, 12)
    v["slow"] = glyph(SLOW, "a")
    v["play"], v["fast"], v["faster"] = glyph(PLAY, "f"), glyph(FAST, "g"), glyph(FASTER, "o")
    v["time"] = hourglass()
    # Building tools
    v["road"] = Icon().rect("f", 1, 2, 14, 12).rect("f", 2, 1, 12, 14).art("""
    .......sss....
    ......sss.....
    .....ssss.....
    .....sssss....
    ......sssssss.
    ........ssssss
    .....sssssssss
    ..sssssssssss.
    .ssssssssss...
    ssssssssss....
    sssssssssss...
    .sssssssssss..
    ..sssssssssss.
    """, 1, 1).dot("s", (7, 3), (8, 5), (11, 6), (10, 8), (5, 9), (8, 10), (4, 11), (8, 12), (11, 13), (6, 13), lv=2)
    v["bridge"] = Icon().art("""
    w..w..w..w...w
    wwwwwwwwwwwwww
    w..w..w..w...w
    tttttttttttttt
    twttwttwttwttw
    dd..........dd
    dd..........dd
    aaaaaaaaaaaaaa
    aa+aaaa++aaa+a
    aaaaaaaaaaaaaa
    """)
    v["demolish"] = Icon().art("""
    ..ss..........
    sssss..s......
    ssssss.....s..
    ssssssss..ss..
    ssssssssssssss
    """, 1, 10).art(parts.HAMMER, 2, 1, swap={"m": "M", "w": "r"}, cut=True)
    v["wall"] = b["wall"]
    v["repair"] = Icon().art("""
    ........mm...
    .......mmm...
    ......mmm....
    ......mmm..mm
    ......mmmmmmm
    ......mmmmmmm
    .....mmmmmmm.
    ....mmmm.....
    ...mmmm......
    ..mmmm.......
    .mmmm........
    mm.mm........
    mmmm.........
    .mm..........
    """)
    v["priority"] = Icon().art("""
    .....##.....
    ....####....
    ...######...
    ..###..###..
    .###....###.
    .##......##.
    .....##.....
    ....####....
    ...######...
    ..###..###..
    .###....###.
    .##......##.
    """, swap={"#": "g"})
    v["grid"] = Icon().rect("f", 1, 1, 6, 6).rect("l", 8, 1, 7, 6).rect("l", 1, 8, 6, 7).rect("f", 8, 8, 7, 7)
    v["overlay"] = Icon().art("....rrrrrr....\n..rrrrrrrrrr..\nrrrrrrrrrrrrrr\n..rrrrrrrrrr..\n....rrrrrr....", 1, 9).art(
        "....gggggg....\n..gggggggggg..\ngggggggggggggg\n..gggggggggg..\n....gggggg....", 1, 5, cut=True).art(
            "....ffffff....\n..ffffffffff..\nffffffffffffff\n..ffffffffff..\n....ffffff....", 1, 1, cut=True)
    v["rotate"] = Icon().art("""
    ....bbbbb..b.
    ..bbbbbbbbbb.
    .bbb....bbbb.
    .bb....bbbbb.
    bb...........
    bb...........
    bb.........bb
    bb.........bb
    .bb.......bb.
    .bbb.....bbb.
    ..bbbbbbbbb..
    ....bbbbb....
    """, swap={"b": "B"})
    # Orders
    v["move"] = boot()
    v["attack"] = Icon().art(parts.SWORD, cut=True)
    v["stop"] = Icon().art("""
    .....hh.....
    ..hh.hh.hh..
    ..hh.hh.hh..
    ..hh.hh.hhhh
    ..hh.hh.hhhh
    ..hhhhhhhhhh
    h.hhhhhhhhhh
    hhhhhhhhhhhh
    .hhhhhhhhhh.
    ..hhhhhhhhh.
    ..rrrrrrrr..
    ..rrrrrrrr..
    """)
    v["defend"] = shield("b").rect("g", 7, 3, 2, 9).rect("g", 3, 6, 10, 2)
    v["aggressive"] = wolf()
    v["hold"] = anchor_stone()
    v["explore"] = ideas.compass()
    v["found_town"] = Icon().art("""
    ......q.....
    ....qqqqq...
    ..qqqqqqqqq.
    .qqqqqqqqqqq
    ..ppppppppp.
    ..ppppddppp.
    ..ppppddppp.
    """, 1, 8).line("w", 4, 1, 4, 9, cut=True).art("rrrrr.\nrrrrrr\nrrrrrr\n.rrrr.", 5, 1, cut=True)
    v["disband"] = broken_sword()
    v["rally"] = raised_flag()
    v["train"] = works.great_helm("b")
    v["route"] = Icon().ell("r", 3.5, 11.5, 2.4).ell("g", 12, 3.5, 2.4).dot("w", (7, 12), (8, 12), (10, 11), (11, 10), (11, 8), (9, 8), (8, 8), (6, 7), (5, 6),
                                                                      (6, 4), (7, 4), (8, 4))
    # Stats
    v["armor"] = breastplate()
    v["range"] = works.unit_classes(u)["ranged"]
    v["speed"] = boot(True)
    v["vision"] = v["eye"] = Icon().art("""
    ....pppppp....
    ..pppnnnnppp..
    .ppnnbbbbnnpp.
    pnnnbbkkbbnnnp
    nnnnbbkkbbnnnn
    .nnnnbbbbnnnn.
    ..nnnnnnnnnn..
    ....nnnnnn....
    """).dot("n", (6, 7), lv=5)
    v["language"] = Icon().art("""
    ....aaaaaa....
    ..aaaaffaaaa..
    .aafffffaaaaa.
    .afffffaaaffa.
    aafffffaafffff
    aaaffffaaaffff
    aaaaffaaaaffff
    aaaaafaaaaafff
    aaaaaafffaaafa
    aaaaaaffffaaaa
    .aaaaaffffaaa.
    .aaaaaafffaaa.
    ..aaaaaffaaa..
    ....aaaaaa....
    """).dot("a", (4, 3), (5, 3), lv=5)
    # Controls
    v["close"] = glyph(CROSS, "r")
    v["cross"] = glyph(CROSS, "r")
    v["check"] = glyph(CHECK, "f")
    v["lock"] = padlock(True)
    v["unlock"] = padlock(False)
    up = ARROW_UP
    v["arrow_up"], v["arrow_right"] = glyph(up, "g"), glyph(turn(up), "g")
    v["arrow_down"], v["arrow_left"] = glyph(turn(turn(up)), "g"), glyph(turn(turn(turn(up))), "g")
    v["plus"] = glyph("\n".join(["....####...."] * 4 + ["############"] * 4 + ["....####...."] * 4), "f")
    v["minus"] = Icon().rect("r", 2, 6, 12, 4)
    v["edit"] = Icon().art("""
    ...........rr.
    ..........rrrr
    .........mmrrr
    ........ggmmr.
    .......ggGgm..
    ......ggGgg...
    .....ggGgg....
    ....ggGgg.....
    ...ggGgg......
    ..ggGgg.......
    ..zgGg........
    .zzzg.........
    .kzz..........
    """)
    v["home"] = Icon().art(parts.HOUSE).art("ss\nss\nss", 11, 2)
    v["ping"] = Icon().art("""
    ...rrrrr...
    ..rrrrrrr..
    .rrrnnnrrr.
    .rrnnnnnrr.
    .rrnnnnnrr.
    .rrrnnnrrr.
    ..rrrrrrr..
    ..rrrrrrr..
    ...rrrrr...
    ....rrr....
    ....rrr....
    .....r.....
    """)
    return v


ARROW_DOWN_SMALL = """
..###..
..###..
..###..
#######
.#####.
..###..
...#...
"""


def key():
    return Icon().art("""
    ...gggg.......
    ..gggggg......
    .ggg..ggg.....
    .gg....gg.....
    .gg....ggggggg
    .gg....ggggggg
    .ggg..ggg.g.gg
    ..gggggg..g.gg
    ...gggg.......
    """)


def folded_map():
    return Icon().art("""
    pppp......pppp
    pppppppppppppp
    pffpppppppaapp
    pffffpppppaaap
    ppfffppppppaap
    pppppppprprpap
    pppppppprrrppp
    ppfpppppprrppp
    pffppppprrrrpp
    ppfppppppppppp
    pppppppppppppp
    pppp......pppp
    """).line("p", 5, 3, 5, 13, lv=2).line("p", 10, 3, 10, 13, lv=2)


def laurel():
    return Icon().art("""
    ..ff......ff..
    .ff........ff.
    ff..f....f..ff
    f.ff......ff.f
    .fff......fff.
    fff..f..f..fff
    f..ff....ff..f
    .ffff....ffff.
    .ff..f..f..ff.
    ...ffffffff...
    ..fff.rr.fff..
    ......rr......
    """).art("""
    ...g...
    ..ggg..
    ggggggg
    .ggggg.
    .gg.gg.
    """, 5, 3, cut=True)


def envelope():
    return Icon().art("""
    pppppppppppppp
    pxppppppppppxp
    ppxppppppppxpp
    pppxppppppxppp
    ppppxppppxpppp
    pppppxxxxppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    pppppppppppppp
    """).ell("r", 7.5, 9, 2.4, cut=True)


def wolf():
    return Icon().art("""
    S..........S
    SS........SS
    SSS.SSSS.SSS
    SSSSSSSSSSSS
    SSSSSSSSSSSS
    SrrSSSSSSrrS
    SSrrSSSSrrSS
    SSSSssssSSSS
    .SSSssssSSS.
    ..ssnkknss..
    ...ssssss...
    ....ssss....
    """)


def anchor_stone():
    """A planted pike line: hold this ground."""
    return Icon().line("w", 3, 2, 3, 14).line("w", 7, 2, 7, 14).line("w", 12, 2, 12, 14).dot("m", (3, 1), (3, 2), (3, 3), (7, 1), (7, 2), (7, 3), (12, 1), (12, 2), (12, 3)).art(
        "rrrrrrrrrrrr\nrrrrrrrrrrrr\nrrrrrrrrrrrr", 2, 7, cut=True).rect("g", 7, 7, 2, 3).rect("e", 1, 13, 14, 2, cut=True)


def broken_sword():
    return Icon().art(parts.SWORD, 1, 1).erase(*[(x, y) for x in range(16) for y in range(16) if x - y in (3, 4, 5, 2) and 5 < x < 11 or (x, y) in ()]).erase(
        (8, 6), (9, 7), (7, 6), (8, 7), (9, 6), (8, 5), (7, 7), (9, 8))


def breastplate():
    return Icon().art("""
    .mm......mm.
    mmmm....mmmm
    mmmmm..mmmmm
    mmmmmmmmmmmm
    .mm+mmmmmmm.
    .m+mmm-mmmm.
    .m+mmm-mmmm.
    .mmmmm-mmmm.
    ..gggggggg..
    ..mmmmmmmm..
    .mmm.mm.mmm.
    .mm..mm..mm.
    """)


def padlock(shut):
    ic = Icon().art("""
    ...MMMMM...
    ..MMMMMMM..
    ..MM...MM..
    ..MM...MM..
    ..MM...MM..
    ..MM...MM..
    """, 2 if shut else 5, 1)
    return ic.art("""
    ggggggggggg
    ggggggggggg
    ggggkkkgggg
    ggggkkkgggg
    gggggkggggg
    gggggkggggg
    ggggggggggg
    .ggggggggg.
    """, 2 if shut else 1, 7, cut=True)


def all_icons():
    return {"": verbs()}
