"""Icons for resources, the year, taxes, services, land and places."""

import ui_parts as parts
from ui_kit import Icon


def resources():
    o = {}
    o["gold"] = (Icon().ell("g", 5, 12, 3.6, 1.6).ell("g", 5, 10, 3.6, 1.6, cut=True).ell("g", 5, 8, 3.6, 1.6, cut=True)
                 .art("""
                 ..gggg..
                 .gggggg.
                 gg+GGggg
                 g+GggGgg
                 gGGggGgg
                 gGGGGGgg
                 .gggggg.
                 ..gggg..
                 """, 7, 5, cut=True))
    o["food"] = Icon().art("""
    ......ooooo...
    ....oooo+ooo..
    ..ooootooooooo
    .oo+tooootoooo
    ooootootoooooo
    ooooootooooooo
    oooootooooooo.
    .OOOOOOOOOOO..
    ..OOOOOOOOO...
    """)
    o["wood"] = Icon().art("""
    .....ttttt....
    ....ttwwwtt...
    ....twtttwt...
    ....twtdtwt...
    ....twtttwt...
    ....ttwwwtt...
    .....ttttt....
    """, 1, 1).art("""
    .ttttt.
    ttwwwtt
    twtttwt
    twtdtwt
    twtttwt
    ttwwwtt
    .ttttt.
    """, 1, 8, cut=True).art("""
    .ttttt.
    ttwwwtt
    twtttwt
    twtdtwt
    twtttwt
    ttwwwtt
    .ttttt.
    """, 8, 8, cut=True)
    o["stone"] = Icon().art("""
    ....ssss......
    ...ssssss.....
    ..sssssssss...
    ..ssssssssss..
    .sssss-ssssss.
    .ssss-sssssss.
    """, 1, 2).art("""
    ...ssss.
    ..ssssss
    .sssssss
    ssssssss
    ssss-sss
    .ssssss.
    """, 7, 8, cut=True).art("""
    ..sss..
    .sssss.
    ssssss.
    sssssss
    .sssss.
    """, 1, 9, cut=True)
    o["clay"] = Icon().ell("O", 8, 5, 4, 3).ell("O", 4.5, 10, 3.6, 3, cut=True).ell("O", 11, 10, 3.6, 3, cut=True).dot("O", (6, 3), (7, 3), (3, 8), (9, 8), lv=5)
    o["ore"] = Icon().art("""
    .....SSSS....
    ...SSSSSSSS..
    ..SSSSSSSSSS.
    .SSSSSSSSSSSS
    .SSSSSSSSSSSS
    SSSSSSSSSSSSS
    SSSSSSSSSSSSS
    SSSSSSSSSSSS.
    SSSSSSSSSSSS.
    .SSSSSSSSSS..
    ...SSSSSSS...
    """).art("oo\n.oo", 5, 4).art("ooo\noo.", 9, 6).art("ooo\n.oo", 3, 9).art("oo", 9, 11)
    o["fiber"] = Icon().art("""
    .B..B..B..B..
    BBBBBBBBBBBB.
    .t.tB.tB.tB..
    .tt.t.tt.tt..
    ..ttttttttt..
    ...ttttttt...
    ....ttttt....
    ....rrrrr....
    ...ttttttt...
    ..tt-tt-ttt..
    .tt-tt-t-ttt.
    tt.tt.tt.tt.t
    t..t..t..t..t
    """)
    o["planks"] = Icon().art("""
    tttttttttt....
    .tttttttttt...
    ..wwwwwwwwww..
    """, 1, 2).art("""
    tttttttttttt
    twwwwtwwwwwt
    wwwwwwwwwwww
    """, 2, 6, cut=True).art("""
    ttttttttttttt
    twwwwwwwtwwwt
    wwwwwwwwwwwww
    """, 1, 10, cut=True)
    o["bricks"] = Icon().art("""
    qqqqqq
    qqqqqq
    qqqqqq
    """, 5, 2).art("""
    qqqqqq.qqqqqq
    qqqqqq.qqqqqq
    qqqqqq.qqqqqq
    """, 1, 6, cut=True).art("""
    qqq.qqqqqq.qq
    qqq.qqqqqq.qq
    qqq.qqqqqq.qq
    """, 1, 10, cut=True)
    ingot = """
    .mmmmm.
    m+++mmm
    mmmmmmm
    mmmmmmm
    """
    o["metal"] = Icon().art(ingot, 4, 3).art(ingot, 1, 9, cut=True).art(ingot, 8, 9, cut=True)
    o["tools"] = Icon().art("""
    ww...........
    www..........
    .www.........
    ..wwg........
    ...ggm.......
    ....mmm......
    .....mmm.....
    ......mmm....
    .......mmm...
    ........mmm..
    .........mmm.
    ..........mmm
    ...........mm
    """, 1, 2, swap={"w": "r"}).art(parts.HAMMER, 1, 1, cut=True)
    o["cloth"] = Icon().art("""
    ..rrrrrrrrrr
    .rrrrrrrrrrr
    rrrppprrrrrr
    rrprrrprrrrr
    rrprprprrrrr
    rrprppprrrrr
    rrrrrrrrrrrr
    .rrrrrrrrrrr
    """, 1, 2).art("""
    rrrrrrrrrrrr
    rrrrrrrrrrrr
    gggggggggggg
    r.r.r.r.r.r.
    """, 3, 9, cut=True)
    o["ale"] = Icon().art("""
    ..nnn.nnn....
    .nnnnnnnnn...
    nnnnnnnnnnn..
    nnnnnnnnnnmm.
    ogonnogogomm.
    ogogoogogo.mm
    ogogoogogo.mm
    ogogoogogo.mm
    ogogoogogomm.
    ogogoogogomm.
    oooooooooo...
    .oooooooo....
    """)
    o["weapons"] = Icon().art(parts.AXE, 1, 2, flip=True).art(parts.SWORD, cut=True)
    return o


def seasons_and_sky():
    season = {
        "spring": Icon().art("""
        .....ccc.....
        ....ccccc....
        .cc.ccccc.cc.
        cccccccccccc.
        ccccccyccccc.
        .cccyyyyccc..
        ..ccyyyycc...
        .cccyyyyccc..
        ccccccccccccc
        cccccc.cccccc
        .cccc...cccc.
        """),
        "summer": Icon().ell("g", 7.5, 7.5, 3.7).dot("g", (7, 1), (8, 1), (7, 2), (8, 2), (7, 13), (8, 13), (7, 14), (8, 14), (1, 7), (1, 8), (2, 7),
                                                     (2, 8), (13, 7), (13, 8), (14, 7), (14, 8), (3, 3), (12, 3), (3, 12), (12, 12), (2, 2), (13, 2),
                                                     (2, 13), (13, 13)),
        "autumn": Icon().art("""
        ......o......
        .....ooo.....
        .o..ooooo..o.
        .oo.ooooo.oo.
        oooooo-oooooo
        .ooo-o-o-ooo.
        ..ooo---ooo..
        oooooo-oooooo
        .ooo-o-o-ooo.
        ..oooo-oooo..
        .ooo..-..ooo.
        ......d......
        .....d.......
        """, swap={"o": "O"}),
        "winter": Icon().art("""
        ......B......
        ..B..BBB..B..
        ...B..B..B...
        ....B.B.B....
        .B...BBB...B.
        BBBBBBBBBBBBB
        .B...BBB...B.
        ....B.B.B....
        ...B..B..B...
        ..B..BBB..B..
        ......B......
        """, swap={"B": "n"}),
    }
    cloud = """
    .....nnnn.....
    ....nnnnnn....
    ..nnnnnnnnnn..
    .nnnnnnnnnnnn.
    nnnnnnnnnnnnnn
    nnnnnnnnnnnnnn
    .nnnnnnnnnnnn.
    """
    weather = {
        "clear": Icon().ell("B", 7.5, 7.5, 6.6).ell("g", 7.5, 7.5, 3.6).ell("y", 7.5, 7.5, 1.8),
        "cloudy": Icon().ell("s", 10, 6, 3.4, 3).art(cloud, 1, 6, cut=True),
        "rain": Icon().art(cloud, 1, 2, swap={"n": "s"}).art("a...a...a\na...a...a\n..a...a..\n..a...a..", 4, 11),
        "storm": Icon().art(cloud, 1, 1, swap={"n": "S"}).art("""
        ...ggg
        ..ggg.
        .gggg.
        ...gg.
        ..gg..
        ..g...
        """, 5, 9, cut=True),
        "snowfall": Icon().art(cloud, 1, 2).art("n...n...n\n..n...n..\nn...n...n", 4, 11),
        "fog": Icon().art("""
        ...nnnnnnnn...
        ..............
        .nnnnnnn.nnnnn
        ..............
        nnnn.nnnnnnnn.
        ..............
        ..nnnnnnn.nnn.
        ..............
        .nnnnn.nnnn...
        """),
    }
    return {"season": season, "weather": weather}


def taxes():
    def stack(n):
        ic = Icon()
        for i in range(n):
            ic.ell("g", 7.5, 13 - 2 * i, 4.6, 1.7, cut=True)
        return ic
    # An empty purse; one coin; three; five; a blade through your last one.
    piles = {"low": Icon().art(parts.COIN), "normal": stack(3), "high": stack(5), "harsh": Icon().art(parts.COIN, 1, 1).art(parts.SWORD, 1, 1, cut=True)}
    piles["none"] = Icon().art("""
    ..w......w..
    .wwwwwwwwww.
    ..wddddddw..
    ...rrrrrr...
    ..wwwwwwww..
    .wwwwwwwwww.
    wwwwwwwwwwww
    wwwwwwwwwwww
    wwwww-wwwwww
    wwwwwwwwwwww
    .wwwwwwwwww.
    ..wwwwwwww..
    """)
    return piles


def services():
    return {
        "water": Icon().art(parts.DROP),
        "trade": Icon().art("""
        .......g.......
        """, 0, 1).rect("w", 7, 2, 2, 11).rect("g", 2, 3, 12, 1).rect("w", 5, 13, 6, 1).art("""
        ..g..
        .g.g.
        .g.g.
        ggggg
        .ggg.
        """, 0, 4).art("""
        ..g..
        .g.g.
        .g.g.
        ggggg
        .ggg.
        """, 11, 4),
        "faith": Icon().art(parts.SMALL_FLAME, 4, 1).rect("p", 6, 8, 4, 5, cut=True).art("""
        gggggggggg
        .gggggggg.
        """, 3, 13, cut=True),
        "leisure": Icon().art("""
        gg........gg
        .gg......gg.
        .gwwwwwwwwg.
        .g.p.pp.p.g.
        .g.p.pp.p.g.
        gg.p.pp.p.gg
        gg.p.pp.p.gg
        ggwwwwwwwwgg
        .gwwwwwwwwg.
        ..wwwwwwww..
        ...wwwwww...
        """),
        "learning": Icon().art("""
        ppppp...ppppp.
        pppppp.pppppp.
        pxxxpppppxxxp.
        pppppppppppppp
        pxxxppxppxxxpp
        ppppppxppppppp
        pxxxppxppxxxpp
        ppppppxppppppp
        rpppppppppppr.
        rrrrrr.rrrrrr.
        """),
        "health": Icon().art(parts.HEART).rect("n", 7, 5, 2, 6).rect("n", 5, 7, 6, 2),
        "beauty": flower("r"),
    }


def flower(m="r"):
    return Icon().rect("f", 7, 9, 2, 6).art(".ff\nfff\nff.", 4, 11).art("ff.\nfff\n.ff", 9, 10).art("""
    ...ccc...
    ..ccccc..
    ccccccccc
    cccyyyccc
    cccyyyccc
    cccyyyccc
    ccccccccc
    ..ccccc..
    ...ccc...
    """, 3, 1, swap={"c": m}, cut=True)


def tree(canopy="f", trunk="w"):
    return Icon().rect(trunk, 7, 9, 3, 6).ell(canopy, 8, 6, 5.6, 5, cut=True).ell(canopy, 5, 6, 2.6, 2).ell(canopy, 9, 4, 3, 2).ell(canopy, 10, 8, 3, 2)


def pine(m="F"):
    return Icon().rect("w", 7, 12, 2, 3).art("""
    ......
    ....ff....
    ...ffff...
    ..ffffff..
    """, 3, 1, swap={"f": m}).art("""
    ...ffff...
    ..ffffff..
    .ffffffff.
    ffffffffff
    """, 3, 5, swap={"f": m}, cut=True).art("""
    ....ffff....
    ..ffffffff..
    .ffffffffff.
    ffffffffffff
    """, 2, 9, swap={"f": m}, cut=True)


def rock(vein):
    ic = Icon().art("""
    .....sss.....
    ...sssssss...
    ..sssssssss..
    ..ssssssssss.
    .sssssssssss.
    .ssssssssssss
    sssssssssssss
    sssssssssssss
    .sssssssssss.
    """, 1, 4, swap={"s": "S" if vein else "s"})
    if vein:
        ic.art("vv.\n.vv", 5, 6, swap={"v": vein}).art("vvv\n.vv", 8, 9, swap={"v": vein}).art("vv", 3, 10, swap={"v": vein}).art("v", 10, 6, swap={"v": vein})
    return ic


def land():
    def ground(a, b=None):
        """A tile of land seen as a raised diamond-cut block."""
        ic = Icon().art("""
        ..aaaaaaaaaa..
        .aaaaaaaaaaaa.
        aaaaaaaaaaaaaa
        aaaaaaaaaaaaaa
        aaaaaaaaaaaaaa
        aaaaaaaaaaaaaa
        aaaaaaaaaaaaaa
        .aaaaaaaaaaaa.
        """, 1, 3, swap={"a": a}).art("""
        E............E
        EEEEEEEEEEEEEE
        .EEEEEEEEEEEE.
        """, 1, 10)
        for x, y in b or ():
            ic.dot(a, (x, y), (x + 1, y), lv=5)
        return ic
    wave = [(4, 5), (9, 6), (5, 8), (10, 9)]
    tuft = [(4, 5), (8, 7), (11, 5), (5, 9)]
    terrain = {
        "deep_water": ground("b", wave), "water": ground("a", wave), "sand": ground("z", tuft), "marsh": ground("F", tuft),
        "savanna": ground("t", tuft), "grass": ground("f", tuft), "meadow": ground("l", tuft).dot("r", (4, 6), (10, 8)).dot("y", (8, 5), (5, 9)),
        "tundra": ground("s", tuft).dot("f", (4, 6), (10, 8), (8, 5)), "snow": ground("n"),
        "hills": Icon().art("""
        ..ffff..
        .ffffff.
        ffffffff
        ffffffff
        ffffffff
        ffffffff
        ffffffff
        ffffffff
        """, 7, 3).art("""
        ...ffff...
        ..ffffff..
        .ffffffff.
        ffffffffff
        ffffffffff
        ffffffffff
        """, 1, 7, cut=True).rect("e", 1, 13, 14, 2, cut=True),
        "mountain": Icon().art("""
        ......nn......
        .....nnnn.....
        .....nnnnn....
        ....nsnnsn....
        ....ssnsss.n..
        ...sssssssnnn.
        ...ssssssssns.
        ..ssssssssssss
        ..ssssssssssss
        .sssssssssssss
        ssssssssssssss
        """, swap={"s": "S"}),
    }
    feature = {
        "none": ground("f", tuft),
        "forest": tree(), "pine": pine(),
        "palm": Icon().art("""
        ......www....
        ......ww.....
        .....ww......
        .....ww......
        .....ww......
        .....ww......
        ......ww.....
        """, 1, 8).art("""
        ..fff...fff..
        .fffff.fffff.
        ff..fffff..ff
        f..fffffff..f
        ..ff.fff.ff..
        .ff..fof..ff.
        .f...ooo...f.
        """, 1, 1, cut=True),
        "berries": Icon().ell("f", 8, 9, 6, 5).ell("f", 5, 8, 3, 2.6).ell("f", 10, 7, 3, 2.4).dot("r", (4, 8), (5, 8), (4, 9), (5, 9), (9, 6), (10, 6), (9, 7),
                                                                                           (10, 7), (8, 11), (9, 11), (8, 12), (9, 12), (12, 10), (12, 11)).dot(
                                                                                               "c", (4, 8), (9, 6), (8, 11), lv=4),
        "reeds": Icon().art("""
        .b...b....b..
        bbb.bbb..bbb.
        .b...b....b..
        .f...f....f..
        .ff..f...ff..
        ..f..ff..f...
        ..f...f..f.f.
        f.ff..f.ff.f.
        ff.f..f.f.ff.
        .f.f..f.f.f..
        .ff.f.f.f.f..
        ..ffffffff...
        """, swap={"b": "B"}),
        "stone_deposit": rock(None), "ore_deposit": rock("o"),
        "clay_deposit": Icon().ell("O", 5, 11, 3.6, 2.6).ell("O", 11, 11, 3.4, 2.6).ell("O", 8, 8, 4, 3.4, cut=True).dot("O", (6, 6), (7, 6), lv=5),
        "gold_deposit": rock("g"), "fish": Icon().art(parts.FISH),
    }
    poi = {
        "ruins": Icon().art("""
        .ss.........
        .ssss.......
        ssss....s...
        .s-s....sss.
        .s-s...ssss.
        .s-s....s-s.
        .s-s....s-s.
        .s-s.f..s-s.
        .s-s.ff.s-s.
        ssssssfsssss
        """, 2, 2).rect("s", 1, 12, 14, 2, cut=True).art("ff\n.f", 11, 12),
        "raider_camp": Icon().art("""
        ......ww....
        .....rrw....
        ....rrrr....
        ....rrrr....
        ...rrkkrr...
        ...rrkkrr...
        ..rrkkkkrr..
        ..rrkkkkrr..
        .rrrkkkkrrr.
        .rrkkkkkkrr.
        """, 2, 4).line("w", 9, 5, 9, 1).art("kkk\nkk.", 10, 1),
        "ancient_shrine": Icon().art("""
        ....sssss....
        ...sssssss...
        ...ssvvvss...
        ...svsssvs...
        ...svsvsvs...
        ...svsssvs...
        ...ssvvvss...
        ...sssssss...
        ...sssssss...
        ..sssssssss..
        .sssssssssss.
        """, swap={"s": "S"}),
        "hermit_hut": Icon().art("""
        .......s....
        .....t.s....
        ....ttt.....
        ...ttttt....
        ..ttttttt...
        .ttttttttt..
        ttttttttttt.
        .wwwkkkwww..
        .wywkkkwww..
        .wwwkkkwww..
        .wwwkkkwww..
        """),
        "sunken_hoard": chest(True),
    }
    return {"terrain": terrain, "feature": feature, "poi": poi}


def chest(open_lid=False):
    if open_lid:
        return Icon().art("""
        .dddddddddd.
        dddddddddddd
        dkkkkkkkkkkd
        """, 2, 2).art("""
        ...gg.gg..
        .gg+ggg+g.
        gg+gggrggg
        """, 3, 4, cut=True).art("""
        wwwwwwwwwwww
        wwwwgggwwwww
        MwwwgkgwwwwM
        MwwwgggwwwwM
        wwwwwwwwwwww
        wwwwwwwwwwww
        """, 2, 8, cut=True)
    return Icon().art("""
    .wwwwwwwwww.
    wwwwwwwwwwww
    MwwwwwwwwwwM
    MwwwwwwwwwwM
    """, 2, 3).art("""
    wwwwwwwwwwww
    MwwwwwwwwwwM
    MwwwwwwwwwwM
    wwwwwwwwwwww
    wwwwwwwwwwww
    """, 2, 8, cut=True).art("ggg\ngkg\nggg", 6, 7, cut=True)


def all_icons():
    return {"resource": resources(), **seasons_and_sky(), "tax": taxes(), "service": services(), **land()}
