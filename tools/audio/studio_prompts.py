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
        "bpm": 92, "beats": 3, "loop": 60, "parts": [
            part("Morning", 24, "92 BPM", "3/4 time", "D mixolydian", "bright, fresh and hopeful", "lute and recorder lead", "light dulcimer"),
            part("Blossom", 48, "strings and fiddle join", "gentle dancing lilt", "melody answered between recorder and fiddle", "light tambourine"),
            part("Morning again", 24, "same texture as the opening", "lute and recorder lead", "light dulcimer"),
        ],
    },
    "summer": {
        "bpm": 104, "beats": 3, "loop": 60, "parts": [
            part("Fields", 24, "104 BPM", "3/4 time", "D major", "sunny, warm and contented", "strummed lute and dulcimer", "fiddle melody", "soft hand drum"),
            part("Harvest dance", 48, "fuller ensemble", "whistle and fiddle in thirds", "relaxed village dance", "warm cello line"),
            part("Fields again", 24, "same texture as the opening", "strummed lute and dulcimer", "fiddle melody"),
        ],
    },
    "autumn": {
        "bpm": 76, "beats": 3, "loop": 60, "parts": [
            part("Falling leaves", 24, "76 BPM", "3/4 time", "D dorian", "wistful, golden and nostalgic", "fingerpicked lute", "low recorder melody", "soft cello"),
            part("Hearth", 48, "warm strings swell gently", "viola carries the melody", "sparse dulcimer", "soft frame drum pulse"),
            part("Falling leaves again", 24, "same texture as the opening", "fingerpicked lute", "low recorder melody"),
        ],
    },
    "winter": {
        "bpm": 66, "beats": 3, "loop": 60, "parts": [
            part("Snow", 24, "66 BPM", "3/4 time", "D aeolian", "still, cold outside and cosy within", "delicate harp and dulcimer", "hushed sustained strings", "gentle bells"),
            part("Firelight", 48, "solo recorder melody", "soft lute arpeggios", "tender warm strings", "no percussion"),
            part("Snow again", 24, "same texture as the opening", "delicate harp and dulcimer", "hushed sustained strings"),
        ],
    },
    "night": {
        "bpm": 60, "beats": 3, "loop": 60, "parts": [
            part("Stars", 24, "60 BPM", "3/4 time", "D dorian", "very sparse and quiet", "solo lute with space between phrases", "soft low string drone", "calm, sleepy", avoid=["drums", "percussion"]),
            part("Watch fire", 44, "distant low recorder", "a few harp notes", "soft low string drone", "still very sparse", avoid=["drums", "percussion"]),
            part("Stars again", 24, "same texture as the opening", "solo lute", "soft low string drone", avoid=["drums", "percussion"]),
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
        "beats": 3, "parts": [
            part("Wonder", 12, "short majestic fanfare", "D major", "awe-inspiring full ensemble swell", "noble French horns state the melody", "bells and timpani", "starts immediately", "grand final chord that rings out"),
        ],
    },
    "defeat": {
        "beats": 3, "parts": [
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
    "build_complete": ("One firm mallet blow on a wooden peg and at once a small bright hand bell rings and fades, close, dry", 3, 1, 80),
    "road_place": ("One cobblestone set into gravel, short stone clack, close, dry", 1.5, 3, 90),
    "demolish": ("Small wooden hut knocked down, planks cracking and rubble tumbling, short, close", 3, 2, 40),
    "coins": ("Small handful of gold coins dropped onto a wooden table, short bright clinks, close, dry", 1.5, 3, 300),
    "sword_hit": ("Steel sword striking another sword, one short clang, close, dry", 1.5, 3, 150),
    "arrow_shot": ("Longbow string released, one short twang and arrow whoosh, close, dry", 1.5, 3, 90),
    "arrow_hit": ("One arrow thudding into a wooden shield, short hit, close, dry", 1.5, 3, 80),
    "catapult": ("Wooden catapult arm released, rope snap, heavy wooden thump and creak, close", 3, 2, 40),
    "boulder_hit": ("Large boulder smashing into the ground, deep impact with falling stones and dirt", 3, 2, 35),
    "cannon": ("Old black powder cannon fired once outdoors, deep boom with a short echo", 3, 2, 35),
    "unit_death": ("Leather armour and cloth falling softly onto grass, one muffled body fall, no voice", 1.5, 3, 50),
    "building_destroyed": ("Timber and stone house collapsing, deep crash, splintering beams, falling rubble", 4, 2, 35),
    "fire": ("Wood fire crackling and burning, warm flames, close, steady", 4, 1, 60),
    "hammer": ("Blacksmith hammer striking hot iron on an anvil, one short strike, close, dry", 1.5, 3, 120),
    "chop": ("Axe chopping into a tree trunk, one short solid chop, close, dry", 1.5, 3, 60),
    "thunder": ("Thunder clap followed by a deep rolling rumble fading away, distant storm, no rain", 5, 2, 30),
    "festival": ("Happy medieval village crowd cheering and clapping outdoors, joyful, no clear words", 4, 2, 100),
}
