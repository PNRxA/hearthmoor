# Audio

Hearthmoor's own music and sound is synthesised here, so it is original and free of licences. `studio.py`,
`studio_prompts.py` and `looping.py` make a second, optional set with ElevenLabs, which has a licence of its own: see
[docs/AUDIO.md](../../docs/AUDIO.md).

```sh
python3 tools/audio/build.py                 # everything, then verify (about two minutes)
python3 tools/audio/build.py spring hammer   # just these
python3 tools/audio/build.py --verify-only --report /tmp/audio   # check files, draw spectrograms
```

Needs Python 3.11+, numpy and ffmpeg; Pillow too for `--report`.

| File | Holds |
| --- | --- |
| `theory.py` | modes, the scale-degree melody notation, voice leading, harmony checks |
| `score.py` | `Song`, `Part`, `Section`: writing parts, proof-reading them, rendering and mixing |
| `songs.py` | the compositions |
| `instruments.py` | plucked strings, winds, bows, choir, bells, drums |
| `dsp.py` | filters, reverb, loudness, limiter, file output |
| `ambience.py`, `sfx.py` | background beds and sound effects |
| `verify.py` | loudness, peaks, offsets, loop points, lengths and total size |

Melodies are scale degrees with lengths, `1:1 5:1.5 6:.5 | 1':3`, so the theme can move between keys and modes.
A build stops if any part leaves its key, or if a strong beat holds a note outside the chord.

Loops are rendered on a circular timeline: tails and reverb past the end wrap to the start. The game must
turn looping on for entries with `"loop": true` in the manifest (`AudioStreamOggVorbis.loop`).
