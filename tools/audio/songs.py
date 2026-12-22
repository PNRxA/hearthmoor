"""The Hearthmoor score.

Everything grows from one eight-bar theme: a rising fifth that steps up, looks around and walks home. Each
season sets it in its own key, mode and colours beside a tune of its own; night only half remembers it, and
war stretches it out over drums.
"""

from instruments import (
    BASS_LUTE,
    CELESTA,
    CHOIR,
    CHURCH_BELL,
    DRONE,
    DULCIMER,
    FIDDLE,
    FIELD_DRUM,
    FLUTE,
    FRAME_DRUM,
    HANDBELL,
    HARP,
    HORN,
    JINGLES,
    LOW_STRINGS,
    LUTE,
    RECORDER,
    SPICCATO,
    STRINGS,
    WAR_DRUM,
)
from score import Song

# Four bars ask, ending in the air on the second degree; four answer, climbing to the octave and home.
THEME = "1:1 5:1.5 6:.5 | 7:1 6:.5 5:.5 4:1 | 5:1.5 3:.5 1:1 | 2:3 | 1:1 5:1.5 6:.5 | 1':1.5 7:.5 6:1 | 7:.5 6:.5 4:1 2:1 | 1:3"
THEME_ORNATE = "1:1 5~:1.5 6:.5 | 7:1 6:.5 5:.5 4:1 | 5~:1 4:.5 3:.5 1:1 | 2:2 r:1 | 1:.5 3:.5 5:1.5 6:.5 | 1'~:1.5 7:.5 6:1 | 7:.5 6:.5 4:.5 3:.5 2:1 | 1:3"
THEME_CHORDS = "1 7 1 5 1 4 7 1"
THEME_CHORDS_WARM = "1 7 1 7 1 4 7 1"
# The same tune in four beats to the bar.
THEME_BROAD = "1:1 5:2 6:1 | 7:1 6:.5 5:.5 4:2 | 5:2 3:1 1:1 | 2:4 | 1:1 5:2 6:1 | 1':3 6:1 | 7:1 6:.5 5:.5 4:1 2:1 | 1:4"


def title():
    s = Song("title", "D4", "dorian", bpm=92, hall=2.1)
    harp = s.part("harp", HARP, -27, pan=-0.25, reverb=0.35)
    lute = s.part("lute", LUTE, -24, pan=0.15, role="melody")
    flute = s.part("flute", FLUTE, -23, pan=0.1, reverb=0.45, role="melody")
    fiddle = s.part("fiddle", FIDDLE, -24, pan=-0.2, reverb=0.4, role="melody")
    second = s.part("second flute", RECORDER, -30, pan=0.35, reverb=0.45)
    horn = s.part("horn", HORN, -25, pan=0.2, reverb=0.5, role="melody")
    dulcimer = s.part("dulcimer", DULCIMER, -31, pan=0.4)
    strings = s.part("strings", STRINGS, -28, reverb=0.45)
    choir = s.part("choir", CHOIR, -31, reverb=0.6)
    bass = s.part("bass", BASS_LUTE, -26, reverb=0.15)
    drone = s.part("drone", DRONE, -35, role="drone")
    drum = s.part("drum", FRAME_DRUM, -32, reverb=0.25, role="drums")

    hearth = s.section(THEME_CHORDS, 0.72)
    s.melody(hearth, lute, THEME, velocity=0.8)
    s.arpeggio(hearth, harp, "0 1 2 3 2 1 | 0 2 3 2 1 2")
    s.drone(hearth, drone)

    dawn = s.section(THEME_CHORDS_WARM, 0.85)
    s.melody(dawn, flute, THEME_ORNATE, octave=1)
    s.arpeggio(dawn, harp, "0 1 2 3 2 1 | 0 2 3 4 3 2")
    s.pads(dawn, strings, "F3", "E5")
    s.bass(dawn, bass, "R:3")
    s.drone(dawn, drone)
    s.drums(dawn, drum, "D..g.g|D..t..")

    fields = s.section("3 7 4 1 3 7 4 5", 0.95)
    tune = s.melody(
        fields, fiddle, "7:1.5 1':.5 7:1 | 4:2 7:1 | 6:1.5 7:.5 6:1 | 5:3 | 5:1 7:1 3':1 | 2':1.5 1':.5 7:1 | 1':1 6:1 4:1 | 5:3"
    )
    s.second_voice(second, tune, 0.8)
    s.arpeggio(fields, harp, "0 1 2 3 4 3 | 0 2 3 4 3 2")
    s.pads(fields, strings, "F3", "E5")
    s.bass(fields, bass, "R:2 5:1")
    s.drums(fields, drum, "D.tg.t|D.tgtg")

    crown = s.section(THEME_CHORDS, 1.0)
    tune = s.melody(crown, flute, THEME_ORNATE, octave=1, velocity=0.85)
    s.melody(crown, lute, THEME, velocity=0.7)
    s.second_voice(second, tune)
    s.arpeggio(crown, dulcimer, "0 2 3 2 4 2 | 1 2 3 4 3 2")
    s.arpeggio(crown, harp, "0 1 2 3 2 1")
    s.pads(crown, strings, "F3", "E5")
    s.bass(crown, bass, "R:2 5:1")
    s.drums(crown, drum, "D.tg.t|D.ttgt")

    hills = s.section("4 1 7 5 4 7 1 5", 0.95)
    s.melody(hills, horn, "6:1.5 7:.5 6:1 | 5:2 3:1 | 4:1.5 5:.5 7:1 | 5:3 | 6:1 1':1 2':1 | 2':1.5 1':.5 7:1 | 1':1.5 7:.5 5:1 | 5:3")
    s.pads(hills, choir, "A3", "F5")
    s.pads(hills, strings, "F3", "E5")
    s.arpeggio(hills, harp, "0 1 2 3 4 5 | 0 2 3 4 5 4")
    s.bass(hills, bass, "R:3")
    s.drums(hills, drum, "D....g|D..g.g")

    home = s.section(THEME_CHORDS, 0.95)
    tune = s.melody(home, fiddle, THEME, octave=1, velocity=0.8)
    s.melody(home, lute, THEME_ORNATE, velocity=0.75)
    s.second_voice(second, tune, 0.8)
    s.pads(home, choir, "A3", "F5", velocity=0.5)
    s.pads(home, strings, "F3", "E5")
    s.arpeggio(home, harp, "0 1 2 3 2 1 | 0 2 3 4 3 2")
    s.bass(home, bass, "R:2 5:1")
    s.drone(home, drone)
    s.drums(home, drum, "D.tg.t|D..g.t")
    return s


def spring():
    """Skipping and green: recorder and lute in a bright mixolydian G."""
    s = Song("spring", "G4", "mixolydian", bpm=126, rubato=0.03, hall=1.4)
    recorder = s.part("recorder", RECORDER, -23, pan=0.15, reverb=0.35, role="melody")
    second = s.part("second recorder", RECORDER, -29, pan=-0.35, reverb=0.4)
    lute = s.part("lute", LUTE, -25, pan=-0.2, role="melody")
    harp = s.part("harp", HARP, -27, pan=0.3)
    dulcimer = s.part("dulcimer", DULCIMER, -30, pan=-0.4)
    strings = s.part("strings", STRINGS, -31, reverb=0.45)
    bass = s.part("bass", BASS_LUTE, -26, reverb=0.12)
    drum = s.part("drum", FRAME_DRUM, -32, reverb=0.2, role="drums")
    jingles = s.part("jingles", JINGLES, -40, pan=0.3, role="drums")

    skip = "5:1 3:.5 4:.5 5:1 | 1':1 5:1 3:1 | 4:1 2:.5 3:.5 4:1 | 3:1 1:2 | 5:1 3:.5 4:.5 5:1 | 6:1 1':.5 6:.5 4:1 | 7:1 4:.5 3:.5 2:1 | 1:3"
    skip_chords = "1 1 7 1 1 4 7 1"
    brook = "1':1 6:.5 1':.5 6:1 | 5:1 3:1 5:1 | 4:1 6:.5 5:.5 4:1 | 2:3 | 1':1 6:.5 1':.5 2':1 | 3':1 1':1 5:1 | 4:1 2:.5 4:.5 7:1 | 1':3"

    a = s.section(skip_chords, 0.75)
    s.melody(a, lute, skip, velocity=0.8)
    s.arpeggio(a, harp, "0 . 2 . 3 . | 0 . 3 . 2 .", low="G2", voicing=("B3", "B4"))
    s.drums(a, drum, "D...g.")

    b = s.section(skip_chords, 0.9)
    s.melody(b, recorder, skip, octave=1)
    s.arpeggio(b, harp, "0 1 2 3 2 1", low="G2", voicing=("B3", "B4"))
    s.bass(b, bass, "R:2 5:1", low="G1")
    s.drums(b, drum, "D.t.t.|D.tgt.")

    c = s.section(THEME_CHORDS_WARM, 1.0)
    tune = s.melody(c, recorder, THEME_ORNATE, octave=1, velocity=0.8)
    s.second_voice(second, tune, 0.9)
    s.arpeggio(c, harp, "0 1 2 3 2 1 | 0 2 3 4 3 2", low="G2", voicing=("B3", "B4"))
    s.pads(c, strings, "G3", "E5")
    s.bass(c, bass, "R:2 5:1", low="G1")
    s.drums(c, drum, "D.t.t.|D.tgtg")
    s.drums(c, jingles, "..t.t.")

    d = s.section("4 1 4 7 4 1 7 1", 0.9)
    s.melody(d, lute, brook, velocity=0.8)
    s.arpeggio(d, dulcimer, "1 2 3 4 3 2 | 3 2 1 2 3 2", voicing=("B3", "B4"))
    s.pads(d, strings, "G3", "E5")
    s.bass(d, bass, "R:3", low="G1")
    s.drums(d, drum, "D..g..")

    e = s.section("4 1 4 7 4 1 7 1", 1.0)
    tune = s.melody(e, recorder, brook, octave=1, velocity=0.75)
    s.second_voice(second, tune)
    s.arpeggio(e, harp, "0 1 2 3 2 1", low="G2", voicing=("B3", "B4"))
    s.arpeggio(e, dulcimer, ". 2 . 3 . 4", voicing=("B3", "B4"))
    s.pads(e, strings, "G3", "E5")
    s.bass(e, bass, "R:2 5:1", low="G1")
    s.drums(e, drum, "D.t.t.|D.tgtg")
    s.drums(e, jingles, "..t.t.")

    f = s.section(THEME_CHORDS_WARM, 1.0)
    s.melody(f, recorder, THEME_ORNATE, octave=1, velocity=0.8)
    tune = s.melody(f, lute, THEME, velocity=0.75)
    s.second_voice(second, tune)
    s.arpeggio(f, dulcimer, "1 2 3 4 3 2", voicing=("B3", "B4"))
    s.arpeggio(f, harp, "0 1 2 3 2 1", low="G2", voicing=("B3", "B4"))
    s.pads(f, strings, "G3", "E5")
    s.bass(f, bass, "R:2 5:1", low="G1")
    s.drums(f, drum, "D.t.t.|D.tgtg")
    s.drums(f, jingles, "..t.t.")

    g = s.section(skip_chords, 0.8)
    s.melody(g, recorder, skip, octave=1, velocity=0.65)
    s.arpeggio(g, harp, "0 1 2 3 2 1", low="G2", voicing=("B3", "B4"))
    s.bass(g, bass, "R:3", low="G1")
    s.drums(g, drum, "D...g.")
    return s


def summer():
    """Long warm afternoons: dulcimer and fiddle over a drone, four easy beats to the bar."""
    s = Song("summer", "D4", "mixolydian", bpm=102, beats=4, rubato=0.04, hall=1.7)
    dulcimer = s.part("dulcimer", DULCIMER, -24, pan=0.2, reverb=0.35, role="melody")
    fiddle = s.part("fiddle", FIDDLE, -23, pan=-0.15, reverb=0.4, role="melody")
    flute = s.part("flute", FLUTE, -23, pan=0.1, reverb=0.45, role="melody")
    second = s.part("second flute", FLUTE, -29, pan=0.4, reverb=0.45)
    lute = s.part("lute", LUTE, -28, pan=-0.35)
    harp = s.part("harp", HARP, -28, pan=0.3)
    strings = s.part("strings", STRINGS, -29, reverb=0.45)
    bass = s.part("bass", BASS_LUTE, -26, reverb=0.12)
    drone = s.part("drone", DRONE, -34, role="drone")
    drum = s.part("drum", FRAME_DRUM, -31, reverb=0.2, role="drums")

    meadow = "5:1.5 6:.5 5:1 3:1 | 4:1.5 5:.5 4:1 2:1 | 4:1 6:1 1':1 6:1 | 5:3 r:1 | 5:1.5 6:.5 1':1 5:1 | 7:1.5 6:.5 4:1 2:1 | 1:1 4:1 6:.5 5:.5 4:1 | 1:4"
    meadow_chords = "1 7 4 1 1 7 4 1"
    strum = "0 1 23 1 0 2 13 2"

    a = s.section(meadow_chords, 0.8)
    s.melody(a, dulcimer, meadow, octave=1)
    s.arpeggio(a, lute, strum)
    s.drone(a, drone)
    s.drums(a, drum, "D...g...")

    b = s.section(THEME_CHORDS_WARM, 0.95)
    tune = s.melody(b, flute, THEME_BROAD, octave=1)
    s.second_voice(second, tune, 0.8)
    s.arpeggio(b, lute, strum)
    s.arpeggio(b, harp, "0 . 1 2 3 . 2 1")
    s.bass(b, bass, "R:2 5:2")
    s.pads(b, strings, "F#3", "E5")
    s.drums(b, drum, "D..gt.g.|D..gt.tg")

    c = s.section("4 1 7 1 4 1 5 7", 1.0)
    tune = s.melody(c, fiddle, "6:3 1':1 | 1':2 5:2 | 7:3 2':1 | 1':4 | 6:3 1':1 | 3':2 1':1 5:1 | 5:2 7:2 | 2':3 r:1")
    s.second_voice(second, tune, 0.8)
    s.arpeggio(c, harp, "0 1 2 3 4 3 2 1 | 0 2 3 4 5 4 3 2")
    s.arpeggio(c, lute, strum)
    s.pads(c, strings, "F#3", "E5")
    s.bass(c, bass, "R:3 5:1")
    s.drums(c, drum, "D..gt.g.")

    d = s.section(THEME_CHORDS_WARM, 1.0)
    tune = s.melody(d, fiddle, THEME_BROAD, octave=1, velocity=0.8)
    s.second_voice(second, tune)
    s.melody(d, dulcimer, THEME_BROAD, octave=1, velocity=0.6)
    s.arpeggio(d, lute, strum)
    s.arpeggio(d, harp, "0 1 2 3 2 3 2 1")
    s.pads(d, strings, "F#3", "E5")
    s.bass(d, bass, "R:1.5 5:.5 8:1 5:1")
    s.drone(d, drone)
    s.drums(d, drum, "D..gt.g.|D.tgt.tg")

    e = s.section(meadow_chords, 0.85)
    s.melody(e, flute, meadow, octave=1, velocity=0.7)
    s.arpeggio(e, harp, "0 1 2 3 2 3 2 1")
    s.arpeggio(e, lute, strum)
    s.pads(e, strings, "F#3", "E5", velocity=0.45)
    s.bass(e, bass, "R:4")
    s.drone(e, drone)
    s.drums(e, drum, "D..g..g.")
    return s


def autumn():
    """Falling leaves and full barns: fiddle over lute in A dorian."""
    s = Song("autumn", "A3", "dorian", bpm=82, hall=2.0, rubato=0.07)
    fiddle = s.part("fiddle", FIDDLE, -22, pan=-0.1, reverb=0.45, role="melody")
    lute = s.part("lute", LUTE, -26, pan=0.25)
    lead_lute = s.part("lead lute", LUTE, -24, pan=0.05, role="melody")
    flute = s.part("flute", FLUTE, -24, pan=0.2, reverb=0.5, role="melody")
    second = s.part("low fiddle", FIDDLE, -29, pan=-0.4, reverb=0.4)
    harp = s.part("harp", HARP, -28, pan=-0.3, reverb=0.4)
    strings = s.part("strings", STRINGS, -28, reverb=0.45)
    bass = s.part("bass", BASS_LUTE, -26, reverb=0.15)
    drone = s.part("drone", DRONE, -36, role="drone")
    drum = s.part("drum", FRAME_DRUM, -36, reverb=0.3, role="drums")
    low = dict(low="A2", voicing=("G3", "G4"))

    leaves = "5:1.5 4:.5 3:1 | 2:2 5,:1 | 1:1 4:1 6:1 | 5:3 | 7:1.5 6:.5 5:1 | 4:2 2:1 | 2:1.5 1:.5 7,:1 | 1:3"
    leaves_chords = "1 5 4 1 3 7 5 1"

    a = s.section(leaves_chords, 0.8)
    s.melody(a, fiddle, leaves, octave=1, velocity=0.7)
    s.arpeggio(a, lute, "0 1 2 3 2 1 | 0 2 1 3 2 1", **low)
    s.drone(a, drone)

    b = s.section(THEME_CHORDS, 0.9)
    s.melody(b, lead_lute, THEME_ORNATE, octave=1, velocity=0.8)
    s.arpeggio(b, harp, "0 . 2 . 3 . | 0 . 1 2 3 2", **low)
    s.pads(b, strings, "E3", "C5")
    s.bass(b, bass, "R:3", low="A1")
    s.drums(b, drum, "D....g")

    c = s.section("1 7 3 4 1 3 7 1", 0.95)
    tune = s.melody(
        c, flute, "1':2 7:1 | 7:1.5 6:.5 4:1 | 5:2 3:1 | 4:3 | 3:1 5:1 1':1 | 7:1.5 6:.5 5:1 | 4:1 3:.5 2:.5 7,:1 | 1:3", octave=1, velocity=0.7
    )
    s.second_voice(second, tune, 0.9)
    s.arpeggio(c, lute, "0 1 2 3 2 1", **low)
    s.arpeggio(c, harp, ". . 3 . 4 .", **low)
    s.pads(c, strings, "E3", "C5")
    s.bass(c, bass, "R:2 5:1", low="A1")
    s.drums(c, drum, "D..g.g")

    d = s.section(leaves_chords, 1.0)
    tune = s.melody(d, fiddle, leaves, octave=1, velocity=0.85)
    s.second_voice(second, tune)
    s.arpeggio(d, lute, "0 1 2 3 2 1 | 0 2 3 4 3 2", **low)
    s.arpeggio(d, harp, "0 . 3 . 5 .", **low)
    s.pads(d, strings, "E3", "C5")
    s.bass(d, bass, "R:2 5:1", low="A1")
    s.drums(d, drum, "D..g.g|D.tg.g")

    e = s.section(THEME_CHORDS, 0.9)
    s.melody(e, fiddle, THEME, octave=1, velocity=0.75)
    s.melody(e, flute, "r:3 | r:3 | r:3 | r:1 5:1 7:1 | r:3 | r:3 | 4:1.5 3:.5 2:1 | 1:3", octave=1, velocity=0.55)
    s.arpeggio(e, lute, "0 1 2 3 2 1", **low)
    s.pads(e, strings, "E3", "C5", velocity=0.5)
    s.bass(e, bass, "R:3", low="A1")
    s.drone(e, drone)
    return s


def winter():
    """Snow light: bells, slow harp and a quiet choir in A aeolian."""
    s = Song("winter", "A3", "aeolian", bpm=69, hall=2.8, rubato=0.06)
    bells = s.part("bells", HANDBELL, -24, pan=0.15, reverb=0.55, role="melody")
    celesta = s.part("celesta", CELESTA, -32, pan=-0.35, reverb=0.55)
    harp = s.part("harp", HARP, -26, pan=-0.2, reverb=0.45)
    flute = s.part("flute", FLUTE, -24, pan=0.05, reverb=0.55, role="melody")
    choir = s.part("choir", CHOIR, -29, reverb=0.65)
    strings = s.part("strings", STRINGS, -28, reverb=0.5)
    bass = s.part("bass", BASS_LUTE, -28, reverb=0.2)
    drone = s.part("drone", DRONE, -37, role="drone")
    low = dict(low="A2", voicing=("G3", "A4"))

    snow = "5:2 3:1 | 1':2 6:1 | 7:1.5 6:.5 5:1 | 4:3 | 5:1 1':2 | 3':2 1':1 | 2':1.5 1':.5 7:1 | 1':3"
    snow_chords = "1 6 3 7 1 6 7 1"

    a = s.section(snow_chords, 0.75)
    s.melody(a, bells, snow, octave=1, velocity=0.7)
    s.arpeggio(a, harp, "0 1 2 3 . . | 0 2 3 . 2 .", **low)
    s.pads(a, choir, "A3", "E5", velocity=0.45)
    s.drone(a, drone)

    b = s.section(THEME_CHORDS, 0.9)
    s.melody(b, flute, THEME, octave=1, velocity=0.7)
    s.arpeggio(b, harp, "0 1 2 3 2 1", **low)
    s.arpeggio(b, celesta, ". . 5 . . 4 | . . 6 . 5 .", **low)
    s.pads(b, strings, "E3", "C5")
    s.bass(b, bass, "R:3", low="A1")

    c = s.section(snow_chords, 1.0)
    s.melody(c, bells, snow, octave=1, velocity=0.75)
    s.melody(c, flute, "r:3 | 1':2 r:1 | r:3 | 4:1.5 5:.5 7:1 | r:3 | 6:1.5 7:.5 1':1 | 7:3 | 1':3", octave=1, velocity=0.55)
    s.arpeggio(c, harp, "0 1 2 3 4 3 | 0 2 3 4 3 2", **low)
    s.pads(c, choir, "A3", "E5")
    s.pads(c, strings, "E3", "C5")
    s.bass(c, bass, "R:3", low="A1")

    d = s.section(THEME_CHORDS, 0.85)
    s.melody(d, bells, THEME, octave=2, velocity=0.6)
    s.melody(d, flute, "1:3 | r:3 | r:3 | r:3 | 1:3 | r:3 | 4:2 2:1 | 1:3", octave=1, velocity=0.5)
    s.arpeggio(d, harp, "0 1 2 3 . .", **low)
    s.pads(d, choir, "A3", "E5", velocity=0.5)
    s.drone(d, drone)
    s.bass(d, bass, "R:3", low="A1")
    return s


def night():
    """The theme half remembered by a harp, with long gaps for the crickets."""
    s = Song("night", "D4", "dorian", bpm=60, hall=3.0, rubato=0.08)
    harp = s.part("harp", HARP, -24, pan=-0.1, reverb=0.5, role="melody")
    low_harp = s.part("low harp", HARP, -27, pan=-0.3, reverb=0.45)
    flute = s.part("flute", FLUTE, -25, pan=0.25, reverb=0.65, role="melody")
    celesta = s.part("celesta", CELESTA, -35, pan=0.4, reverb=0.6)
    strings = s.part("strings", STRINGS, -29, reverb=0.55)
    drone = s.part("drone", DRONE, -34, role="drone")

    dream = "1:1 5:2 | r:3 | 4:1 7:2 | r:3 | 1:1 6:2 | 1':1.5 7:.5 6:1 | 5:3 | r:3"
    dream_chords = "1 1 7 7 4 4 1 1"

    a = s.section(dream_chords, 0.8)
    s.melody(a, harp, dream, octave=1, velocity=0.65)
    s.arpeggio(a, low_harp, "0 . 1 . 2 . | . . 3 . . .", ring=3)
    s.drone(a, drone)
    s.pads(a, strings, "F3", "D5", velocity=0.4)

    b = s.section(THEME_CHORDS, 0.95)
    s.melody(b, harp, "1:1 5:2 | 7:1 6:.5 5:.5 4:1 | 5:2 r:1 | 2:3 | 1:1 5:2 | 1':3 | 7:1 4:1 2:1 | 1:3", octave=1, velocity=0.7)
    s.melody(b, flute, "r:3 | r:3 | r:3 | r:1 5:1 7:1 | 1':3 | r:3 | r:3 | r:3", octave=0, velocity=0.5)
    s.arpeggio(b, low_harp, "0 . 1 2 . . | 0 . 2 . 3 .", ring=3)
    s.pads(b, strings, "F3", "D5", velocity=0.5)

    c = s.section(dream_chords, 0.85)
    s.melody(c, flute, dream, octave=1, velocity=0.6)
    s.arpeggio(c, low_harp, "0 . 1 . 2 . | . . 3 . 2 .", ring=3)
    s.arpeggio(c, celesta, ". . . . . . | . . 4 . 5 6", ring=2)
    s.pads(c, strings, "F3", "D5", velocity=0.45)
    s.drone(c, drone)
    return s


def war():
    """Drums, low strings and the theme as a horn call in D aeolian."""
    s = Song("war", "D4", "aeolian", bpm=122, beats=4, rubato=0.0, hall=1.9)
    horn = s.part("horn", HORN, -22, pan=0.1, reverb=0.45, role="melody")
    fiddles = s.part("fiddles", FIDDLE, -26, pan=-0.25, reverb=0.4, role="melody")
    pulse = s.part("pulse", SPICCATO, -25, pan=-0.1, reverb=0.25)
    low = s.part("low strings", LOW_STRINGS, -26, pan=0.15, reverb=0.35)
    choir = s.part("choir", CHOIR, -28, reverb=0.6)
    war_drum = s.part("war drum", WAR_DRUM, -24, reverb=0.3, role="drums")
    field_drum = s.part("field drum", FIELD_DRUM, -33, pan=0.3, reverb=0.3, role="drums")
    frame = s.part("frame drum", FRAME_DRUM, -30, pan=-0.35, reverb=0.25, role="drums")
    drone = s.part("drone", DRONE, -35, role="drone")

    march = "1 1 6 7 1 1 4 5"
    gallop = "R:.5 R:.5 5:.5 R:.5 8:.5 R:.5 5:.5 3:.5"
    call = "1:3 1:1 | 5:4 | 6:3 5:1 | 4:4 | 1:3 1:1 | 5:4 | 1':3 6:1 | 5:4"

    a = s.section(march, 0.75)
    s.bass(a, pulse, gallop)
    s.drone(a, drone, octave=-2)
    s.drums(a, war_drum, "D.....D.|D...D.D.")
    s.drums(a, frame, "..g.t.gg")

    b = s.section(march, 0.85)
    s.melody(b, horn, call, velocity=0.7)
    s.bass(b, pulse, gallop)
    s.bass(b, low, "R:4")
    s.drums(b, war_drum, "D.....D.|D...D.D.")
    s.drums(b, frame, "..g.t.gg")
    s.drums(b, field_drum, "....t...|....t.gg")

    c = s.section(THEME_CHORDS, 1.0)
    s.melody(c, horn, THEME_BROAD, velocity=0.85)
    s.bass(c, pulse, gallop)
    s.bass(c, low, "R:4")
    s.pads(c, choir, "A3", "F5")
    s.drums(c, war_drum, "D..D..D.|D..DD.D.")
    s.drums(c, field_drum, "g.t.g.tt|g.t.gttt")
    s.drums(c, frame, "..t...t.")

    d = s.section("6 7 1 1 6 7 5 5", 0.7)
    s.pads(d, choir, "A3", "F5", velocity=0.7)
    s.melody(d, fiddles, "3':4 | 2':4 | 1':3 7:1 | 5:4 | 3':3 1':1 | 2':2 4':2 | 2':4 | 7:4", velocity=0.7)
    s.bass(d, low, "R:4")
    s.bass(d, pulse, "R:.5 r:.5 r:.5 R:.5 r:2")
    s.drums(d, war_drum, "D.......|D.....g.|D.......|D...g.g.|D.......|D...g.g.|D.g.D.g.|DgDgDDDD")
    s.drums(d, field_drum, "........|........|........|........|........|........|g.g.g.g.|gggggttt")

    e = s.section(THEME_CHORDS, 1.0)
    s.melody(e, horn, THEME_BROAD, velocity=0.9)
    s.melody(e, fiddles, THEME_BROAD, octave=1, velocity=0.85)
    s.bass(e, pulse, gallop)
    s.bass(e, low, "R:4")
    s.pads(e, choir, "A3", "F5")
    s.drums(e, war_drum, "D..D..D.|D..DD.D.")
    s.drums(e, field_drum, "g.t.g.tt|g.t.gttt")
    s.drums(e, frame, "..t...t.")
    return s


def age_up():
    """A new age: the theme's opening leap, crowned with bells."""
    s = Song("age_up", "D4", "mixolydian", bpm=112, beats=4, loop=False, rubato=0.03, hall=2.4, lufs=-16, tail=2.0)
    horn = s.part("horn", HORN, -20, reverb=0.45, role="melody")
    flute = s.part("flute", FLUTE, -26, pan=0.2, reverb=0.5, role="melody")
    strings = s.part("strings", STRINGS, -25, reverb=0.45)
    choir = s.part("choir", CHOIR, -26, reverb=0.6)
    harp = s.part("harp", HARP, -27, pan=-0.3, reverb=0.45)
    bells = s.part("bells", CHURCH_BELL, -26, pan=0.25, reverb=0.5)
    low = s.part("low strings", LOW_STRINGS, -25, reverb=0.35)
    drum = s.part("drum", WAR_DRUM, -26, reverb=0.35, role="drums")

    a = s.section("1 7 1", 1.0)
    line = "1:1 5:2 6:1 | 7:2 2':2 | 3':4"
    s.melody(a, horn, line, velocity=0.9)
    s.melody(a, flute, line, octave=1, velocity=0.8)
    s.pads(a, strings, "F#3", "E5", velocity=0.8)
    s.pads(a, choir, "A3", "F#5", velocity=0.8)
    s.bass(a, low, "R:4")
    s.arpeggio(a, harp, "0 1 2 3 4 5 6 5", ring=3)
    s.arpeggio(a, bells, "1 . . . . . . .", ring=4)
    s.drums(a, drum, "D.....DD|D...DDDD|D.......")
    s.run(harp, 7, range(1, 15), 1 / 14)
    return s


def wonder():
    """A wonder stands complete: the broadest, brightest statement of the theme."""
    s = Song("wonder", "D4", "mixolydian", bpm=116, beats=4, loop=False, rubato=0.04, hall=2.8, lufs=-16, tail=2.2)
    horn = s.part("horn", HORN, -20, reverb=0.5, role="melody")
    flute = s.part("flute", FLUTE, -26, pan=0.2, reverb=0.5, role="melody")
    fiddle = s.part("fiddle", FIDDLE, -26, pan=-0.2, reverb=0.45, role="melody")
    strings = s.part("strings", STRINGS, -25, reverb=0.45)
    choir = s.part("choir", CHOIR, -23, reverb=0.65)
    harp = s.part("harp", HARP, -27, pan=-0.35, reverb=0.45)
    bells = s.part("bells", CHURCH_BELL, -25, pan=0.3, reverb=0.5)
    small_bells = s.part("small bells", HANDBELL, -29, pan=-0.2, reverb=0.55)
    low = s.part("low strings", LOW_STRINGS, -25, reverb=0.35)
    drum = s.part("drum", WAR_DRUM, -25, reverb=0.4, role="drums")

    a = s.section("1 4 7 1", 1.0)
    line = "1:1 5:3 | 6:2 1':2 | 2':3 7:1 | 3':4"
    s.melody(a, horn, line, velocity=0.95)
    s.melody(a, fiddle, line, octave=1, velocity=0.8)
    s.melody(a, flute, line, octave=1, velocity=0.8)
    s.pads(a, strings, "F#3", "E5", velocity=0.85)
    s.pads(a, choir, "A3", "F#5", velocity=0.9)
    s.bass(a, low, "R:4")
    s.arpeggio(a, harp, "0 1 2 3 4 5 6 5", ring=3)
    s.arpeggio(a, small_bells, "4 . 5 . 6 . 5 .", ring=3)
    s.arpeggio(a, bells, "1 . . . . . . .", ring=4)
    s.drums(a, drum, "D.....DD|D...D.DD|D..DDDDD|D.......")
    s.run(harp, 11, range(1, 15), 1 / 14)
    return s


def defeat():
    """The hearth goes cold: the theme turned downwards, fiddle over a tolling bell."""
    s = Song("defeat", "D4", "aeolian", bpm=80, loop=False, rubato=0.08, hall=2.8, lufs=-16.5, tail=2.4)
    fiddle = s.part("fiddle", FIDDLE, -21, reverb=0.5, role="melody")
    strings = s.part("strings", STRINGS, -25, reverb=0.5)
    low = s.part("low strings", LOW_STRINGS, -26, reverb=0.4)
    bell = s.part("bell", CHURCH_BELL, -29, pan=0.2, reverb=0.6)
    drum = s.part("drum", WAR_DRUM, -30, reverb=0.4, role="drums")

    a = s.section("1 4 5 1", 0.85)
    s.melody(a, fiddle, "5:1.5 4:.5 3:1 | 4:2 1:1 | 2:2 7,:1 | 1:3", velocity=0.8)
    s.pads(a, strings, "F3", "D5", velocity=0.6)
    s.bass(a, low, "R:3")
    s.arpeggio(a, bell, "0 . . . . .", low="D3", ring=3)
    s.drums(a, drum, "D.....")
    return s


def raiders():
    """Smoke on the horizon: two low calls over a gathering drum."""
    s = Song("raiders", "D4", "aeolian", bpm=100, beats=4, loop=False, rubato=0.02, hall=2.4, lufs=-16.5, tail=2.0)
    horn = s.part("horn", HORN, -20, reverb=0.5, role="melody")
    strings = s.part("strings", STRINGS, -25, reverb=0.4)
    low = s.part("low strings", LOW_STRINGS, -23, reverb=0.35)
    drum = s.part("drum", WAR_DRUM, -21, reverb=0.35, role="drums")

    a = s.section("1 7 1", 0.95)
    s.melody(a, horn, "1,:1 5,:3 | 7,:1 4:3 | 1:4", velocity=0.9)
    s.pads(a, strings, "F3", "D5", velocity=0.7)
    s.bass(a, low, "R:4")
    s.drums(a, drum, "D...D.D.")
    return s


# Loops, then stingers, with the volume and mood the game's manifest reports.
SONGS = {
    "title": (title, "warm"),
    "spring": (spring, "bright"),
    "summer": (summer, "sunny"),
    "autumn": (autumn, "wistful"),
    "winter": (winter, "still"),
    "night": (night, "sparse"),
    "war": (war, "tense"),
    "age_up": (age_up, "stinger"),
    "wonder": (wonder, "stinger"),
    "defeat": (defeat, "stinger"),
    "raiders": (raiders, "stinger"),
}
# Ids that have a recording of their own only in the studio layer borrow one here: id to (song, mood).
BORROWED = {"naval": ("war", "naval"), "peace": ("age_up", "stinger"), "ending": ("title", "stinger")}
