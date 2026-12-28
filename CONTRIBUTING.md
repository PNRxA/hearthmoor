# Contributing

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) first. The most important rule in it: the server decides everything, and
the client only shows and predicts looks.

## Toolchain

| Tool | Version | For |
|---|---|---|
| Rust | 1.100.1 | everything; `rust-toolchain.toml` pins it and rustup installs it by itself. Keep the version in `Dockerfile` the same |
| Godot | 4.7, standard build | running the game; continuous integration uses 4.7.2 |
| Python | 3.13 with `tools/art/requirements.txt` | drawing art |
| ffmpeg, plus numpy for Python | | composing sound, see [tools/audio/README.md](tools/audio/README.md) |

You only need Python and ffmpeg to change art or sound: the results are committed.

## Commands

```sh
scripts/run.sh --release                     # build, import and start the game
scripts/build.sh                             # only the native library, into game/bin
cargo test --release --workspace             # the simulation and server tests are slow without --release
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings

# the native client against its own server, without a window
scripts/build.sh --release
godot --headless --path game --import
godot --headless --path game --script res://tests/smoke.gd
godot --headless --path game --script res://tests/ui.gd      # opens every window of the interface
godot --headless --path game --script res://tests/pad.gd     # plays with a gamepad, and visits every window by focus alone

scripts/online.sh                                            # two games meet with a code, through a server on this computer
scripts/flood.sh                                             # a hostile server tries to freeze the game; takes half an hour, so only when it matters

python3 tools/art/build.py                   # draw every atlas, or name some: build.py ui title
python3 tools/art/check.py                   # is the committed art up to date?
python3 tools/licences/build.py              # licence notices to ship, after any change to Cargo.lock

cargo run --release -p hm-sim --example balance -- 1 60 5       # seed, minutes, computer realms
cargo run --release -p hm-sim --example stress                  # how long a tick takes
scripts/bench.sh size=512                                       # what a frame costs in a crowded world, see game/tests/bench.gd
cargo run --release -p hm-server --example bots -- --bots 16    # load test, starts its own server
```

Please make sure that the formatter, clippy, the tests, the smoke test and the interface test pass before opening a pull request. The same
checks run there.

## Adding content

All content lives in `crates/content/src`. Each kind is an enum in a `kinds!` block and a table of definitions. **Both must
have the same order**, since the enum's position is the index into the table. The length is checked when compiling, the
order is not. The id in the `kinds!` line names the art, so it must not change later.

The interface needs no work: menus, tooltips and the technology tree are filled from these tables.

Add new entries where they belong in the order, and then bump the versions [described below](#versions).

### A building

1. `building.rs`: add it to `BuildingKind` and at the same place to the table in `def()`. Wonders stay at the end.
2. If it needs a rule of its own, add that to `crates/sim`. Recipes, services, storage, training and upkeep come from the
   table.
3. `crates/sim/src/ai/plan.rs`: tell computer realms when to want it. Otherwise they never build it.
4. Sprite: a function in the fitting `tools/art/buildings_*.py`, passed to `emit(atlas, "b/<id>", ...)` in that file's
   `add`. Colours come from `palette.py` only; anything else stops the build.
5. Icon: an entry in `buildings()` in `tools/art/ui_icons_works.py`. The build stops if one is missing.
6. Run `python3 tools/art/build.py buildings ui`, look at the result in the game by day and by night, and commit the atlases.
7. Tests: extend the spot checks in `crates/content/src/tests.rs`, and add one to `crates/sim/src/tests.rs` for new rules.

### A unit

As above, with these differences: the table is in `unit.rs`, and a unit is `trainable` exactly when some building lists it
in `trains` (a test checks this). People are drawn in `cast()` in `tools/art/units_people.py`, mounts and engines in
`units_mounts.py`, ships in `units_ships.py`, icons in `units()` in `ui_icons_works.py` and `ui_icons_sea.py`. Then build `units ui`. Computer realms choose their troops in
`crates/sim/src/ai/army.rs` and their ships in `ai/sea.rs`. A ship must also be listed in `UnitKind::is_ship`.

### A technology

1. `tech.rs`: add it to `Tech` within its age, and to the table at the same place. It may only require technologies of the
   same or an earlier age.
2. `crates/sim/src/ai/realm.rs`: add it to `STUDIES`, the order in which computer realms prefer to learn. The compiler
   insists.
3. Icon: `techs()` in `tools/art/ui_icons_ideas.py`, then build `ui`.
4. If the age now has more technologies, look at `Age::techs_needed` again.

### A dilemma

1. `civ.rs` in `crates/content`: add it to `Dilemma` and to the table, in the same place. The last option must cost nothing.
2. `crates/sim/src/stories.rs`: when it fits (`story_fits`), what each option costs (`price`) and does (`story`), whom it is about
   (`cast`) and, if an answer has a sequel, `sequel` and `is_sequel`. A mood that lasts is a `TempKind` in `mods.rs`.
3. `crates/sim/src/ai/life.rs`: what bold and careful rulers answer, in `story_choice`.
4. Vignette: a function in `tools/art/ui_scenes_more.py`, named after the id. Icon: `dilemma` in `ui_icons_life.py`. Build `ui`.

### A governor trait, a town project or a great deed

Tables in `governor.rs`, `focus.rs` and `legacy.rs` of `crates/content`, icons in `tools/art/ui_icons_life.py`. A trait also
needs a value in `hire` in `crates/sim/src/ai/life.rs`, a deed a measure in `deed_progress` in `crates/sim/src/deeds.rs`.

### A faith, a tenet or an errand

Tables in `faith.rs` and `agent.rs` of `crates/content`, icons in `tools/art/ui_icons_belief.py`. A faith also needs a colour in
`crates/client/src/belief.rs` and a standard in `tools/art/fx_faith.py`. A tenet with a rule beyond numbers is applied in
`crates/sim/src/faith.rs`, and rulers weigh it in `tenets` in `crates/sim/src/ai/belief.rs`. An errand is carried out in `succeed` in
`crates/sim/src/agents.rs`, and rulers weigh it in `errand` in the same `ai/belief.rs`. The errand done at home stays last.

### Something people say, become known for or read in the gazette

All of it is in `crates/content/src/folk`: thoughts in `thoughts.rs`, jobs in `work.rs`, the pages of a life in `lives.rs`, the gazette in `gazette.rs`. A
line is a whole sentence with places such as `{name}`, never a piece of grammar, and does without "he" and "she". Tests check that, and that no line
is there twice. More lines in an existing table need nothing else.
- A new thought (`Cue`): say when it is on somebody's mind in `crates/sim/src/folk/mind.rs`.
- A new kind of news (`News`), at the end of its table: report it in `Sim::watch` in `folk/fame.rs`.
- A new `Chapter`, at the end of its table: write it with `Desk::write`, say what `{name}` or `{place}` is in `page_text` in `folk/look.rs`.
- A new `Fame`: hand it out with `Sim::honour`. It needs an icon in `fame` in `tools/art/ui_icons_folk.py`.
- Read the result in its place: `cargo run --release -p hm-sim --example folk -- 1 90 10`.

### A danger or a beast

Tables in `crates/content/src/nature.rs`. Every danger needs a warning, something that helps and something good that stays behind.
- `Hazard`: where it can strike (`chance_of`), what it does and what it leaves in `crates/sim/src/nature/hazards.rs`; how rulers prepare in `ai/wild.rs`;
  how it looks in `crates/client/src/view/wild.rs`. Icon: `hazard` in `tools/art/ui_icons_wild.py`.
- `Beast`: where it lives and what it does in `nature/beasts.rs`. Sprites in `tools/art/nature_beasts.py`, icon as above. Build `nature ui`.
- `Legend`: also a dilemma (`Dilemma::legend`), whose three answers are hunting, winning over and leaving alone, with a vignette in `ui_scenes_wild.py`.
- Watch it: `cargo run --release -p hm-sim --example wild -- 10 200`, and `tests/wild.gd` for pictures.

### A relic, a knack or something that happens on the road

Tables in `crates/content/src/heroes.rs` and `heroes/`. Whatever a line promises has to be what `Gift` or `Effect` does, and tests compare them.
- `Relic`: `relics.rs`. A gift for whoever carries it and modest effects on display. Icon: `relic` in `tools/art/ui_icons_heroes.py`.
- `Knack`: beside the calling that can learn it, in pairs. Icon: `knack` in the same file.
- `Scene`: `scenes.rs`. A text and three choices, one of them careful, each with a page for luck and one without. Say in `Quest::def` or `Scene::TRAIL` where
  it can happen. Picture: a function named after the id in `tools/art/ui_scenes_heroes.py`. Build `scenes`.
- `Quest` on the map: also `site/<id>` in `tools/art/nature_sites.py`. Build `nature ui`.
- Play it: `tests/heroes.gd` for pictures; `every_scene_can_be_played_to_every_end` in the simulation goes through all of them.

### A scenario

1. `scenario.rs` in `crates/content`: add it to `Scenario`, before `FirstHearth`, and to the table in the same place. The table sets the
   world, the marks and all texts. Try seeds and marks with `cargo run --release -p hm-sim --example scenario -- <id> 10`: the computer,
   which is an attentive player, should earn bronze or silver.
2. A rule that no field of the table covers goes into `scenario.rs` of `crates/sim`, with a test beside it.
3. Vignette: a function named after the id in `tools/art/ui_scenes_trials.py`. Icon: `scenario` in `ui_icons_trials.py`. Build `ui`.
4. `docs/HOSTING.md` and the help text of `--scenario` in `crates/server/src/main.rs` list the ids.

### What mods can use

Anything new in a table can be named by mods at once, and `docs/MODDING.md` lists all ids. If `crates/mods/tests/guide.rs` fails after an addition, put what it
prints into the guide. A new word for `when` or `then` goes into `Trigger` or `Outcome` in `crates/content/src/tale.rs`, `tale.rs` in the simulation, `rules.rs` in `crates/mods`,
`game/ui/workshop/vocab.gd` and the guide. Limits are in `crates/mods/src/limits.rs`; everything that comes from a file needs one, and the fuzz tests there have to know it.

## Versions

Data is stored and sent in a compact format without field names, so any change of shape breaks what came before. Three
numbers let the game say so instead of failing strangely:

| Number | In | Bump it when |
|---|---|---|
| `PROTOCOL_VERSION` | `crates/protocol/src/lib.rs` | anything in `hm-protocol` or an enum in `hm-content` changes |
| `VERSION` | `crates/sim/src/save.rs` | anything inside `Sim` changes shape, including the enums it uses |
| `FORMAT` | `crates/server/src/save.rs` | the sessions block or the file layout changes |

A change counts if a field or variant is added, removed, moved or retyped. **A new building, unit or technology therefore
needs the first two.** Changing costs, names or descriptions needs none.

## Style

- Formatted by rustfmt and free of clippy warnings. GDScript uses tabs and typed variables.
- Comments say why, or what a caller must know. Names do the rest.
- The simulation stays deterministic: the same seed and commands must give the same world. No clocks, threads or files, no
  iteration over hash maps, and randomness only from its own generator.
- Text for players is short, plain and in British spelling.
- It is also translated. Write whole sentences with named places, `say!("{town} has fallen.", town)` in Rust and
  `Say.t("{town} has fallen.", {town = name})` in GDScript, and never glue pieces together. Then run
  `cargo run --release -p hm-texts -- update`. See [docs/TRANSLATING.md](docs/TRANSLATING.md#for-programmers).

## Other systems

`.github/workflows/platforms.yml` builds, tests, draws and exports the game on Windows, on every push to `main` that could
matter there, or by hand. Failures are explained in the annotations of the run. The package and two pictures are kept for
three days as artifacts; nothing is published.

GitHub's Macs are scarce, so only the release workflow uses one. It does all of the above there with the very files that
players get. After a change that could matter on the Mac, or to get a Mac download, start a trial of it as described
[below](#exports-and-releases): the game and the server are in the artifact `mac-package`, if every check passed.

The checks themselves are in `.github/scripts/check.sh`, for both. Things to keep in mind:

- `.gitattributes` keeps line ends as they are. Scripts must run in Git Bash and in the bash 3.2 of macOS.
- File names from players go through `files::sanitise`: Windows has reserved names, and it and macOS ignore case.
- Windows refuses to replace a file that somebody reads, so saves are replaced with a few tries.

## Exports and releases

`scripts/export.sh` exports for the machine it runs on into `dist/`. It needs Godot's export templates (in the editor:
*Editor, Manage Export Templates*). To export for another platform, put that platform's library into `game/bin` and run,
for example, `scripts/export.sh windows --no-build`.

To make a release, set the same version in `Cargo.toml` and `game/project.godot`, run `cargo check` to update `Cargo.lock`,
and get that into `main`. Then, on GitHub, choose *Actions, Release, Run workflow*, branch `main`, and tick *publish*. The
workflow runs all checks and builds the game and the server for Linux and Windows and the server's image. Only if all of
that succeeded does it publish the tag and the release `vX.Y.Z` with the files, and the image as
`ghcr.io/<owner>/hearthmoor-server`. It refuses at the start if that tag or release exists already.

- Say what is new in the box *notes*, in Markdown. The box has only one line, so write `\n` for a new one. For longer notes leave
  it empty and add them as `docs/releases/X.Y.Z.md` to `main` before. GitHub's link to all changes follows by itself. The summary
  of the run shows the notes, also in a trial. From a terminal: `gh workflow run release.yml --ref main -f publish=true -F notes=@notes.md`.
- The Mac holds nobody up, as its runners can take hours to come. Its files and their checksums are added to the same release
  once they have passed the same tests as on Windows. If that fails, the run shows as failed and the release stays as it is.
- Without *publish* it is a trial, on any branch: everything is built and tested, the files stay with the run for seven days,
  and nothing is published.
- If something fails, use *Re-run failed jobs*, within those seven days. It repeats only what failed, such as the Mac, also
  when the release is public. GitHub offers it once the run has ended, so cancel a run that still waits for a Mac.
- The image gets its version and `latest` after the release is made. Until then it has only the name of its commit. A version
  that a newer one has overtaken does not become the latest again.
- Pushing a tag such as `v0.2.0` by hand works too. It does the same but leaves the release as a draft, so you can edit the
  notes first. The Mac is added to the draft, or to the release if you have published it by then. The image is public before
  the draft is. Versions such as `0.2.0-beta.1` can only be released this way.

The Mac app is signed ad hoc and not notarised, so macOS warns about it and players have to allow it in the system
settings.

By contributing you agree that your work is released under the [MIT licence](LICENSE).
