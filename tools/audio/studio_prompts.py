"""What `studio.py` asks ElevenLabs for. Data only: change a prompt here, delete its raw file, run again."""

MUSIC_MODEL = "music_v2_5"
SOUND_MODEL = "eleven_text_to_sound_v3"

# The title track came from a plain prompt. A 30 s excerpt of it is uploaded once and steers every other track.
TITLE = (
    "Instrumental main theme for a cosy yet epic medieval civilisation-building game. D dorian, 84 bpm, 3/4 time. "
    "Opens with a solo plucked lute stating a simple, memorable rising melody by a campfire at dusk. A wooden recorder "
    "answers, then warm strings, hammered dulcimer, soft frame drum and low male hum join. Builds gently to a hopeful, "
    "noble full-ensemble statement of the melody with French horn, then settles back to lute alone. Acoustic, organic, "
    "warm room sound, folk orchestra. No vocals with words, no modern drums, no synths."
)
REFERENCE = {"start": 24.0, "end": 54.0}

PALETTE = [
    "instrumental medieval folk orchestra",
    "game soundtrack",
    "plucked lute",
    "wooden recorder",
    "hammered dulcimer",
    "warm small string section",
    "soft frame drum",
    "acoustic, organic, warm room sound",
    "simple memorable rising folk melody",
    "great production quality",
]
AVOID = ["vocals", "singing", "choir", "spoken word", "lyrics", "synthesizer", "electronic", "modern drum kit", "electric guitar"]
# A loop wants a middle, not a beginning and an end.
FLOWING = ["steady tempo throughout", "even dynamics", "music keeps flowing"]
NO_ENDING = ["fade out", "ending", "final chord", "ritardando", "silence", "long pause"]


# For pieces that must stay sparse: the palette's drums and tune, and the pull of the excerpt, make those too busy.
QUIET = ["instrumental medieval folk", "game soundtrack", "acoustic, organic, warm room sound", "great production quality"]


def part(name, seconds, *styles, avoid=()):
    return {"name": name, "seconds": seconds, "styles": list(styles), "avoid": list(avoid)}


# Which recordings may serve each id of the base manifest, best first. Until a season has a track of its own it
# shares one, and the game plays straight on when the season changes. Ids without a recording stay synthesised.
SERVED_BY = {
    "title": ["title"],
    "spring": ["spring", "bright"],
    "summer": ["summer", "bright"],
    "autumn": ["autumn", "mellow"],
    "winter": ["winter", "mellow"],
    "night": ["night", "mellow"],
    "war": ["war"],
    "wonder": ["wonder"],
    "defeat": ["defeat"],
    "age_up": ["age_up"],
}

# guide is the part of the title excerpt (seconds) that steers a track, and how strongly; None leaves it to the words.
# Without one the whole excerpt does, which also hands down its opening recorder phrase.
# blend is how many seconds the end takes to melt into the loop point, for music without attacks. harp is (seconds, note,
# strength from 0 to 1) for notes our own harp adds on top.
# bpm and beats describe the bar, and loop is the shortest loop in seconds worth taking. The game plays a track from the
# start once, then keeps returning to its loop point. `--master` picks that by itself unless `cut` pins it, in seconds of
# the raw file: the spans to join, and where the last one runs on to. `--seams` lists the candidates.
MUSIC = {
    "bright": {
        "bpm": 92, "beats": 3, "loop": 55, "cut": ([(0, 76.95)], 18.32), "parts": [
            part("Morning", 22, "92 BPM", "3/4 time", "D mixolydian", "bright, sunny and hopeful", "lute and recorder lead", "light dulcimer", "soft hand drum"),
            part("Fields in bloom", 41, "fiddle and strings join", "gentle dancing lilt", "melody answered between recorder and fiddle", "warm cello line"),
            part("Morning again", 22, "same texture as the opening", "lute and recorder lead", "light dulcimer", "soft hand drum"),
        ],
    },
    "mellow": {
        "bpm": 66, "beats": 3, "loop": 55, "cut": ([(0, 76.78)], 18.13), "parts": [
            part("Embers", 22, "66 BPM", "3/4 time", "D dorian", "sparse, warm, calm and wistful", "fingerpicked lute with space between phrases", "soft low string drone", avoid=["drums", "percussion"]),
            part("Quiet snow", 41, "low recorder melody, unhurried", "a few harp and dulcimer notes", "hushed sustained strings", "still sparse", avoid=["drums", "percussion"]),
            part("Embers again", 22, "same texture as the opening", "fingerpicked lute", "soft low string drone", avoid=["drums", "percussion"]),
        ],
    },
    "spring": {
        "bpm": 92, "beats": 3, "loop": 60, "guide": (19, 30, "low"), "parts": [
            part("Morning", 24, "92 BPM", "3/4 time", "D mixolydian", "bright, fresh and hopeful", "lute and recorder lead", "light dulcimer"),
            part("Blossom", 48, "strings and fiddle join", "gentle dancing lilt", "melody answered between recorder and fiddle", "light tambourine"),
            part("Morning again", 24, "same texture as the opening", "lute and recorder lead", "light dulcimer"),
        ],
    },
    "summer": {
        "bpm": 104, "beats": 3, "loop": 60, "guide": (19, 30, "low"), "parts": [
            part("Fields", 24, "104 BPM", "3/4 time", "D major", "sunny, warm and contented", "strummed lute and dulcimer", "fiddle melody", "soft hand drum"),
            part("Harvest dance", 48, "fuller ensemble", "whistle and fiddle in thirds", "relaxed village dance", "warm cello line"),
            part("Fields again", 24, "same texture as the opening", "strummed lute and dulcimer", "fiddle melody"),
        ],
    },
    "autumn": {
        "bpm": 76, "beats": 3, "loop": 60, "guide": (19, 30, "low"), "parts": [
            part("Falling leaves", 24, "76 BPM", "3/4 time", "D dorian", "wistful, golden and nostalgic", "fingerpicked lute", "low recorder melody", "soft cello"),
            part("Hearth", 48, "warm strings swell gently", "viola carries the melody", "sparse dulcimer", "soft frame drum pulse"),
            part("Falling leaves again", 24, "same texture as the opening", "fingerpicked lute", "low recorder melody"),
        ],
    },
    "winter": {
        "bpm": 66, "beats": 3, "loop": 50, "cut": ([(0, 69.58)], 15.94), "palette": QUIET, "guide": None, "parts": [
            part("Snow", 80, "66 BPM", "3/4 time", "D aeolian", "still and clear, cold outside and cosy within", "opens with gentle harp arpeggios", "harp arpeggios continue softly throughout", "glassy hammered dulcimer notes", "hushed sustained strings", "slow tender viola melody", "sparse arrangement", "same texture from beginning to end", avoid=["drums", "percussion", "recorder", "flute", "crescendo", "climax"]),
        ],
    },
    "night": {
        "bpm": 54, "beats": 3, "loop": 50, "cut": ([(1.5, 69.0)], 6.0), "blend": 4.0, "palette": QUIET,
        # The recording is a bare drone, so the theme drifts over it, half remembered and in no particular time.
        "harp": [
            (5.6, "D4", 0.6), (6.9, "A4", 0.5), (14.3, "G4", 0.55), (15.8, "C5", 0.45), (24.1, "D4", 0.55), (25.7, "B4", 0.5),
            (34.2, "D5", 0.6), (36.3, "C5", 0.45), (37.2, "B4", 0.4), (39.4, "A4", 0.5), (49.0, "E4", 0.5), (50.8, "A4", 0.4), (59.6, "D4", 0.45),
        ],
        "avoid": AVOID, "flow": ["very quiet from beginning to end", "never builds"], "guide": None, "parts": [
            part("Stars", 80, "nocturne in D dorian", "free time, no beat", "extremely sparse and minimal", "opens with one soft low string drone", "solo lute plays single notes and lets them ring", "wide spaces between phrases", "calm, sleepy, starlit", avoid=["drums", "percussion", "shaker", "beat", "pulse", "ostinato", "strumming", "recorder", "flute", "full ensemble", "crescendo", "climax"]),
        ],
    },
    "war": {
        "bpm": 112, "beats": 4, "loop": 55, "cut": ([(3.0, 60.37), (36.05, 66.92)], 3.25), "parts": [
            part("Muster", 18, "112 BPM", "4/4 time", "D minor", "tense and determined", "driving frame drums and low tom drums", "short bowed low strings", "urgent lute ostinato"),
            part("Clash", 34, "French horns state the melody boldly", "full strings", "pounding hand drums", "heroic but dark"),
            part("Muster again", 18, "same texture as the opening", "driving frame drums", "short bowed low strings", "urgent lute ostinato"),
        ],
    },
    "age_up": {
        "beats": 3, "parts": [
            part("Fanfare", 10, "short triumphant fanfare", "D major", "French horn and strings rise to one glorious final chord", "dulcimer and bells sparkle", "frame drum hit", "starts immediately", "clear ending that rings out"),
        ],
    },
    "wonder": {
        "beats": 3, "guide": (19, 30, "low"), "parts": [
            part("Wonder", 12, "short majestic fanfare", "D major", "awe-inspiring full ensemble swell", "noble French horns state the melody", "bells and timpani", "starts immediately", "grand final chord that rings out"),
        ],
    },
    "defeat": {
        "beats": 3, "palette": QUIET, "guide": None, "parts": [
            part("Defeat", 10, "short sorrowful cue", "D minor", "solo cello and low recorder descend slowly", "one soft low drum", "gentle, dignified, sad", "starts immediately", "quiet final low chord that fades away"),
        ],
    },
}

# id: (prompt, seconds, low cut in Hz). Loops are made with the service's own loop option.
AMBIENCE = {
    "birds_day": ("Peaceful countryside morning, varied small songbirds chirping near and far, very light breeze in leaves, no people", 30, 350),
    "crickets_night": ("Quiet summer night in a meadow, soft field crickets chirping steadily, one distant owl, no people", 30, 300),
    "wind_winter": ("Cold winter wind blowing softly over a snowy plain, gentle low gusts, no whistling, no people", 30, 60),
    "rain": ("Steady gentle rain falling on grass and thatched roofs, soft and even, no thunder", 30, 120),
    "waves": ("Calm sea waves washing slowly onto a pebble beach, soft foam, no birds, no people", 30, 60),
    "town_bustle": ("Medieval market town heard from a distance, unintelligible soft crowd murmur, cart wheels, a far hammer, chickens, no clear words, no music", 30, 90),
}

# id: (prompt, seconds, variants, low cut in Hz). Each variant is a clip of its own: the model makes one good hit at a time.
EFFECTS = {
    "build_place": ("Heavy timber beam dropped onto packed earth, one dull wooden thud, close, dry", 1.5, 3, 40),
    "build_complete": ("Carpenter gives one last mallet knock on oak, then one warm mellow brass bell note rings and fades, close", 3, 1, 80),
    "road_place": ("Heavy flat paving stone dropped into place on packed gravel, solid stone thunk with a little grit, close", 1.5, 3, 70),
    "demolish": ("Wooden shed collapses, heavy timbers crash down with a deep thud, planks splinter and debris settles, close", 3, 2, 35),
    "coins": ("Small handful of gold coins dropped onto a wooden table, short bright clinks, close, dry", 1.5, 3, 300),
    "sword_hit": ("Steel sword striking another sword, one short clang, close, dry", 1.5, 3, 150),
    "arrow_shot": ("Longbow string released, one short twang and arrow whoosh, close, dry", 1.5, 3, 90),
    "arrow_hit": ("One arrow thudding into a wooden shield, short hit, close, dry", 1.5, 3, 80),
    "catapult": ("Wooden catapult arm released, rope snap, heavy wooden thump and creak, close", 3, 2, 40),
    "boulder_hit": ("Large boulder smashing into the ground, deep impact with falling stones and dirt", 3, 2, 35),
    "cannon": ("Black powder cannon fired once, sharp crack and huge deep boom, rolling echo", 3, 2, 35),
    "unit_death": ("Leather armour and cloth falling softly onto grass, one muffled body fall, no voice", 1.5, 3, 50),
    "building_destroyed": ("Huge stone tower collapses, very deep heavy rumble and crash, tons of masonry and timber falling, dust settling", 5, 2, 30),
    "fire": ("Wood fire crackling and burning, warm flames, close, steady", 4, 1, 60),
    "hammer": ("Blacksmith hammer striking hot iron on an anvil, one short strike, close, dry", 1.5, 3, 120),
    "chop": ("Axe chopping into a tree trunk, one short solid chop, close, dry", 1.5, 3, 60),
    "thunder": ("Powerful close thunder crack followed by very deep long bass rumble rolling away, no rain", 5, 2, 25),
    "festival": ("Happy medieval village crowd cheering and clapping outdoors, joyful, no clear words", 4, 2, 100),
    "ship_launch": ("Wooden ship sliding down a timber slipway into the sea, creaking hull, then a big splash", 4, 1, 40),
    "ship_move": ("Wooden sailing ship hull creaking and a canvas sail catching the wind, soft water, close", 3, 3, 60),
    "ship_cannon": ("Ship's cannon fired once over open water, sharp boom with echo across the sea", 3, 2, 35),
    "ship_sink": ("Wooden ship breaking apart and sinking, timbers cracking, water rushing in, bubbles", 5, 2, 40),
    "harbour_bell": ("Brass harbour bell rung twice, clear ring fading, calm water behind it", 3, 2, 120),
    "pirate_horn": ("Low ominous war horn blown once from a distant ship at sea, long raw note", 3, 2, 60),
    "oars": ("Wooden oars of a rowing boat, one stroke, creak of the rowlock and a dip in the water, close", 2, 3, 80),
    "seagulls": ("A few seagulls calling over a harbour, natural, no people", 4, 3, 400),
    "governor_arrives": ("Short noble medieval trumpet fanfare, a small ceremony, two trumpets and one drum hit, ends cleanly", 4, 1, 60),
    "deed": ("A big church bell strikes once, loud and clear, and rings on while a small crowd cheers in the background, no clear words", 4, 2, 100),
    "torch": ("Wooden torch catching fire, soft whoosh and a short crackle, close", 2, 2, 60),
}
