# Maps, scenarios and mods

Everything on this page is for players who want to make something of their own. You need no tools beyond the game for maps and
scenarios, and a text editor for mods.

- [Where things are](#where-things-are)
- [What a mod can and cannot do](#what-a-mod-can-and-cannot-do)
- [How the files are written](#how-the-files-are-written)
- [Maps](#maps)
- [Scenarios](#scenarios)
- [A mod, file by file](#a-mod-file-by-file)
- [When and then](#when-and-then)
- [Sharing and playing with others](#sharing-and-playing-with-others)
- [Limits](#limits)
- [Ids](#ids)

## Where things are

Open **Workshop** in the main menu. It lists your maps, scenarios and mods. "Open the folder" shows where they are on your computer:

```
workshop/
  maps/our_valley.toml
  scenarios/the_long_pier.toml
  mods/tea_and_trouble/mod.toml ...
  shared/                          files that you export
```

The name of a file without its ending is the **id** of what is in it. Ids are made of small letters, digits and `_`, begin with a
letter and have at most 32 characters. Windows keeps a few names for itself, such as `con`, `aux` and `nul`, so they cannot be used either.

The game comes with examples that you can look at, copy and take apart: the maps `four_rivers` and `lantern_isles`, the scenario
`lamplighters` and the mod `ferry_tales`. "Make a copy" in the Workshop puts them into your folder as plain files.

The Workshop reads the folder whenever you open it, so there is no need to restart the game after a change. If something is wrong
with a file, the Workshop says which file, which field, and what it expected.

## What a mod can and cannot do

Mods are plain data. There is no script, no program and no way to run one. The game reads only the files that this page names, never
anything outside the folder of the mod, and every number has a lowest and a highest value.

A mod **can**

- add buildings: producers with workers and a recipe, buildings that serve the houses around them, places to train soldiers, stores
- add squads of soldiers that behave like one of the game's
- add story events with a choice of answers, conditions, consequences, sequels and chance
- add moods, which change a realm for some minutes
- change numbers, names and descriptions of the game's own buildings and units
- tell the game's own stories in other words, or never
- add names for people and towns, or replace them
- bring pictures for its buildings, maps and scenarios

A mod **cannot**

- run code, open files, reach the network, or play sounds
- add resources, technologies, ages, peoples, wonders, services, animals, kinds of ground or kinds of events
- change the technology tree, how the game counts, or how the computer realms think. They build added buildings where the mod asks for
  that, and train added soldiers where a building they own does so
- give units or stories pictures of their own. A new squad looks like one of the game's, with your name, description and numbers, and a story
  borrows a picture of the game
- change what a building of the game makes. Amounts and times can change, the kinds of goods cannot, because much depends on them
- change how a building of the game works beyond the fields listed here, or replace the pictures of houses, walls, gates, farms and town
  halls, which have many

The last part of that list is on purpose. A small set of things that always work seemed better to us than a large one that does so
sometimes. New worlds only: mods are chosen when a world is founded, and it keeps exactly those.

## How the files are written

The files are [TOML](https://toml.io). We chose it because it is easy to read and to write by hand, allows comments and texts of several
lines, does not care about indentation, and has one meaning for every file. A line is `field = value`, a `[heading]` begins a new
part, and `[[heading]]` with double brackets begins one more entry of a list. `#` begins a comment.

A field that the game does not know is an error rather than being ignored, so a typing mistake cannot hide.

## Maps

The map editor (Workshop, Maps) makes these files, and nobody has to write one by hand. It can be useful all the same.

```toml
# maps/two_shores.toml
format = 1
name = "Two Shores"
author = "You"
about = "One bay, two towns, and a long discussion about whose fish they are."
width = 64
height = 64

ground = '''
~~~~----::::....;;;;....nnnn^^^^
(63 more rows)
'''

growth = '''
......f.........TTTTbbbb..oo....
(63 more rows)
'''

[[start]]
at = [14, 20]

[[start]]
at = [48, 44]

[[site]]
kind = "raider_camp"
at = [32, 32]

[[herd]]
kind = "deer"
at = [20, 40]
heads = 6
```

`ground` and `growth` are pictures of the map in letters, one for each tile, with `height` rows of `width` letters. The rows above are cut
short. Both sides of a map are 64 to 512 tiles long, and it need not be square.

| Ground | | Growth | |
| --- | --- | --- | --- |
| `~` | deep sea | `.` | nothing |
| `-` | shallows of the sea | `T` | woodland |
| `o` | deep lake | `P` | pine forest |
| `=` | river or shallow lake | `Y` | palms |
| `:` | sand | `b` | berries |
| `%` | marsh | `r` | wild flax |
| `,` | dry grassland | `s` | stone |
| `.` | grassland | `o` | ore |
| `;` | meadow | `c` | clay |
| `_` | tundra | `g` | gold |
| `*` | snow | `f` | fish, only in shallow water |
| `n` | hills | `u` | felled woodland |
| `^` | mountain | `y` | young trees |

- A `[[start]]` is the middle of a place where a town hall can stand: three by three tiles of open ground, four tiles from the edge,
  and 22 tiles from the next one. The first one is kept for whoever founds the world.
- A `[[site]]` is a camp or a site. Pirate coves need the sea beside them.
- A `[[herd]]` belongs to worlds with a wild nature. Without `heads` it is as large as such herds are. If a map has no herds at all, the
  game scatters some.

The editor checks all of this and more, and says what is missing. A map that has something fatal wrong with it can be saved, but not
played.

## Scenarios

The scenario editor (Workshop, Scenarios) has a field for everything here except moods, which can only be written into the file. It
keeps them.

```toml
# scenarios/the_long_pier.toml
format = 1
name = "The Long Pier"
author = "You"
tagline = "What the card says, in one line."
setup = "How the story begins."
goal = "What to do, in your own words."
twist = "What is different this time."
hint = "A word of advice."
map = "two_shores"
mods = ["tea_and_trouble"]

[endings]
nothing = "Read out if there was no medal."
bronze = "Read out for bronze."
silver = "Read out for silver."
gold = "Read out for gold."

[world]
rivals = 1
temperament = "gentle"
raiders = "none"
age = "hearth"
pace = "normal"
wildness = "normal"
truce_minutes = 10
endless_winter = false

[founder]
start = 1
gifts = { wood = 80, food = 60 }
knows = ["carpentry"]
works = { fishery = 1 }
sworn_off = ["quarry"]

[[realm]]
name = "Other Side"
culture = "rivermark"
start = 2
gifts = { gold = 50 }
knows = ["sailing"]
opinion = 20

[contest]
counts = "people"
kind = "at_the_bell"
minutes = 30
marks = [30, 45, 60]

[mood.sea_breeze]
name = "Sea breeze"
effects = { happiness = 5 }

[[happening]]
when = { after_minutes = 2 }
text = "The wind has turned, and it smells of salt and far away."
then = { mood = { id = "sea_breeze", minutes = 6 } }

[[happening]]
when = { people_at_least = 25, lacks = { food = 30 } }
again_minutes = 10
bad_news = true
text = "The larders are empty. The neighbours have heard it, and send a cart."
then = { gives = { food = 40 }, opinion = -3 }

[[happening]]
when = { owns = { "tea_and_trouble.tea_house" = 1 } }
text = "Everybody on the pier smells the tea."
then = { people_come = 3 }
```

**`map`** is the id of a map. Leave it out for a land made by chance, and set `lie`, `size` (128 to 384) and `seed` under `[world]`. The
same seed always makes the same land. Without a `seed` it is another one every time. The map of a mod is called `mod_id/map_id`, such as
`map = "tea_and_trouble/two_shores"`, and that mod is then used as well.

**`mods`** lists what the scenario needs. What a mod adds is called `mod_id.its_id`, in quotation marks if it is left of the `=`.

**`[world]`** may have `rivals` (0 to 15), `temperament`, `raiders` and `wildness` (each of the two can be `"none"`), `age` for everybody,
`pace`, `truce_minutes` (0 to 240) and `endless_winter`. If there is not enough room for all rivals, some of them stay away: a place is always
kept for the founder. With `raiders = "none"` there are no camps, but a happening can still send raiders.

**`[founder]`** is about the realm of whoever plays: `start` (which starting place of the map, counted from 1; without it, the first one that no
other realm asks for), `gifts`, `knows`, `works` (up to six of each building that stand already) and `sworn_off` (buildings that realm may not
build until the scenario is over). `works` are put up near the town hall, or a short walk away if they need a shore or a wood. If there is no
place for one at all, the founder is told so and given what it costs.

**`[[realm]]`** describes one of the other realms, with `start`, `gifts` and `knows` of its own. `opinion` is what it thinks of the players, from -100 to 100. There are always at least as many
rivals as realms with a name.

**`[contest]`** says what is counted: `people`, `trade_gold`, `rank` (place among the realms), `stock`, `buildings`, `techs`, `land`, `camps`,
`sites` or `score`. `stock` needs `of` with a kind of goods, and `buildings` needs `of` with a building.

- `kind = "at_the_bell"`: the count after `minutes` decides. `marks` are what bronze, silver and gold take. They rise, except for `rank`, where
  they fall, such as `[4, 2, 1]`.
- `kind = "race"`: who reaches `goal` within three times gets a medal, such as `minutes = [60, 45, 30]`. With `contested = true` a
  rival can get there first, which costs you one medal.
- Without a contest the scenario is just a story, and lasts as long as you like, or until a happening `ends` it or the realm falls.

```toml
# scenarios/first_to_fifty.toml
format = 1
name = "First to Fifty"

[world]
lie = "islands"
size = 192
seed = 11
rivals = 3

[contest]
counts = "stock"
of = "cloth"
kind = "race"
goal = 50
minutes = [50, 40, 30]
contested = true
```

**`[[happening]]`** is something that happens to each realm that takes part, once, as soon as all of its `when` is true. With
`again_minutes` it can happen again after that time. It needs a `text`, or a `then`, or both. If more than eight are due for a realm in the
same second, the others follow in the next. See [When and then](#when-and-then).

## A mod, file by file

A mod is a folder in `mods` that is called like its id.

```
tea_and_trouble/
  mod.toml            what it is called. The only file that has to be there
  buildings.toml      new and changed buildings
  units.toml          new and changed units
  stories.toml        story events and moods
  names.toml          names for people and towns
  art/<name>.png      pictures of buildings
  maps/<id>.toml      maps
  scenarios/<id>.toml scenarios
  lang/<code>.po      what the mod says in another language
```

### mod.toml

```toml
# mod.toml
format = 1
id = "tea_and_trouble"
name = "Tea and Trouble"
version = "1.0"
author = "You"
about = "Tea houses, and those who guard them."
```

### buildings.toml

```toml
# buildings.toml
[building.tea_house]
name = "Tea House"
about = "Leaves, hot water and opinions."
category = "industry"
size = 2
cost = { wood = 60, stone = 30 }
build_seconds = 30
strength = 250
workers = 2
upkeep = 1.0
recipe = { uses = { wood = 2 }, makes = { gold = 6 }, seconds = 20 }
services = ["leisure"]
radius = 7
tech = "brewing"
limit = 5
looks_like = "tavern"
# Needs a file art/tea_house.png. Leave this line out and it looks like the tavern of the game.
picture = "tea_house"
citizens_for_each = 50

[building.herb_garden]
name = "Herb Garden"
about = "Has to be near a wood or some berries."
category = "gathering"
size = 2
cost = { wood = 40 }
workers = 2
recipe = { makes = { fiber = 5 }, seconds = 25 }
near = { any_of = ["forest", "berries"], radius = 4, ideal = 10 }
looks_like = "forager"

[building.tea_guard_post]
name = "Tea Guard Post"
about = "The kettle is always on, and so are the boots."
category = "military"
size = 3
cost = { wood = 90, stone = 30 }
trains = ["tea_guard"]
looks_like = "barracks"

[change.tavern]
cost = { wood = 70, planks = 10 }
upkeep = 2.0
```

`[building.<id>]` adds a building. `name`, `about`, `category`, `cost` and `looks_like` have to be there.

| Field | Meaning |
| --- | --- |
| `category` | Where it is in the build menu: any category but `wonder` |
| `size` | Side of its square in tiles, 1 to 3 |
| `cost` | Goods, each up to 2000 |
| `build_seconds` | With one builder, 1 to 20000 |
| `strength` | How much damage it takes, 10 to 20000 |
| `workers` | 0 to 30. A building with a recipe needs at least 1 |
| `upkeep` | Gold per minute, 0 to 100 |
| `recipe` | What it `uses` (may be left out) and `makes` every so many `seconds` (1 to 600) with all its workers |
| `knowledge`, `culture` | Points per minute, 0 to 200 |
| `storage` | Room for that much more of every kind of goods, 0 to 5000 |
| `services`, `radius` | What it gives to houses within so many tiles, 2 to 20 |
| `trains` | Soldiers, yours or the game's |
| `near` | It has to stand near something that grows or lies there, `any_of` a list, within `radius` (1 to 8). It works at full speed with an `ideal` number of them |
| `on_shore` | It has to stand by the water |
| `on_fields` | It works faster the more fertile the ground is |
| `tech` | A technology that has to be known |
| `limit` | How many a realm may have. 0 is as many as it likes |
| `looks_like` | The building of the game whose sounds and icons it takes over, and its looks as well unless there is a `picture`. Without a picture both have to be of the same size |
| `picture` | The name of a file in `art`, without `.png` |
| `citizens_for_each` | Computer realms build one for every so many citizens. Leave it out and they never build it |

`[change.<id>]` changes a building of the game: `name`, `about`, `cost`, `build_seconds`, `strength`, `workers`, `upkeep`, `recipe` (the same goods
with other amounts), `knowledge`, `culture`, `storage`, `tech`, `limit`, `picture`, and `trains_also` with soldiers of your own.

**Pictures** are PNG files. A building of `size` 1, 2 or 3 is 16, 32 or 48 pixels wide. It is at least as high as it is wide, and up to
32 pixels higher for roofs and towers. Its foot is at the lower edge. Every pixel is either there or not: there is nothing
half transparent.

### units.toml

```toml
# units.toml
[unit.tea_guard]
name = "Tea Guards"
about = "Nobody has ever taken a cup from them."
looks_like = "spearman"
cost = { food = 40, wood = 30 }
health = 110
attack = 8
armour = 2
range = 1.4
attack_seconds = 1.5
speed = 1.7
vision = 7
people = 2
upkeep = 1.0
train_seconds = 18
tech = "bronze_working"

[change.archer]
cost = { food = 30, wood = 45 }
```

`[unit.<id>]` adds a squad. `name`, `about`, `looks_like` and `cost` have to be there. Everything that you do not say is as it is with the
unit it looks like, including what it is strong and weak against and whether its shots pierce armour. That has to be a soldier that players
can train. Some building has to train the unit, or a story has to send it, or the game complains.

| Field | Range |
| --- | --- |
| `cost` | Goods, each up to 2000 |
| `people` | Citizens who join the squad, 1 to 10 |
| `train_seconds` | 1 to 600 |
| `health` | 10 to 3000 |
| `attack` | Damage of one blow, 0 to 300 |
| `attack_seconds` | Time between two blows, 0.3 to 20 |
| `armour` | 0 to 50 |
| `range` | In tiles, 1 to 12. About 1.2 is within arm's reach |
| `speed` | Tiles per second, 0.4 to 5 |
| `vision` | In tiles, 2 to 16 |
| `upkeep` | Gold per minute, 0 to 50 |
| `tech` | A technology that has to be known |

`[change.<id>]` changes any unit of the game, with the same fields and `name` and `about`.

### stories.toml

```toml
# stories.toml
[mood.warm_cups]
name = "Warm cups"
effects = { happiness = 5, trade = 10 }

[story.spilt_tea]
name = "Spilt Tea"
text = "A guest has spilt a whole pot over the only good carpet. The host is very calm, which worries everybody."
when = { owns = { tea_house = 1 }, people_at_least = 20 }
looks_like = "wedding_oak"

[[story.spilt_tea.answer]]
text = "Buy a new carpet"
price = { gold = 30, cloth = 5 }
then = { mood = { id = "warm_cups", minutes = 10 }, later = { story = "the_carpet_returns", minutes = 15 } }
result = "The new carpet is even better. The old one was last seen on a cart."

[[story.spilt_tea.answer]]
text = "Say it was always brown"
then = { chance = { percent = 40, then = { culture = 20 }, otherwise = { opinion = -5 } } }
result = "Everybody looks at the carpet, then at you, then at the carpet."

[story.the_carpet_returns]
name = "The Carpet Returns"
text = "The old carpet is back, clean, with a note: the neighbours have had it on the wall as a work of art."
only_as_sequel = true

[[story.the_carpet_returns.answer]]
text = "Hang it in the hall"
then = { culture = 40 }
result = "It is the first thing visitors ask about."

[[story.the_carpet_returns.answer]]
text = "Send it back"
then = { opinion = 8 }
result = "They were hoping you would say that."

[change.old_tree]
text = "An oak older than the town stands where the tea road should go."

[change.goat_border]
never = true
```

`[story.<id>]` adds an event that asks for a decision. It needs a `name`, a `text` and two to four answers. All of its `when` has to be true
for it to come up, and then it waits for its turn like the stories of the game. With `only_as_sequel = true` it only comes up `later`,
because of an answer to another story. `looks_like` names a story of the game whose picture is shown; stories cannot bring pictures of their own.

Each `[[story.<id>.answer]]` has a `text` of up to 44 characters, a `result` that people talk about afterwards, a `then`, and perhaps a
`price`, without which it cannot be chosen. The last answer has to be free, because it is what happens if nobody decides. The
game itself writes under each answer what it costs and does, so that never has to be in your text.

`[mood.<id>]` is a set of effects for some minutes, each from -50 to 50. All of them are percentages, apart from `happiness` and `health`, which
are points: `food`, `gathering`, `industry`, `gold`, `knowledge`, `culture`, `happiness`, `health`, `growth`, `house_capacity`, `storage`,
`build_speed`, `attack`, `unit_health`, `unit_speed`, `train_speed`, `building_strength`, `trade`, `upkeep`, `preparedness`.

`[change.<id>]` gives a story of the game another `name` or `text`, or keeps it from ever being told with `never = true`, as a sequel or in
any other way. If that is a meeting with a beast that has a name, such as `meet_stag`, the beast still roams the woods, but nobody ever
hears of it. What the answers of a story do stays the same, so please describe the same decision.

### names.toml

```toml
# names.toml
[culture.rivermark]
women = ["Camomilla", "Assama"]
men = ["Darjan", "Earlgrey"]
families = ["Kettle", "Longspout"]
towns = ["Teabridge"]
```

The names are added to those of the game, each with up to 24 letters. With `replace = true` they take their place, and then there have to be at
least 12 women, men and families, and 6 towns, in each list you give.

### lang/de.po

Your mod is shown as you wrote it, in whatever language that is. If you want, add it in others: one file for each, called like the code of
the language in small letters, such as `de`, `pt-br` or `zh-cn`. Each text of your files stands behind `msgid`, exactly as it is there,
and its translation behind `msgstr`. Whoever plays in that language sees it, and everybody else sees the text of your files.

```po
# lang/de.po
msgid ""
msgstr ""
"Language: de\n"
"Plural-Forms: nplurals=2; plural=(n != 1);\n"

msgid "Tea House"
msgstr "Teehaus"

msgid "Leaves, hot water and opinions."
msgstr "Blätter, heißes Wasser und Meinungen."
```

In the middle of a sentence the game writes the names of buildings and units in small letters: "Took a job at the tea house". Without more, that
is translated like the name itself. If your language needs another form there, add it: `msgid "tea house"`, or `msgid "the Great Kettle"` for a
wonder called "The Great Kettle".

A translation of a name or another short text has up to 80 characters, any other 1400, and it has line breaks only where your own text has some.

Texts that your mod does not have itself are left out: the words of the game are translated by the game. These files are the common
gettext format, so editors such as Poedit open them. [TRANSLATING.md](TRANSLATING.md) says more about it.

## When and then

Stories and happenings use the same words.

**`when`**: all of it has to be true at the same time.

| Field | True if |
| --- | --- |
| `after_minutes` | So many minutes have passed since the scenario began, or since the realm was founded if it takes no part in one. 0 to 600 |
| `people_at_least`, `people_at_most` | It has that many people |
| `has`, `lacks` | At least, or less than, so much of some goods is in store, like `has = { gold = 50 }` |
| `owns` | That many finished buildings stand, like `owns = { market = 1 }` |
| `troops_at_least` | It has that many squads |
| `age` | It has reached this age, or a later one |
| `knows` | It knows all of these technologies, up to eight |
| `season` | It is this season |
| `happiness_at_least`, `happiness_at_most` | 0 to 100 |
| `at_war` | `true` if another realm is at war with it, `false` if none is |
| `has_met_others` | `true` if it has met another realm, `false` if not |
| `camps_cleared`, `sites_explored` | It has done that many |
| `tally_at_least` | What the scenario counts has got that far. If it counts `rank`, the realm has that place or a better one. Never true outside scenarios |

**`then`**: all of it happens.

| Field | What happens |
| --- | --- |
| `gives`, `takes` | Goods arrive, as far as there is room, or go, as far as there are any. Each up to 5000 |
| `people_come`, `people_leave` | 1 to 50. Nobody else comes to a realm of 5000 |
| `mood` | `{ id = "warm_cups", minutes = 10 }`, for 0.5 to 240 minutes |
| `knowledge`, `culture` | 1 to 2000 points |
| `teaches` | Up to four technologies |
| `reveals` | The land around the capital, 5 to 120 tiles |
| `raiders` | 1 to 30 warbands come for the capital, as long as no more than 40 are on their way to that realm at the same time |
| `danger` | A danger of nature. Only in worlds with a wild nature |
| `troops` | Soldiers join, like `troops = { archer = 2 }`, up to 10 of each. A realm has room for 200 squads of every kind together |
| `opinion` | What all realms that know this one think of it changes, -50 to 50 |
| `later` | `{ story = "the_carpet_returns", minutes = 15 }`, after 1 to 240 minutes |
| `chance` | `{ percent = 40, then = { ... }, otherwise = { ... } }`. There cannot be a chance within a chance |
| `ends` | `"nothing"`, `"bronze"`, `"silver"` or `"gold"`: ends the scenario. Only in happenings of a scenario |

## Sharing and playing with others

"Share" in the Workshop makes one file out of a map, scenario or mod, with the ending `.hearthpack`. A scenario takes its map with it, but not
its mods, which have to be shared on their own. What cannot be played as it is cannot be shared either. "Take in a file" reads such a file, checks all of it, and only then puts it into your
folder. Files in your downloads folder are listed there. Nothing that arrives this way can overwrite something of yours without
asking.

Choose maps and mods under "Extras" when you found a new world. Friends who join need nothing: the server says what the world uses,
and their game fetches it, checks it against its fingerprint, and uses it for that world alone. They are not sent what is still to happen
in a scenario, nor the map, nor what the land was made from.

A world remembers its mods. If one is missing or has been changed since, the save is not opened, and the game says which one. That way a
world never falls apart quietly. Give a changed mod a new version number, and start a new world with it.

If you run a server, see [HOSTING.md](HOSTING.md#maps-scenarios-and-mods).

## Limits

| What | At most |
| --- | --- |
| New buildings in one world | 8 |
| New units in one world | 8 |
| New stories in one world | 32 |
| Mods in one world | 16 |
| Moods in one world | 200 |
| Files in one mod | 96 |
| Pictures in one mod | 32 |
| Happenings in one scenario | 64 |
| Realms that a scenario names | 15 |
| Starting places on one map | 32 |
| Camps and sites on one map | 200 |
| Herds on one map | 120 |
| Names in one list | 256 |

A text file may have 1 MB, a picture 256 KB and 128 by 128 pixels, a mod 2 MB, and all mods of a world 8 MB together. A file of translations may have 1 MB as well. Names have up to 40
characters, taglines 160 and longer texts 700.

## Ids

Words for everything the game itself has. A world can only use wonders where buildings are counted or named, never where one is given
away or added.

**Goods**: `gold`, `food`, `wood`, `stone`, `clay`, `ore`, `fiber`, `planks`, `bricks`, `metal`, `tools`, `cloth`, `ale`, `weapons`

**Buildings**: `town_center`, `house`, `storehouse`, `well`, `cistern`, `fire_watch`, `market`, `shrine`, `temple`, `tavern`, `library`, `university`, `theatre`, `bathhouse`, `healer`, `garden`, `monument`, `forager`, `hunting_lodge`, `fishery`, `farm`, `pasture`, `lumber_camp`, `forester_lodge`, `quarry`, `clay_pit`, `mine`, `windmill`, `sawmill`, `brickworks`, `smelter`, `toolsmith`, `weaver`, `brewery`, `armory`, `mint`, `barracks`, `archery_range`, `stable`, `siege_workshop`, `watchtower`, `wall`, `gate`, `levee`, `dock`, `trading_post`, `shipyard`, `great_library`, `colossus`, `hanging_gardens`, `grand_cathedral`, `sky_observatory`, `world_tree`

**Units**: `settler`, `scout`, `caravan`, `pilgrim`, `militia`, `spearman`, `swordsman`, `archer`, `crossbowman`, `horseman`, `knight`, `catapult`, `cannon`, `raider`, `raider_archer`, `warlord`, `fishing_boat`, `transport_cog`, `trade_ship`, `galley`, `frigate`, `pirate_ship`

**Technologies**: `agriculture`, `animal_husbandry`, `carpentry`, `pottery`, `mining`, `wayfinding`, `archery`, `storytelling`, `masonry`, `bronze_working`, `kilns`, `writing`, `trade`, `weaving`, `brewing`, `herbalism`, `horseback_riding`, `iron_working`, `milling`, `currency`, `sailing`, `philosophy`, `theology`, `aqueducts`, `engineering`, `crop_rotation`, `shipbuilding`, `drama`, `education`, `machinery`, `chivalry`, `coinage`, `guilds`, `architecture`, `fortification`, `navigation`, `banking`, `gunpowder`, `astronomy`, `medicine`, `mechanisation`, `enlightenment`

**Ages**: `hearth`, `bronze`, `iron`, `crown`, `reason`

**Peoples**: `aldermoor`, `sunhaven`, `frostvale`, `rivermark`, `ironhold`, `starfall`

**Services**: `water`, `trade`, `faith`, `leisure`, `learning`, `health`, `beauty`

**Categories of buildings**: `civic`, `gathering`, `industry`, `military`, `infrastructure`, `wonder`

**Seasons**: `spring`, `summer`, `autumn`, `winter`

**Dangers of nature**: `flood`, `drought`, `wildfire`, `blizzard`, `gale`, `locusts`, `quake`

**Growth and deposits**: `none`, `forest`, `pine`, `palm`, `berries`, `reeds`, `stone_deposit`, `ore_deposit`, `clay_deposit`, `gold_deposit`, `fish`, `stumps`, `saplings`, `charred`, `beaver_dam`

**Camps and sites**: `ruins`, `raider_camp`, `ancient_shrine`, `hermit_hut`, `sunken_hoard`, `pirate_cove`

**Herds**: `deer`, `boar`, `wolves`, `bears`, `beavers`

**Lies of the land**: `continent`, `islands`, `two_lands`, `highlands`

**Temperaments**: `gentle`, `mixed`, `fierce`

**Raiders**: `timid`, `usual`, `bold`

**Paces**: `relaxed`, `normal`, `brisk`

**Nature**: `gentle`, `normal`, `harsh`

**Stories**: `refugees`, `harvest_festival`, `plague`, `wandering_scholar`, `merchant_offer`, `fire`, `bandit_toll`, `old_tree`, `foundling`, `foundling_grown`, `twin_inventors`, `rightful_owner`, `debt_repaid`, `wedding_oak`, `same_rope`, `bear_in_market`, `long_tailed_star`, `sit_down`, `frost_fair`, `low_wells`, `goat_border`, `gift_that_eats`, `prisoner`, `long_list`, `two_chairs`, `missing_silver`, `millers_thumb`, `singing_well`, `wolves`, `pamphlets`, `painters_bill`, `two_hymns`, `forty_pilgrims`, `honest_spy`, `loose_talk`, `two_fences`, `across_the_fence`, `empty_plinth`, `longest_memory`, `mud_bill`, `green_shoots`, `cold_hearths`, `dam_across_the_stream`, `meet_stag`, `meet_moss`, `meet_winter`, `meet_alderman`, `meet_fathom`, `blossom_fair`, `midsummer_fires`, `harvest_home`, `winter_lights`
