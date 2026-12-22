# Audio

Hearthmoor has two layers of audio.

| Folder | Made by | Licence |
| --- | --- | --- |
| `game/assets/audio` | code, with `tools/audio/build.py` | MIT, like the rest of the repository |
| `game/assets/audio_studio` | ElevenLabs, with `tools/audio/studio.py` | not MIT, see below |

The first is complete by itself. The second replaces some of it: each has a `manifest.json`, and an id in the studio
manifest wins over the same id in the base one. If the folder, an id or a file is missing, the synthesised sound plays.
`game/ui/sound.gd` does the merging. Interface sounds are synthesised only.

Several ids may name the same file. Spring and summer share `bright.ogg`; the music plays straight on when one gives way
to the other. `loop_from` in the manifest is the second a track returns to after its first pass, so its opening is heard
once. `night.ogg` is a recorded drone with notes of our own harp (`instruments.py`) laid over it.

A new sound effect needs a synthesised version in `tools/audio/sfx.py`, so that the game is complete without this folder,
and may then get a studio version in `studio_prompts.py`.

## Licence of the studio audio

Everything in `game/assets/audio_studio` was generated with ElevenLabs. It is not covered by the repository's MIT licence
and may not be reused outside Hearthmoor. If you fork the project, delete the folder or replace it with audio you
generated yourself. Exported games carry the same note as `LICENSE-AUDIO.md`.

ElevenLabs' terms apply to whoever generates the audio. Read the current
[music terms](https://elevenlabs.io/music-terms) and the terms for sound effects before you publish anything made with it.

## Generating it

You need an ElevenLabs plan with API access, Python with numpy, and ffmpeg. The key is read from `ELEVENLABS_API_KEY` and
is never printed.

```sh
python3 tools/audio/studio.py                                          # dry run: what is missing, and its cost
python3 tools/audio/studio.py --generate chop --limit 100              # spends credits
python3 tools/audio/studio.py --generate summer --limit 3000 --minutes 2
python3 tools/audio/studio.py --seams summer                           # possible loop points
python3 tools/audio/studio.py --master                                 # cut, loop, level and encode; free
python3 tools/audio/studio.py --verify --report /tmp/studio            # measure, and draw spectrograms
python3 tools/audio/studio.py --zip                                    # a backup in dist/
```

- Prompts and cuts are data in `tools/audio/studio_prompts.py`. Raw downloads stay in `dist/studio_raw`, which git ignores,
  and are never asked for twice. To redo one, delete its raw file. Without the raw files, `--master` leaves the finished
  ones alone.
- `--limit` caps the credits of one run and `--keep` the credits the account must have left. Music also needs `--minutes`,
  because the Starter plan allows 30 minutes of music downloads a month, shared by everything on the account.
- Music costs about 30 credits a second and effects about 10 (December 2026).
- The title track was made from the prompt `TITLE`. A 30-second excerpt is uploaded once and guides the other tracks, so
  they share its instruments and theme.
- `guide` in the prompts sets which part of that excerpt steers a track. The whole of it also hands down its opening
  phrase, and its drum pulse, so quiet pieces go without.
- Prompts for separate spring, summer and autumn tracks are ready. Once generated and mastered, a season's own track takes
  over from the shared one by itself.
- `--zip` also packs the raw downloads, which `--master` needs.

Nothing measures whether it sounds good. Listen before you commit, and commit only final versions, because git keeps every
one for ever. Levels: music -18 LUFS, stingers -16.5, ambience -28; effects match the synthesised ones.
