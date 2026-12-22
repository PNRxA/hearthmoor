"""The one palette. Every generated pixel in Hearthmoor uses these colours.

Ramps run dark to light. Shadows lean blue-violet and highlights lean warm, which is what
ties terrain, buildings, people and interface together.
"""

def _h(s):
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

def _ramp(s):
    return [_h(c) for c in s.split()]

CLEAR = (0, 0, 0, 0)
INK = _h("1f1b2e")          # outlines
INK_SOFT = _h("3a3150")     # interior lines, cast shadows on ground (draw at full alpha, sparingly)

GRASS = _ramp("2b4a3d 3b6b43 55884a 79a753 a5c663 d3e07f")
MEADOW = _ramp("2f5140 41774a 5f9a4c 86b956 b4d468 e2ea8a")
SAVANNA = _ramp("5a4a32 80693a a88a45 c9a957 e2c874 f3e3a0")
MARSH = _ramp("28403f 38574a 4d7053 6b8a5c 8fa56b b8c386")
SAND = _ramp("7a5a48 a47d57 c9a26c e3c48a f2deac fbf1d0")
TUNDRA = _ramp("4a5358 66726c 848f7d a3ab90 c2c7a9 dde0c8")
SNOW = _ramp("6d7fa8 94a9c9 b9cde0 d8e6ee eef6f7 ffffff")
WATER = _ramp("1d3557 25507a 2f709b 4394b5 6bbccb a6e0dc")
DEEP = _ramp("16243f 1b3355 22466f 2b5c87 3a789f 5a9ab5")
STONE = _ramp("34354a 4d5066 6b7085 8d94a3 b3bac2 dbdfdf")
EARTH = _ramp("3b2a33 58403c 7a5a48 9c7a58 bd9c70 dcc394")
WOOD = _ramp("3a2430 5c3a37 82533f a8734a c9975d e6c285")
FOLIAGE = _ramp("1e3a39 2a5540 3f7443 5d9447 86b34f b9d166")
PINE = _ramp("18303a 1f4746 2d6150 42805a 659d66 95ba7b")
AUTUMN = _ramp("5b2a35 8c3b35 bf5a35 e08a3c f3b84e fbe08a")
BLOSSOM = _ramp("7a3f66 a85a80 d17f9b eba9b5 f8d0d0 fdecea")
ROOF_RED = _ramp("4a2036 742c3b a34340 cc6549 e58e5c f5bd80")
ROOF_BLUE = _ramp("232a52 2f4077 3f609c 5a88bd 86b2d4 bcdae8")
ROOF_THATCH = _ramp("5a4032 866039 b38a45 d3b05b ebd07f f9ebb0")
PLASTER = _ramp("6a5a62 97837c c2ad98 e0d0b2 f2e8cd fcf8e8")
GOLD = _ramp("6b3a2e 9c5b2f cf8b32 f0b93f fbdf6b fff6b8")
METAL = _ramp("2c3147 485169 6d7a92 9aa8b9 c9d3da f2f6f5")
FIRE = _ramp("5a1f33 a12f34 dd5633 f58f3a fcc84f fff4b0")
MAGIC = _ramp("2f2357 4f3a8a 7a5bbd a586dd cdb6f1 efe5fc")
CLOTH_RED = _ramp("4d1c36 82283f b8414a dd6a5c f29c83 fccfb4")
SKIN = [_ramp("7a4640 b4755a e0a47e f6cda4"), _ramp("5a3038 8a4f42 b87a58 d9a378"), _ramp("38222e 5a3838 805244 a87558")]
HAIR = [_h(c) for c in "2a1f2f 5c3a37 a8734a e2b95f b0482f c9ccd1".split()]
WINDOW_LIT = _ramp("cf8b32 fbc55a fff0a8")

# Key ramp replaced by the owner's banner at runtime. Never use for anything else.
TEAM = _ramp("500050 900090 d000d0 ff60ff")

# 16 banners, 4 shades each, matching TEAM. Index = CivPublic.color.
BANNERS = {name: _ramp(r) for name, r in {
    "crimson": "4d1c36 8f2a3f c94450 f08070",
    "azure": "1e2a5a 2e4f96 4a80c8 8cbde8",
    "gold": "6b3a2e a8682c e0a435 fbdf6b",
    "forest": "1c3a34 2f6540 4f944a 98c763",
    "violet": "2f2357 573d93 8b66c8 c3a5ee",
    "orange": "5a2433 a3462f e0763a f8b36a",
    "teal": "16363f 1f6468 389a92 86d3b9",
    "rose": "57254f 9a3f72 d3719b f3b2c4",
    "ivory": "6a5a62 a8958a dccbb0 fcf4e0",
    "slate": "2c3147 4b5670 7888a0 b9c6d2",
    "lime": "3a4a24 64802f 9dbb3f dbea7c",
    "sky": "1f4260 3580a0 62bccf b4ecea",
    "umber": "37222c 64403a 97684a cb9f70",
    "plum": "3a1838 6b2a5a a04a80 d489ae",
    "jade": "14402f 237a55 48b378 a4e3a5",
    "onyx": "29253a 4d4866 958fb0 e8e4f6",
}.items()}

# The same 16 for players who cannot tell all of those apart: hues that survive any kind of colour blindness, after Okabe and Ito,
# and where two are alike, one is light and the other dark. The names are those of the banners they stand for.
SAFE_BANNERS = {name: _ramp(r) for name, r in {
    "crimson": "5a1c08 943408 d55e00 ff9a50",
    "azure": "06264a 0a4678 1272b2 62aee4",
    "gold": "6a5c08 b0a018 f0e442 fffab0",
    "forest": "08382c 0a684c 109e73 60dcb4",
    "violet": "1c0a3a 341a62 52308c 8a66c8",
    "orange": "5e3a04 a06806 e69f00 ffd060",
    "teal": "0a1e24 12343c 1e505a 46888e",
    "rose": "5e2c4a 9a527c cc79a7 f4b8d8",
    "ivory": "8a8478 c4bdae f6f2e6 ffffff",
    "slate": "3a3e46 646a76 9298a6 c6ccd8",
    "lime": "7a7e3e b4ba70 e4eca4 fbffda",
    "sky": "1e4e6e 3684b0 56b4e9 aee0ff",
    "umber": "241206 422410 643a1c 98683c",
    "plum": "2a081c 4e1034 7a1e52 b4508a",
    "jade": "5a8a7a 84b8a6 b2e2d2 e6fff6",
    "onyx": "0e0c16 1e1c2c 36344a 6a6888",
}.items()}

RAMPS = {k: v for k, v in globals().items() if isinstance(v, list) and k.isupper() and k not in ("SKIN", "HAIR")}


def all_colors():
    """Every legal opaque colour, for validating generated art."""
    out = {INK, INK_SOFT, *HAIR}
    for r in RAMPS.values():
        out.update(r)
    for r in SKIN:
        out.update(r)
    return out
