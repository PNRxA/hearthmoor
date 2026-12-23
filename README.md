# Hearthmoor

A pixel-art civilisation manager set in one shared, persistent world. Lay out a town, keep its people fed and content,
trade and quarrel with your neighbours, and leave whenever you like: a steward looks after your realm until you return.

Built with [Godot 4.7](https://godotengine.org) and Rust. Play alone, open your world to friends on your network, or run
a dedicated server that never sleeps.

![A coastal city on a summer day](docs/images/coastal-city.png)

| | |
|---|---|
| ![A desert town on a winter night](docs/images/winter-night.png) | ![Choosing a building for a young town](docs/images/building.png) |
| Snow, long nights and lit windows in winter | Choosing what to build next |
| ![The lobby of a shared world](docs/images/lobby.png) | |
| Found a realm, take one over, or ask to share one | |

## Features

- **Drop in, drop out.** Join a running world at any time. Newcomers get a fair site, supplies to match the world's age
  and a truce to settle in. When you leave, a steward keeps people fed and defends the realm, and never starts a war.
- **Rule together.** Several players can share one realm, or each found their own.
- **A town that works.** 53 kinds of building, 14 resources and production chains from clay pit to brickworks. Houses
  grow by themselves when the services and goods they want are in reach.
- **Five ages, 42 technologies,** 13 policies and six wonders that can each stand only once in the world.
- **Governors and towns.** People with a good side and another side offer to run your towns, and each town picks what it wants to be known for.
- **Faiths.** Found one of six gentle, invented faiths, choose what it asks of people, and hear how far it travels with traders and pilgrims.
- **Agents.** A few discreet people for errands abroad: watch a town, borrow an idea, lift a purse. The odds are on the card, and so are the consequences.
- **Everybody is somebody.** The people in the streets have names, homes, jobs, families and opinions. They grow up, marry, fall out over ladders and
  grow old. Some become known for something, a few get a statue, and at the end of every season there is a gazette about it all.
- **More than fifty dilemmas and festivals,** some of which come back years later to see how it went.
- **A saga and a chronicle.** Twelve great deeds that only one realm can do first, and eras named after whoever brings the Hearth Tree to bloom. Then the world plays on.
- **Six peoples** with their own strengths, leaders and town names.
- **Living seasons.** Day and night, weather, and winters in which farms rest.
- **A land with moods.** Rivers flood and leave good mud, woods burn and grow back, winters bite. There is always a warning, something to
  prepare, and neighbours who remember who sent help. Five beasts have names. Gentle, normal, harsh, or off.
- **Heroes and expeditions.** One of your people, or a stranger, asks to take to the road. Send them to old places and off the edge of the map,
  alone or with an ally's, and say what they do when something happens. They may bring home one of twenty-one relics, and some do not come home.
- **War and peace.** Squads drawn from your own population, walls, towers and siege engines; pacts, alliances, gifts,
  trade routes and a market whose prices move with every sale.
- **The sea.** Fishing boats, trade ships on long routes between docks, transports that land an army on any beach, and
  warships that bombard the coast. Islands offshore are worth settling, and pirates know it too.
- **A guided first game.** An adviser with a candle on her hat shows newcomers the ropes in a quarter of an hour, points at what she
  means, and leaves when asked.
- **Six scenarios.** An endless winter, a trade race among islands, a siege, a town without farms, a rescue for two and a comeback from
  the ashes, each with three medals, alone or with friends.
- **Worlds to choose from.** Continent, islands, two lands or highlands, the age you start in, how rivals and raiders behave, and the pace.
- **Make your own.** A map editor and a scenario editor in the game, and mods made of plain text files that add buildings, soldiers and stories.
  They cannot run anything. Friends who join get what they need from the server. [How it works](docs/MODDING.md).
- **In your language.** English, German, French, Spanish, Portuguese, Polish, Russian, Chinese and Japanese, and friends in one world may each choose
  their own. All but English were translated by a machine, and no native speaker has checked them yet. The game says so too, next to the choice of the
  language. Corrections are very welcome, as an issue or a pull request: [how to](docs/TRANSLATING.md).
- **Neighbours.** Computer-led realms play by the same rules and through the same orders as you do. Raiders camp in the
  wilds, and can be turned off.

## Quick start

There are no downloads yet, so build it from source. You need:

- [Rust](https://rustup.rs) (rustup installs the pinned version by itself), and the C compiler it asks for on your system
- [Godot 4.7](https://godotengine.org/download), the standard version, as `godot` on your `PATH`
- on Windows, Git Bash to run the scripts

```sh
git clone https://github.com/PNRxA/hearthmoor.git
cd hearthmoor
scripts/run.sh --release
```

If Godot has another name or place, set `GODOT`: `GODOT=/path/to/godot scripts/run.sh --release`. The first start takes
a while, because everything is compiled and imported.

A copy you build yourself starts without questions. Copies from elsewhere are not signed by a company the system knows:

- **macOS** refuses to open the app the first time. Open *System Settings, Privacy & Security*, scroll down and choose
  *Open Anyway*, or run `xattr -dr com.apple.quarantine Hearthmoor.app` in a terminal. The app runs on Apple silicon with
  macOS 13 or later and on Intel with macOS 11 or later. When you join or open a world on your network, macOS asks whether Hearthmoor may find
  devices there; without that, only solo games work.
- **Windows** may show *Windows protected your PC*. Choose *More info*, then *Run anyway*. Its firewall asks once, when you
  first open a world to friends. Solo games never listen on the network.

If the game runs slowly, choose *Low* or *Medium* under *Settings, Graphics*.

### Play with friends

- **Anywhere, with a code:** tick *Host online* when you open a world, or choose it in the menu of the game, and send your friends the
  code. They enter it under *Join Game*. Nobody has to open a port. This works in released versions, which know a
  [Lilypad](https://github.com/PNRxA/lilypad) server; to use another one, or one with a copy you build yourself, set the variable
  `LILYPAD_SERVER` to its address. Set it to `off` to do without.
- **On your network:** choose *New Solo Game* and tick *Open to friends*. The menu in the game shows the address to share;
  the others enter it under *Join Game*. The world runs on TCP port 7777.
- **On a server:** see below. The world goes on while nobody is there.

Everybody needs the same version of the game.

### Host a server

```sh
docker compose up -d --build
```

or without Docker:

```sh
cargo run --release -p hm-server --bin hearthmoor-server -- --name "The Old Country"
```

Players join with `your-address:7777`, or with a code if you start a released server with `--join-code`. [docs/HOSTING.md](docs/HOSTING.md) covers passwords, encryption, backups and every
setting.

## Controls

| Input | Does |
|---|---|
| `W` `A` `S` `D`, arrow keys, screen edges or middle drag | Move the camera |
| Mouse wheel, trackpad, `Page Up` and `Page Down` | Zoom |
| Left click, left drag | Select, or select many squads |
| `Shift` + click | Add a squad to the selection, or take it out |
| Double click | Select all of one kind on screen |
| Right click | Give an order, or put a building tool away |
| `Ctrl` + right click | Move and attack anything on the way |
| `Alt` + click | Ping the map |
| `Ctrl` + `1` to `9`, then `1` to `9` | Set a group of squads, then select it. Press twice to go there |
| `1` to `6`, then `1` to `0` | Open a building category, then pick a building |
| `Shift` while placing | Place more than one |
| `G`, `X` | Lay roads (`Shift` + `G` removes them), demolish |
| `T` `R` `M` `F` `L` | Technologies, realm, market, diplomacy, chronicle |
| `H`, `N`, `O` | Go home, next idle squad, map overlays |
| `Space`, `+`, `-` | Pause and change speed, when you play alone |
| `Enter`, `Tab` | Chat, list of players |
| `F1`, `Esc` | Help, close or open the menu |

Or pick up a **gamepad**. The whole game can be played with one, on a Steam Deck too, and the buttons are shown along the bottom of the
screen (here by their Xbox names):

| Input | Does |
|---|---|
| Left stick, right stick | Move the cursor, zoom |
| `A`, `X`, `B` | Select or build, give an order, back |
| `Y`, then `LB` `RB` | The shelf of buildings, and its drawers |
| `LT` held | A wheel of orders, or of commands when nobody is selected |
| `RT` held, or tapped | Select with a box, or every soldier in view |
| `LB` `RB`, D-pad | Fly from town to town, to idle squads and to the latest news. Down goes into the panels on screen |
| `View` held, `Menu` | A wheel of windows, the menu |

Every key and button can be changed under *Settings, Controls*. *Settings, Comfort* has larger or plainer letters, high contrast, colours
and shapes for the colour-blind, less motion and flashing, captions for sounds, clicks instead of drags, pauses while a window is
open and half speed.

## Inside the repository

| Path | Holds |
|---|---|
| `crates/content` | Every building, unit, technology and policy, as plain tables |
| `crates/protocol` | What server and client say to each other |
| `crates/sim` | The rules of the world: deterministic, without files, clocks or threads |
| `crates/mods` | Maps, scenarios and mods made by players: reading, checking, editing and packing them |
| `crates/server` | The WebSocket server, sessions and saves |
| `crates/client` | The Godot extension: connection, world renderer and the server used for solo play |
| `game` | The Godot project: interface, scenes and generated assets |
| `tools` | Python scripts that draw all art and compose all sound |
| `scripts` | Build, run and export |
| `docs` | [Architecture](docs/ARCHITECTURE.md), [interface art](docs/ART.md), [hosting](docs/HOSTING.md), [maps, scenarios and mods](docs/MODDING.md), [translating](docs/TRANSLATING.md) |

To change something, start with [CONTRIBUTING.md](CONTRIBUTING.md).

## Status

Version 0.1, in active development. Solo and shared worlds are playable. Balance still changes, and a new version may not
be able to open old saves or join older servers; it says so when that happens. Exports are prepared for Linux, Windows and
macOS. Those for Windows and macOS are built and tested automatically, the one for macOS only for releases and their
trials, but have hardly been played yet.

## Credits and licence

Code, art, and the music and sound in `game/assets/audio` are released under the [MIT licence](LICENSE). They are generated
by the scripts in `tools`.

**The MIT licence does not cover `game/assets/audio_studio`.** The music and sound in that folder were generated with
[ElevenLabs](https://elevenlabs.io) and may not be reused outside Hearthmoor. If you fork the project, delete the folder: the
game then plays the MIT-licensed audio instead. See its [licence note](game/assets/audio_studio/LICENSE.md).

The fonts in `game/assets/fonts` are under the SIL Open Font License, with its text beside each of them. Hearthmoor Body,
Heading and Display are Jersey 10, Jersey 15 and Jacquard 24 by the Soft Type Project Authors, refitted to whole pixel
sizes and renamed, with Cyrillic letters added. Hearthmoor SC and JP are Fusion Pixel by TakWolf, reduced and renamed. Pixelify Sans is
included unchanged.

Released builds come with a `LICENSE-THIRD-PARTY.txt`, which holds the notices of all software inside them.

Made with [Godot Engine](https://godotengine.org), [godot-rust](https://godot-rust.github.io) and
[Tokio](https://tokio.rs).
