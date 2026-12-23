# Translating Hearthmoor

Everything a player reads is in one file for each language, in the common gettext format: `game/lang/de.po`, `game/lang/pt-BR.po`. Edit it
with [Poedit](https://poedit.net), Lokalize, Weblate or any text editor. English is the source. What you leave empty is shown in
English, so a language can grow over time.

## Begin

```sh
cargo run --release -p hm-texts -- new de        # makes game/lang/de.po with the right header and all texts
```

It knows the plural rules and number signs of `de fr es pt-BR it nl pl cs ru zh-CN ja`. For another language add a line to `RULES` in
`crates/texts/src/lib.rs`. Without Rust, copy `game/lang/hearthmoor.pot` to `<code>.po` and fill in the header yourself:

```po
"Language: pl\n"
"X-Name: Polski\n"
"Plural-Forms: nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);\n"
"X-Decimal: ,\n"
"X-Thousands: space\n"
"X-First-Group: 2\n"
"X-Checked: no\n"
```

`X-Name` is what the language calls itself, for the list in the game. `X-Decimal` and `X-Thousands` are the signs in numbers (`space` is one
that does not break, `none` leaves them out). `X-First-Group: 2` is for languages that write 1000 but 10 000.

`X-Checked` says whether somebody who grew up with the language has read all of it. While it is `no` or missing, the game says under the list of
languages that a machine has translated this one, and asks for corrections at <https://github.com/PNRxA/hearthmoor>. If you have read a language
from beginning to end and would stand up for it, write `yes`.

The language appears in the game as soon as the file is there. Nothing else has to be registered.

## An entry

```po
#. {name} is a hero, of any gender.
#: game/ui/heroes
msgctxt "what a hero is doing"
msgid "Leading {n} soldier"
msgid_plural "Leading {n} soldiers"
msgstr[0] ""
msgstr[1] ""
msgstr[2] ""
```

- `#.` is a note for you, `#:` says where the text comes from, and `msgctxt` what it is. The same English word may stand there twice with different
  contexts, because it needs different words elsewhere: "Market" the building and "market" in the middle of a sentence. Contexts that end in
  *in a sentence* want the word as it stands inside a sentence, in small letters if your language does that.
- **`{places}`** are filled in by the game. Keep each of them, spelled exactly like that. Their order is free, and so is everything around them.
- **Plurals**: write one line for each form your language has. A form that means exactly one thing may leave out `{n}`.
- **`[i resource/gold]`** is a picture and **`[color=...]`**, **`[b]`** and the like are formatting. Keep them unchanged.
- **`<<Click|Pick>>`** has the words for the mouse first and for the gamepad second. Keep the signs and translate both sides. The two sides may be longer
  or shorter than in English, for example `<<Klicke auf|Zeige auf>> die Halle`. If the words come in another order, use it twice: `<<点击|对着>>伐木营地<<|按下{pad_select}>>`.
- **`{panel_realm}`, `{back}`** and similar places in hints become the key or button that the player has set.
- Keep line breaks (`\n`) where they are. There must be as many lines as in English.
- `#, fuzzy` marks a translation whose English text has changed. The game shows English until you have looked at it and removed the mark.

## When a name is put in

Names of towns, realms and people come from the game and cannot be declined. The English avoids the problem where it can, with the name in front
or behind a colon. Do the same if a sentence needs a case or a gender in your language:

| English | Trouble | Better |
|---|---|---|
| `{town} has fallen.` | the verb may need the gender of the town | "The town of {town} has fallen." |
| `A gift from {realm}` | a case after "from" | "A gift. Sender: {realm}" |
| `{name} has come home.` | {name} may be anybody | present tense, or a word that fits everyone |

People in the game have no stated gender unless a note says otherwise. Rulers least of all: never assume one for the player.

Goods, buildings, units and other things from the tables have two entries, one alone and one "in a sentence". Choose the form that fits most
sentences, usually the nominative, and build the sentences around it.

## The tone

Plain, warm and a little medieval, like a neighbour who has seen some winters. Short sentences. Dry humour, never sarcasm about the player.

- Talk to the player as a friend would: *du, tu, tú, você, ty, ты*.
- A little medieval means bread, wells and bells. It does not mean old grammar or words that nobody knows.
- Buttons and warnings are plain first. Someone who is losing a town should not have to solve a riddle.
- Translate a joke by another joke if the first does not work. Names of stories, knacks and deeds may be free.
- **No long dashes** anywhere. Use a comma, a colon or a new sentence. The check refuses them.
- Quotation marks, a space before `:` or `?` (as U+00A0) and decimal signs follow your language.
- Spell keys the way they are printed on keyboards sold where your language is spoken.

These stay as they are: Hearthmoor, names of people, towns, realms and cultures, and names of other software.

## Important words

Settle these first, note them down, and use the same word everywhere. Search the file for the English word to see it at work.

| English | Meaning |
|---|---|
| realm | a player's country: land, towns and people. Friendlier than "empire" |
| ruler | a player, or whoever decides for a realm. No gender |
| co-ruler | another player in the same realm, with the same rights |
| steward | the careful helper who runs a realm while its player is away |
| hearth | the fireplace as the heart of a home. "Hearth Age" is the first age, "First Fire" and "Hearth Tree" belong to it |
| town hall, hall | the building that founds a town and claims its land |
| citizens | everybody who lives in a realm, as a number |
| townsfolk | the same as people with names, whom one can follow |
| free hands | citizens without a job |
| happiness, health | how content and how healthy the people are, in percent |
| knowledge | what scholars make. It pays for technologies |
| culture | what theatres and the like make. It widens the borders |
| legacy | the score of a realm, made of people, land, wonders and more |
| prestige | fame from deeds, one part of the legacy |
| great deed | something only one realm of an era can hold, such as the most wonders |
| saga | the chapters of a realm's own story, done one after another |
| era | the time between two endings. The world plays on after one |
| age | a step of technology, such as the Bronze Age |
| wonder | a great building that exists once in the world |
| governor | leads a town. Has a temper, a quirk and wishes |
| focus | what a town is known for |
| decision, story | a short event in which the player chooses an answer |
| chronicle | the book of what has happened |
| gazette | the newspaper of a season, a little silly |
| squad | the smallest unit one can order around |
| raiders | bandits who belong to nobody |
| truce, non-aggression, alliance | steps between war and friendship |
| faith, tenet, stance | an invented religion, one of its rules, how the realm treats others. No allusions to real ones |
| agent, errand | a kind spy and their task. Nothing cruel happens |
| hero, calling, craft, knack | a named adventurer, their trade, their skills, a small talent |
| expedition | a journey of heroes, with scenes on the road |
| relic | an old thing brought home from one |
| omen | the sign that a flood or another danger is coming |
| legendary beast | a single great animal that can be hunted, won over or left alone |
| levee, cistern, fire watch | buildings against flood, drought and fire |
| tile | one square of the map |
| Workshop | where players make maps, scenarios and mods |
| code | what friends type in to join a game |

## How long it may be

The interface grows with texts up to 40% longer than in English, and long sentences wrap. Be brief in these places:

| Where | Room |
|---|---|
| technologies | 18 letters, then they end in "…" |
| words under the numbers at the top (Content, Fair, Spring) | 10 letters |
| tabs of a window | 14 letters. On small screens only the pictures are left |
| buttons | 24 letters |
| titles of windows and stories | 30 letters |
| buildings | 15 letters, then they end in "…" in the build menu |
| units and goods | 20 letters |

For Chinese and Japanese count two letters for each sign.

## Try it

```sh
cargo run --release -p hm-texts -- check         # places, plurals, tags, dashes and missing texts, with a line for each mistake
cargo run --release -p hm-texts -- stats         # how much is done
cargo test --release -p hm-texts                 # the same, and whether the fonts have every letter you used
godot --headless --path game --script res://tests/ui.gd -- --language=de     # opens every window and fails if a text is cut
```

In the game, the button with the globe on the title screen and the top of the settings change the language at once. The game reads the
file when it starts, so for changes to it no build is needed.

When the English texts have changed, `cargo run --release -p hm-texts -- update` brings all files up to date: new texts are added empty,
changed ones get the old translation as a guess marked `fuzzy`, with the old English above it, and translations of removed ones are kept at the end. It does not matter which program has saved the file.

## Letters

| Languages | Font |
|---|---|
| Latin and Cyrillic | Hearthmoor Body and Heading. Great titles use Heading where the blackletter lacks letters |
| Simplified Chinese | `HearthmoorSC.ttf`, the 6763 signs of GB 2312 but for some rare ones |
| Japanese | `HearthmoorJP.ttf`, the signs of JIS X 0208 |

A sign that a pixel font does not have is taken from the fonts of the computer and looks out of place. The test names them. Chinese and Japanese lines break
between signs by themselves, following the usual rules for punctuation, so do not add spaces. Languages written from right to left and those that
join their letters need a font first.

## Typing with a gamepad

Players with a gamepad write on a keyboard on the screen. It has the letters of German, French, Spanish, Portuguese, Polish and Russian, and for all others
those of English. For another language add its rows to `LAYOUTS` in `game/ui/pad/on_screen_keyboard.gd`, 12 keys wide and 6 rows high at most, and if it has an
alphabet of its own a line in `ALPHABETS`, so that a key changes to Latin letters for codes and addresses.

**Chinese and Japanese cannot be typed on it.** That would take a program that turns sounds into signs. Names of rulers and worlds in these languages are typed
with a real keyboard and the input method of the computer. With a gamepad alone, players write them in Latin letters.

## For programmers

Write the English where it is used, as a whole sentence with named places. Never glue sentences together: whole ones are put in a row with
`Say.sentences([a, b])` or `sentences(&[a, b])`, and lists with `many` or `words`, because Chinese and Japanese have no space there. A short word that
means two things, such as "Land" as an order and as ground, needs a context for each.

```gdscript
Say.t("{town} has fallen.", {town = name})
Say.n(count, "{n} ship", "{n} ships")
Say.c("what a squad is doing", "Resting")        # translators: a note stands here or on the line above
```

```rust
say!("{town} has fallen.", town)                 // simulation and server: a message, which each client says in its own language
say!(n => "{n} ship", "{n} ships")
known(def.name)                                  // a text from a table
```

Tables in GDScript carry `# translate` above them (`# translate "context": note` for more) and are said with `Say.known`, with the same context; `hm-texts check` complains if there is no text with it. What a kind of thing is called in the middle
of a sentence is its `inside()`, which only the kinds listed under `insides!` in `crates/content/src/texts.rs` have. Numbers go through `Say.num`.
Then run `hm-texts update` and commit `hearthmoor.pot`; a test fails if it is out of date. The language `en-XA` is made up while the game runs: English with accents and longer
words. `tests/ui.gd -- --language=en-XA` finds texts that are cut or that nobody can translate, and CI runs it.
