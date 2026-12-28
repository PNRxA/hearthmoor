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

# For pieces with a sound of their own: only what the whole soundtrack shares, no instrument that would lead every one.
FOLK = ["instrumental medieval folk ensemble", "cosy game soundtrack", "acoustic, organic, warm room sound", "memorable melody", "great production quality"]
# The peoples bring instruments and scales of their own, so this names no land and no kind of ensemble.
PEOPLE = ["instrumental folk ensemble of old", "cosy game soundtrack", "acoustic, organic, warm room sound", "memorable melody", "great production quality"]
BATTLE = ["instrumental medieval folk orchestra", "epic game battle music", "acoustic, organic, powerful", "great production quality"]


def part(name, seconds, *styles, avoid=()):
    return {"name": name, "seconds": seconds, "styles": list(styles), "avoid": list(avoid)}


# The recordings for each id of the base manifest. With several, the game shuffles them. Ids without any stay synthesised.
# AGES limits a recording to a span of ages, counted from 0.
EVERY_SEASON = ["early", "late"]
AGES = {"early": (0, 1), "late": (3, 99)}
STINGERS = ["age_up", "wonder", "defeat", "raiders", "peace"]
PLAYLISTS = {
    "title": ["title"],
    "spring": ["spring", "bright", *EVERY_SEASON],
    "summer": ["summer", "summer_2", *EVERY_SEASON],
    "autumn": ["autumn", "mellow", *EVERY_SEASON],
    "winter": ["winter_2", "winter", *EVERY_SEASON],
    "night": ["night_2", "night_3", "night"],
    "war": ["war", "war_2"],
    "naval": ["naval"],
    "age_up": ["age_up"],
    "wonder": ["wonder"],
    "defeat": ["defeat"],
    "raiders": ["raiders"],
    "peace": ["peace"],
    "ending": ["ending"],
    # From here on there is nothing synthesised underneath: without these the game goes on with the seasons.
    "people_aldermoor": ["people_aldermoor"],
    "people_sunhaven": ["people_sunhaven"],
    "people_frostvale": ["people_frostvale"],
    "people_rivermark": ["people_rivermark"],
    "people_ironhold": ["people_ironhold"],
    "people_starfall": ["people_starfall"],
    "journey": ["journey"],
    "disaster": ["disaster"],
    "faith": ["faith"],
}

# skip leaves out the first seconds of a recording that takes too long to begin.
# Pieces without "loop" end by themselves; the rest go round until the game moves on.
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
    "spring": {
        "bpm": 96, "beats": 3, "palette": FOLK, "guide": None, "parts": [
            part("First green", 35, "96 BPM", "3/4 time", "G major", "fresh, hopeful and light-footed", "opens with a solo fiddle playing a lilting tune", "pizzicato strings", "light hammered dulcimer"),
            part("Lambs", 35, "fiddle tune answered by a wooden flute", "plucked cittern accompaniment", "soft tambourine", "gentle swelling strings"),
            part("Settling", 35, "fiddle tune returns", "thins out gradually", "gentle natural ending"),
        ],
    },
    "summer": {
        "bpm": 112, "beats": 2, "palette": FOLK, "guide": None, "parts": [
            part("Long day", 35, "112 BPM", "6/8 time", "D major", "sunny, warm, playful village dance", "opens with strummed cittern chords and a hand drum", "tin whistle leads a merry tune"),
            part("Harvest table", 35, "whistle and fiddle in harmony", "accordion-like hurdy-gurdy drone", "hand drum and light clapping rhythm", "joyful"),
            part("Golden hour", 35, "whistle tune returns, easier and softer", "strummed cittern", "gentle natural ending"),
        ],
    },
    "summer_2": {
        "bpm": 76, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("Shade", 47, "76 BPM", "4/4 time", "A mixolydian", "lazy warm afternoon, content and drowsy", "opens with solo hammered dulcimer", "slow singing cello melody", "soft plucked bass", avoid=["drums"]),
            part("By the river", 48, "cello melody with gentle string harmonies", "dulcimer ripples like water", "gentle natural ending", avoid=["drums"]),
        ],
    },
    "autumn": {
        "bpm": 72, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("Mist", 35, "72 BPM", "4/4 time", "E dorian", "wistful, golden and nostalgic", "opens with a solo cello playing a long slow melody", "sparse fingerpicked lute", avoid=["drums"]),
            part("Apples", 35, "low whistle takes the melody over the cello", "warm viola harmonies", "fingerpicked lute", avoid=["drums"]),
            part("Smoke", 35, "cello melody returns alone with the lute", "gentle natural ending", avoid=["drums"]),
        ],
    },
    "winter_2": {
        "bpm": 58, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("Frost", 47, "58 BPM", "4/4 time", "B minor", "hushed, tender, snow falling at dusk", "opens with small soft hand bells and bowed psaltery", "slow nyckelharpa melody", avoid=["drums", "arpeggio"]),
            part("Candle", 48, "nyckelharpa melody with quiet low strings", "a few harp notes", "gentle natural ending", avoid=["drums", "arpeggio"]),
        ],
    },
    "night_2": {
        "prompt": "Solo medieval lute, nothing else. A quiet lullaby for a starry night, D dorian. Close, warm, intimate recording of one lute. "
        "Slow, unhurried single notes and an occasional soft two-note chord, each left to ring, with generous space between short phrases. "
        "Free time, no beat, no drums, no strings, no pads, no other instruments. Very sparse, tender and sleepy from beginning to end. Instrumental.",
        "seconds": 80, "beats": 3,
    },
    "night_3": {
        "prompt": "Solo Celtic harp, nothing else. A quiet nocturne, moonlight on snow and rooftops, A minor. Close, warm, intimate recording of one harp. "
        "Opens with two low notes, then a slow falling melody. Unhurried, each note left to ring, generous space between short phrases. "
        "Free time, no beat, no drums, no strings, no pads, no arpeggio pattern, no other instruments. Very sparse, dreamy and calm from beginning to end. Instrumental.",
        "seconds": 80, "beats": 3,
    },
    "early": {
        "bpm": 84, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("First fires", 45, "84 BPM", "4/4 time", "A minor pentatonic", "ancient, simple, humble beginnings", "opens with a plucked lyre pattern", "breathy bone flute melody", "soft hand drum and wooden rattle"),
            part("Round the hearth", 45, "bone flute and lyre in conversation", "low earthy drone", "soft hand drum", "gentle natural ending"),
        ],
    },
    "late": {
        "bpm": 100, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("The great hall", 47, "100 BPM", "4/4 time", "F major", "stately, prosperous, noble renaissance court", "opens with a consort of viols", "harpsichord", "elegant counterpoint", "soft tabor drum"),
            part("Procession", 48, "mellow sackbuts and cornett join the viols", "proud but relaxed", "gentle natural ending"),
        ],
    },
    "war": {
        "bpm": 112, "beats": 4, "loop": 45, "cut": ([(0, 77.16)], 25.73), "palette": BATTLE, "guide": None, "parts": [
            part("Shield wall", 85, "112 BPM", "4/4 time", "D minor", "tense, determined, relentless", "starts at full strength at once", "pounding frame drums and low war drums throughout", "driving low string ostinato throughout", "bold French horn melody", "same intensity from beginning to end", avoid=["quiet intro", "breakdown", "sparse", "recorder"]),
        ],
    },
    "war_2": {
        "bpm": 132, "beats": 2, "loop": 40, "cut": ([(0, 66.85)], 8.66), "palette": BATTLE, "guide": None, "parts": [
            part("Charge", 75, "132 BPM", "6/8 time", "G minor", "galloping cavalry charge, urgent and heroic", "starts at full strength at once", "galloping drums throughout", "clear heroic French horn melody in front", "fiddle answers each phrase", "melody rises and falls in distinct phrases", "same intensity from beginning to end", avoid=["quiet intro", "breakdown", "sparse", "recorder", "wall of sound", "distortion"]),
        ],
    },
    "naval": {
        "bpm": 120, "beats": 2, "loop": 40, "cut": ([(0, 55.02)], 7.01), "palette": BATTLE, "guide": None, "parts": [
            part("Broadside", 80, "120 BPM", "6/8 time", "E minor", "sea battle, rolling waves and danger, swashbuckling", "starts at full strength at once", "hurdy-gurdy drone and stomping drums throughout", "clear singable fiddle melody in front", "low whistle answers each phrase", "low cellos surge like waves", "same intensity from beginning to end", avoid=["quiet intro", "breakdown", "sparse", "recorder", "wall of sound", "distortion"]),
        ],
    },
    "people_aldermoor": {
        "bpm": 88, "beats": 3, "skip": 7.5, "palette": PEOPLE, "guide": None, "parts": [
            part("Old oaks", 35, "88 BPM", "3/4 time", "G mixolydian", "deep green woodland, patient, earthy and homely", "opens with a low wooden flute over a warm bagpipe-like drone", "round-bodied cittern picks a rolling pattern"),
            part("Under the boughs", 35, "two fiddles carry the melody in close harmony", "rolling cittern", "soft bodhran", "unhurried country dance"),
            part("Hearth supper", 35, "wooden flute and fiddle share the melody over the drone", "rolling cittern keeps going", "same warm full volume", "gentle natural ending"),
        ],
    },
    "people_sunhaven": {
        "bpm": 96, "beats": 4, "palette": PEOPLE, "guide": None, "parts": [
            part("Caravan", 35, "96 BPM", "4/4 time", "D hijaz mode", "golden desert trading city, warm, elegant and lively", "opens with a solo oud playing an ornamented melody", "soft frame drum and riq", avoid=["harsh", "battle"]),
            part("Bazaar", 35, "qanun and oud answer each other", "ney flute joins", "darbuka plays a relaxed maqsum rhythm", "warm unison strings", avoid=["harsh", "battle"]),
            part("Lamps at evening", 35, "oud melody returns with ney", "percussion softens", "gentle natural ending", avoid=["harsh", "battle"]),
        ],
    },
    "people_frostvale": {
        "bpm": 76, "beats": 4, "palette": PEOPLE, "guide": None, "parts": [
            part("Fjord", 35, "76 BPM", "4/4 time", "E dorian", "hardy northern hall, wide cold landscape, quiet strength", "opens at once with a full-bodied hardanger fiddle melody with ringing drone strings", "clear and present from the first second", "low tagelharpa drone", avoid=["battle", "aggressive"]),
            part("Long table", 35, "nyckelharpa joins the hardanger fiddle", "deep soft frame drum in a slow steady step", "low bowed lyre", "proud and warm", avoid=["battle", "aggressive"]),
            part("Embers and ice", 35, "hardanger fiddle melody returns alone over the drone", "gentle natural ending", avoid=["battle", "aggressive"]),
        ],
    },
    "people_rivermark": {
        "bpm": 72, "beats": 4, "palette": PEOPLE, "guide": None, "parts": [
            part("Terraces", 35, "72 BPM", "4/4 time", "G major pentatonic", "misty terraced river valleys, scholarly, poetic, graceful", "opens with a solo guzheng, flowing like water", "wide calm phrases", avoid=["drums"]),
            part("A poem by the river", 35, "bamboo dizi flute plays a long lyrical melody", "guzheng ripples underneath", "pipa answers softly", "warm low strings", avoid=["drums"]),
            part("Ink drying", 35, "erhu takes the melody quietly", "guzheng thins to single notes", "gentle natural ending", avoid=["drums"]),
        ],
    },
    "people_ironhold": {
        "bpm": 92, "beats": 4, "palette": PEOPLE, "guide": None, "parts": [
            part("High pass", 35, "92 BPM", "4/4 time", "C minor", "stout mountain smiths, sturdy, good-humoured, resolute", "opens with low bowed cellos and basses in a heavy working rhythm", "single soft anvil strikes on the beat", "deep frame drum", avoid=["battle", "aggressive"]),
            part("Hammer song", 35, "mellow low brass plays a broad simple work-song melody", "hammered dulcimer doubles it", "anvil and frame drum keep the beat", avoid=["battle", "aggressive"]),
            part("Forge banked", 35, "cello plays the work-song melody warmly", "anvil falls silent", "gentle natural ending", avoid=["battle", "aggressive"]),
        ],
    },
    "people_starfall": {
        "bpm": 104, "beats": 2, "palette": PEOPLE, "guide": None, "parts": [
            part("First lantern", 35, "104 BPM", "6/8 time", "A dorian", "stargazers at a hilltop festival, wonder and joy", "opens with bright marimba and small bells in a twinkling pattern", "clay ocarina melody"),
            part("Festival", 35, "pan flutes and ocarina in harmony", "charango strums", "shakers and hand drums in a light dance", "joyful"),
            part("Looking up", 35, "ocarina melody returns over soft marimba", "shakers fall away", "gentle natural ending"),
        ],
    },
    "journey": {
        "bpm": 100, "beats": 4, "palette": FOLK, "guide": None, "parts": [
            part("Out of the gate", 47, "100 BPM", "4/4 time", "D mixolydian", "heroes setting out on a long road, brave, curious, open sky", "opens with a walking fingerpicked lute", "light hand drum like footsteps", "warm solo French horn melody"),
            part("Over the hill", 48, "fiddle takes the melody higher", "strings open up underneath", "walking rhythm continues", "hopeful, a little lonely", "gentle natural ending"),
        ],
    },
    "disaster": {
        "bpm": 96, "beats": 4, "loop": 40, "palette": BATTLE, "guide": None, "parts": [
            part("The river is rising", 80, "96 BPM", "4/4 time", "C minor", "nature in uproar, worry and urgency, people working together against flood and fire, no fighting", "starts at once", "restless low string ostinato throughout", "deep rolling frame drums like far thunder", "anxious viola and low whistle melody in distinct phrases", "same intensity from beginning to end", avoid=["quiet intro", "breakdown", "sparse", "recorder", "wall of sound", "distortion", "triumphant", "brass fanfare"]),
        ],
    },
    "faith": {
        "bpm": 60, "beats": 4, "palette": QUIET, "guide": None, "parts": [
            part("The door is open", 42, "60 BPM", "4/4 time", "F lydian", "gentle, kind and reverent, light through a high window", "opens with one soft bronze bell and a small portative organ", "slow psaltery notes", avoid=["drums", "percussion", "sombre", "climax"]),
            part("Everyone welcome", 43, "viola da gamba plays a tender slow melody over the portative organ", "psaltery answers", "warm and hopeful", "gentle natural ending", avoid=["drums", "percussion", "sombre", "climax"]),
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
    "raiders": {
        "beats": 4, "palette": BATTLE, "guide": None, "parts": [
            part("Raiders", 8, "short tense warning cue", "D minor", "two low war horn blasts over a fast drum roll", "tremolo strings", "starts immediately", "ends on one hard low hit"),
        ],
    },
    "peace": {
        "beats": 3, "palette": FOLK, "guide": (19, 30, "low"), "parts": [
            part("Peace", 12, "short joyful cue", "D major", "relief and celebration", "bells ring out", "fiddle and strings play a rising phrase", "warm horns", "starts immediately", "ends on a broad radiant final chord"),
        ],
    },
    "ending": {
        "bpm": 84, "beats": 3, "guide": (0, 30, "medium"), "parts": [
            part("Looking back", 10, "84 BPM", "3/4 time", "D dorian", "main theme on solo lute with soft strings, warm and reflective"),
            part("All of it", 50, "whole folk orchestra playing together without a pause", "main theme at its fullest", "French horns carry the melody", "soaring strings, bells and drums", "noble, moving, triumphant", "biggest moment of the whole soundtrack", avoid=["solo", "sparse", "pause", "silence"]),
            part("Home", 15, "main theme settles on lute and warm strings", "gentle final chord that rings out"),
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
    # By what the camera is over. Nothing synthesised underneath.
    "forest": ("Deep old woodland, wind moving softly through many leaves, creaking boughs, a far woodpecker and a cuckoo now and then, no people", 30, 90),
    "desert": ("Empty warm desert, dry light wind over sand dunes, fine sand hissing, very sparse, no whistling, no people", 30, 70),
    "snowfield": ("Wide frozen snowfield, thin airy wind, drifting snow grains hissing over ice, a faint creak of ice now and then, no people", 30, 90),
    "market": ("Busy medieval market square up close, soft overlapping crowd chatter without clear words, wooden crates, coins, a handcart, baskets, no music", 30, 110),
    "harbour": ("Small medieval harbour, water lapping at wooden piers, moored ships creaking, ropes and rigging tapping, a few distant gulls, no voices", 30, 80),
}

# These rise slowly, so they keep their beginning instead of starting at the first loud moment.
SWELLING = ["wolf_howl", "wild_wind", "earth_rumble", "flood_rush", "locust_hum"]

# id: (prompt, seconds, variants, low cut in Hz). Each variant is a clip of its own: the model makes one good hit at a time.
EFFECTS = {
    "build_place": ("Heavy timber beam dropped onto packed earth, one dull wooden thud, close, dry", 1.5, 4, 40),
    "build_complete": ("Carpenter gives one last mallet knock on oak, then one warm mellow brass bell note rings and fades, close", 3, 1, 80),
    "road_place": ("Heavy flat paving stone dropped into place on packed gravel, solid stone thunk with a little grit, close", 1.5, 3, 70),
    "demolish": ("Wooden shed collapses, heavy timbers crash down with a deep thud, planks splinter and debris settles, close", 3, 2, 35),
    "coins": ("Small handful of gold coins dropped onto a wooden table, short bright clinks, close, dry", 1.5, 4, 300),
    "sword_hit": ("Steel sword striking another sword, one short clang, close, dry", 1.5, 5, 150),
    "arrow_shot": ("Longbow string released, one short twang and arrow whoosh, close, dry", 1.5, 5, 90),
    "arrow_hit": ("Arrow striking a wooden shield, sharp hard thwack with a short shaft rattle, close, dry", 1.5, 5, 80),
    "catapult": ("Wooden catapult arm released, rope snap, heavy wooden thump and creak, close", 3, 2, 40),
    "boulder_hit": ("Large boulder smashing into the ground, deep impact with falling stones and dirt", 3, 2, 35),
    "cannon": ("Black powder cannon fired once, sharp crack and huge deep boom, rolling echo", 3, 2, 35),
    "unit_death": ("Leather armour and cloth falling softly onto grass, one muffled body fall, no voice", 1.5, 4, 50),
    "building_destroyed": ("Huge stone tower collapses, very deep heavy rumble and crash, tons of masonry and timber falling, dust settling", 5, 2, 30),
    "fire": ("Wood fire crackling and burning, warm flames, close, steady", 4, 1, 60),
    "hammer": ("Blacksmith hammer striking hot iron on an anvil, one short strike, close, dry", 1.5, 5, 120),
    "chop": ("Axe chopping into a tree trunk, one short solid chop, close, dry", 1.5, 5, 60),
    "thunder": ("Powerful close thunder crack followed by very deep long bass rumble rolling away, no rain", 5, 2, 25),
    "festival": ("Happy medieval village crowd cheering and clapping outdoors, joyful, no clear words", 4, 2, 100),
    "ship_launch": ("Wooden ship sliding down a timber slipway into the sea, creaking hull, then a big splash", 4, 1, 40),
    "ship_move": ("Wooden sailing ship hull creaking and a canvas sail catching the wind, soft water, close", 3, 3, 60),
    "ship_cannon": ("Ship's cannon fired once over open water, sharp boom with echo across the sea", 3, 3, 35),
    "ship_sink": ("Wooden ship breaking apart and sinking, timbers cracking, water rushing in, bubbles", 5, 2, 40),
    "harbour_bell": ("Brass harbour bell rung twice, clear ring fading, calm water behind it", 3, 2, 120),
    "pirate_horn": ("Low ominous war horn blown once from a distant ship at sea, long raw note", 3, 2, 60),
    "oars": ("Rowing boat, one oar stroke, wooden rowlock knock then the blade pulls through water with a small splash and drips, no voices", 2, 3, 80),
    "seagulls": ("A few seagulls calling over a harbour, natural, no people", 4, 3, 400),
    "governor_arrives": ("Short noble medieval trumpet fanfare, a small ceremony, two trumpets and one drum hit, ends cleanly", 4, 1, 60),
    "deed": ("A big church bell strikes once, loud and clear, and rings on while a small crowd cheers in the background, no clear words", 4, 2, 100),
    "torch": ("Dry torch lit, quick bright flare of flame and sharp crackling sparks, close", 2, 2, 90),
    "wolf_howl": ("One lone wolf howls in a far valley at night, long rising and falling howl with natural echo, no other animals", 5, 3, 150),
    "wild_wind": ("One strong howling gust of storm wind sweeps past, rises quickly and dies away, loose leaves and grit", 5, 2, 60),
    "earth_rumble": ("Earthquake, the ground shakes with a very deep rumble, stones rattle and clatter, starts at once and dies away", 5, 2, 25),
    "flood_rush": ("Flood water bursts over a riverbank, a powerful rushing surge of water with foam, starts at once and rolls away", 5, 2, 50),
    "locust_hum": ("Huge swarm of locusts flies past close, dense dry whirring of thousands of wings, rises and passes", 4, 2, 150),
    "relic_found": ("Ancient treasure discovered, a short magical shimmer of small bells and a harp glissando ending on one warm ringing note", 3, 2, 100),
    "hero_joins": ("Short warm heroic medieval flourish, one French horn and a soft drum, two rising notes, ends cleanly", 3, 2, 60),
    "road_start": ("Travellers set off on a gravel road, a leather pack is shouldered, a walking staff taps, a few firm footsteps, no voices", 3, 2, 80),
    "road_home": ("A wooden town gate swings open, one friendly handbell rings twice, footsteps arrive, no voices", 3, 2, 80),
    "road_scene": ("A page of old parchment turns, then one low mysterious plucked lute chord rings out", 3, 2, 70),
}
