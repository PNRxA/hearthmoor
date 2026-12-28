# Audio

Hearthmoor has two layers of audio.

| Folder | Made by | Licence |
| --- | --- | --- |
| `game/assets/audio` | code, with `tools/audio/build.py` | MIT, like the rest of the repository |
| `game/assets/audio_studio` | ElevenLabs, with `tools/audio/studio.py` | not MIT, see below |

The first is complete by itself. The second replaces some of it: each has a `manifest.json`, and an id in the studio
manifest wins over the same id in the base one. If the folder, an id or a file is missing, the synthesised sound plays.
`game/ui/sound.gd` does the merging. Interface sounds are synthesised only.

Some music and background sound exists only in the studio layer, with nothing synthesised underneath: `people_aldermoor`,
`people_sunhaven`, `people_frostvale`, `people_rivermark`, `people_ironhold`, `people_starfall`, `journey`, `faith`,
`disaster`, `forest`, `desert`, `snowfield`, `market` and `harbour`. Without them the game goes on with the seasons and the
other surroundings.

## How music is chosen

An id in a manifest has either one `file` or several `tracks`. The studio layer has two pieces or more for every season,
for night and for war, and `early` and `late`, which join every season in the first two and the last two ages.

A day lasts 90 seconds, so music does not follow every dusk. `sound.gd` lets a calm piece play to its end, leaves 20 to
60 seconds to the surroundings, and only then picks the next by what the world is like. Night takes one turn at most, and
war or `naval` two, before another mood gets one. Within an id the pieces heard longest ago are preferred. Only the
title, `naval`, `war` and `disaster` start at once, and in this order the first one wins. When its reason is over, the piece
is led out.

`disaster` is for a danger with something of ours in its path, from 20 seconds before it breaks loose until 30 seconds after
its end (`wild_watch.gd`). An early warning, or the trouble of a neighbour, does not change the music.

Asides are calm pieces of our own realm, mixed in between the others. `Soundscape.OFTEN` in `game/ui/hud/soundscape.gd` says
how often:

| Id | When | At most |
| --- | --- | --- |
| `people_<culture>` | always | one calm piece in 3 |
| `journey` | heroes of ours are on an expedition | one in 6 |
| `faith` | our realm founded a faith, or a town of ours keeps one | one in 9 |

Two asides never follow each other, so season and night always keep at least half of the calm pieces. There are none while
something urgent goes on.

Pieces with `"loop": false` end by themselves. The others go round, from `loop_from` seconds after the first pass, and are
led out after two and a half minutes. `ages` limits a piece to a span of ages, counted from 0.

## How the surroundings are chosen

Every four seconds `Soundscape.layers` decides what is heard, from what the camera shows (`WorldView.earshot`). There are four
layers at most, and they fade.

- Rain, winter wind, birds or crickets are always there.
- One kind of land: `forest` for woods, `desert` for sand, `snowfield` for snow and tundra. It begins at a
  quarter of the view and grows with its share. Birds, crickets and the winter wind step back for it.
- `harbour` for a dock, shipyard or fishery, and `waves` for water. `market` for a market or trading post, and `town_bustle`
  for a town hall of ours, both by day only. Harbours and markets are quieter towards the edge of the view.

## Short pieces

`Sound.sting(id)` plays a short piece over the music: `age_up`, `wonder`, `defeat`, `raiders`, `peace`, and `ending`, which
is a whole theme and ends early with `Sound.hush_sting()`. In the synthesised layer `naval`, `peace` and `ending` borrow
other pieces.

`night.ogg` is a recorded drone with notes of our own harp (`instruments.py`) laid over it.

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
python3 tools/audio/studio.py --generate summer --limit 1500 --minutes 2
python3 tools/audio/studio.py --seams summer                           # possible loop points
python3 tools/audio/studio.py --master                                 # cut, loop, level and encode; free
python3 tools/audio/studio.py --verify --report /tmp/studio            # measure, and draw spectrograms
python3 tools/audio/studio.py --zip                                    # a backup in dist/
```

- Prompts and cuts are data in `tools/audio/studio_prompts.py`. Raw downloads stay in `dist/studio_raw`, which git ignores,
  and are never asked for twice. To redo one, delete its raw file. Without the raw files, `--master` leaves the finished
  ones alone.
- `--limit` caps the credits of one run and `--keep` the credits the account must have left. Music also needs `--minutes`,
  because every plan limits the minutes of music a month (250 on Creator), shared by everything on the account.
- On the Creator plan music costs about 14 credits a second and effects about 11 (December 2026). On Starter music cost 30.
- The title track was made from the prompt `TITLE`. A 30-second excerpt is uploaded once and guides the other tracks, so
  they share its instruments and theme.
- `guide` in the prompts sets which part of that excerpt steers a track. The whole of it also hands down its opening
  phrase, and its drum pulse, so quiet pieces go without.
- `PLAYLISTS` in the prompts says which pieces serve which id. To add one, describe it in `MUSIC` and list it there.
- To try a piece again, move its raw file to `dist/studio_raw/takes` and generate it anew. Keep the better one.
- `--zip` also packs the raw downloads, which `--master` needs.

Nothing measures whether it sounds good. Listen before you commit, and commit only final versions, because git keeps every
one for ever. Levels: music -18 LUFS, stingers -16.5, ambience -28; effects match the synthesised ones.
