# Hearthmoor architecture

Hearthmoor is a top-down pixel-art civilisation manager in one shared, persistent, real-time world.
Anyone can drop in at any moment, rule, and leave; a steward keeps their realm running until they return.

```
crates/words      messages, languages, plurals and numbers
crates/content    static game data (no behaviour)
crates/protocol   wire types, views and codec
crates/sim        the world simulation: no IO, no clocks, no threads
crates/mods       maps, scenarios and mods made by players: reading, checking, packing
crates/server     tokio WebSocket server, sessions, replication, saves (library + binary)
crates/client     gdext cdylib: connection, world mirror, world renderer, embedded solo server
crates/texts      tool: collects all texts for translators and checks the languages
game/             Godot 4.7 project; UI in GDScript, everything heavy in Rust
tools/            asset generators (Python): pixel art, music and sound
```

Rules: the server is the only authority. The client never simulates rules, it only predicts looks
(placement previews, ambient villagers, interpolation). Solo play runs the *same* server inside the
client on a loopback port, so "open to friends" is just a bind address.

## Languages (`hm-words`, `hm-texts`, `game/lang`)

Players of one world may speak different languages, so nothing but the client ever finishes a sentence. The simulation and the server write *messages*:
`say!("{town} has fallen.", town)` is a `String` that holds the English text, open, and what belongs into it, between control characters. Names and
chat are cleaned of those. Messages can be put into messages. They are saved and sent like any text, which is why old saves load: a sentence without
control characters is shown as it is, so an old chronicle stays English. The server may be a stranger's, so reading a text takes and gives no
more than its length allows, and nothing beyond 8 kB is read. What players send to a server is cleaned before it gets into a message.

- The client puts every text it hands to GDScript into its language (`crates/client/src/say.rs`, and `dict_of!`). The catalogue is a thread's own, as the
  book is. `say::turn_to` changes it; the interface is then built anew.
- `english(...)` is for logs, consoles and tests. `Display` of errors is English for that reason, and `word()` or `said()` is the message.
- Scripts use `Say` (`game/ui/core/say.gd`), a thin cover over the Rust class `Words`. Never `tr()`.
- `hm-texts` reads the sources and tables: `say!`, `mark!` and `Say.*` with literals, consts below `# translate`, and `hm_content::texts::all()`. It writes
  `game/lang/hearthmoor.pot`. Texts that players are shown without being in there are caught by `Words.watch()`, which `tests/ui.gd` uses.
- The server's console, its logs and its command line are English only, and so is the refusal of a client of another version, since that one may not know messages.
- Mods bring `lang/<code>.po`. `Mod::speech` keeps what translates texts of the mod itself, and the client adds it to its catalogue.
- `en-XA` is English in fancy dress, made at run time (`dress_up`): longer, with accents. Names that are put in stay plain.

[TRANSLATING.md](TRANSLATING.md) has the format and the rules for writing texts.

## Simulation (`hm-sim`)

`Sim` owns everything and is advanced by `step()` at `TICKS_PER_SECOND`. Same seed + same commands = same world.

```rust
pub struct SimConfig { pub seed: u64, pub width: u16, pub height: u16, pub ai_civs: u16, pub raiders: bool,
                       pub protection_ticks: u32, pub rules: Rules }   // Default: 256x256, 5 AIs, raiders on
pub struct Rules { pub map: MapKind, pub age: Age, pub temperament: Temperament, pub might: RaiderMight, pub pace: Pace,
                   pub scenario: Option<Scenario>, pub wildness: Option<Wildness> }  // Default: the usual game, with normal wildness
pub enum Controller { Human, Steward, Ai }
pub struct CivSpec { pub name: String, pub culture: Culture, pub controller: Controller }
pub enum Audience { All, Civ(CivId), /* any civ that can see the tile */ Seen(Pos) }
pub enum SimEvent { Notice(Audience, Notice), Fx(Audience, Fx) }

impl Sim {
  pub fn new(cfg: SimConfig) -> Self;                       // generates the map and spawns AI civs
  pub fn step(&mut self);
  pub fn tick(&self) -> u64;
  pub fn size(&self) -> (u16, u16);
  pub fn tile(&self, p: TilePos) -> Tile;
  /// Increments whenever any tile changes.
  pub fn tiles_revision(&self) -> u64;
  pub fn spawn_civ(&mut self, spec: CivSpec) -> Option<CivId>;   // None if the world is full
  pub fn set_controller(&mut self, civ: CivId, c: Controller);   // Fallen civs cannot be controlled
  pub fn command(&mut self, civ: CivId, cmd: &Command) -> Result<(), CommandError>;
  pub fn drain_events(&mut self) -> Vec<SimEvent>;
  pub fn world_info(&self) -> WorldInfo;                    // speed is filled in by the server
  pub fn sight(&self, civ: CivId) -> &[Sight];              // row-major; allies share vision
  pub fn can_see(&self, civ: CivId, p: TilePos) -> bool;
  pub fn buildings_for(&self, civ: CivId) -> Vec<BuildingView>;  // currently visible, detail only if owned
  pub fn units_for(&self, civ: CivId) -> Vec<UnitView>;
  pub fn pois_for(&self, civ: CivId) -> Vec<PoiView>;       // explored
  pub fn own(&self, civ: CivId) -> OwnCiv;
  pub fn civs_for(&self, civ: CivId) -> Vec<CivPublic>;     // `rulers` left empty; server fills it
  pub fn market(&self) -> (Vec<f32>, Vec<Vec<f32>>);
  pub fn lobby(&self) -> Vec<LobbyCiv>;                     // `rulers` left empty
  pub fn capital(&self, civ: CivId) -> Option<TilePos>;
  pub fn save(&self) -> Vec<u8>;  pub fn load(bytes: &[u8]) -> Result<Self, LoadError>;
}
```

`SimConfig::scenario(s)` is the world of a scenario. `Sim::waiting()` is true until somebody founds a realm in it, and
`Sim::open_seat()` names a realm that is kept for whoever comes next.

Late joiners get a fair start: a good site away from strong neighbours, starting stock and known techs scaled to the
median living civ (never better than it), and `protection_ticks` of truce that ends early if they attack someone.

### Governors, towns, deeds and the chronicle

`Civ::life` (`life.rs`) holds everything a realm is beyond bread and bricks. The rules live beside it:

| module | rules |
|---|---|
| `governors` | three candidates now and then, one chair for each town and one in waiting, levels, pleas, retirement, gossip |
| `towns` | focus (renown and rank), better halls (`Building::tier` of a town hall), projects |
| `stories` | dilemmas with sequels, about neighbours or governors, and the yearly festival, which is a dilemma too |
| `deeds` | the saga of each realm and the race for the great deeds |
| `chronicle` | events, a measurement of every realm every few minutes, and eras (`Sim::annals`) |

- Effects of governors, focus and projects go through `life_mods`. Those that are `Effect::is_local` change the output of
  buildings that belong to that town. All others are felt by people, so they count by the share of the realm living there.
- `Dilemma::ALL` holds ordinary dilemmas, sequels (raised only by an earlier answer) and festivals (`Dilemma::feast`). The
  last option of each must be free: it is what silence means.
- The first era ends when the Hearth Tree is finished, each later one when every deed that can be outdone has been.
  `Sim::end_era` names it after the winner, who keeps a laurel, and the world plays on. `raise_goals` sets each deed of the new
  era beyond what anyone has reached by then. A deed nobody can do in this world (`deed_open`) is left out.
- `chronicle_for` shows a realm its own story, that of realms it has met, and public news. When an era ends, everything up to
  that moment becomes known to all. The server sends it as `ServerMsg::Chronicle` when `chronicle_revision` changes.

### People

`folk` keeps a register of everybody (`Folk::realms`, one `Register` for each realm). The economy settles how many live in each house, work
in each workshop and march with each squad, and stays the only authority; every four seconds `Sim::tend` brings the register back in line
with those numbers. That is when people are born, arrive, move, marry, change jobs, fall out and die. If the numbers say that three people
are missing, `next_to_go` finds out which three and why.

- A `Person` is about 30 bytes: a name (places in the tables of `hm-content`), a birthday, home, duty, partner, parents and a few `Page`s
  about what has happened to them. Looks, temperament, lifespan, beliefs and thoughts are worked out from the id and the state of the world.
- People have a birthday every season (`TICKS_PER_BIRTHDAY`), so that a child of the first year can be a grandparent by the last age.
- `fame` compares the realm with how it was four seconds ago. What has changed goes into the gazette (`Item`) and sometimes makes somebody known
  (`Sim::honour`). The famous have tiny effects, become governors and agents (`folk_volunteer`), and get a stone. So do people the ruler follows.
- `mind` weighs everything somebody could be thinking about (`Cue`) and picks by day. `paper` prints the gazette when a season ends, for realms with
  a player or a steward.
- Dice come from a generator of their own. Apart from the effects of the famous, their offices and the dilemmas about people, nothing here reaches
  the rest of the world.
- Hooks elsewhere are single calls: `lose` (a building came down), `end` (a squad is no more: how, and how many are citizens again), `made` (tools),
  `folk_captured` (a town changes hands with everybody in it), `folk_hears` (a dilemma was answered), `folk_feast`, `folk_office`. Whatever has a
  cause is noted down when it happens. The register would only see the numbers change, and which realm looks first is chance.
- `vacate` clears up after candidates and agents who have died. Somebody else takes the chair or the errands.
- Each realm remembers foreign stones as it last saw them (`Register::met`). What it has not seen is not sent.
- What players see: `folk_places` (who lives or works somewhere, on request), `person` (one of them, on request) and `folk_view` (notables, stones, feuds
  and gazettes, sent when it changes). Foreigners get faces and names, and only of homes in sight.

`cargo run --release -p hm-sim --example folk -- 1 90 10` walks through a town and talks to people. Use it to read new lines in their place.

### The wild

`nature` gives the land a will of its own, if `Rules::wildness` is set. Without it (scenarios and the guided first game, unless their
table entry opts in) everything in here is inert. It rolls its own dice, so such a world runs exactly as if the module were not there.

| module | rules |
|---|---|
| `woods` | felled woods thin out to stumps, then saplings, then trees again; foresters hurry them; beavers dam streams |
| `hazards` | floods, droughts, wildfires, blizzards, great storms, locusts and quakes: where, how hard, what they do and what stays behind |
| `beasts` | herds and packs, hunting, bold wolves in hard winters, and one legendary beast of each kind with its trail of sightings |
| `relief` | help sent to neighbours, and what they think of it |

- A hazard is always foretold: `HazardStage::Omen` for `HazardDef::warning` seconds, then `Raging`, then `Aftermath`, during which help still
  counts. Each realm has a `Fate` that says when something may next go wrong. How hard it hits (`force`) grows gently with age and wealth, and
  realms that are young or protected are spared the worst.
- Floods, silt, fire and ash are on the map (`Tile::cover`), so they go out as ordinary tile changes. Region hazards (drought, blizzard, storm,
  locusts) send nothing but their place and radius; `hazard_reaches` says for both sides which tiles that covers.
- `Building::trouble` and `strain` are what a hazard does to a building. `going` slows squads, `nature_mods` changes output.
- Animals walk in straight legs (`Walk`), and whoever knows a leg knows where they are at any tick. Nothing is sent until the next one.
- Buildings that help (`Levee`, `Cistern`, `FireWatch`, `ForesterLodge`, `HuntingLodge`) are offered only in worlds with wildness (`BuildingKind::is_wild`).
- `ai/wild.rs` prepares, sends help and settles what the dilemmas ask. Stewards prepare too, but never send anything away.
- For tools and tests: `Sim::provoke(civ, hazard, bite)` and `Sim::summon(civ, legend)`.
  `cargo run --release -p hm-sim --example wild -- [seed] [minutes] [realms] [wildness]` prints what a world went through.

### Heroes and expeditions

`heroes` lets a few people of a realm take to the road. Like nature it rolls its own dice. Scenarios and the guided first game go without
(`Sim::heroes_on`).

| module | rules |
|---|---|
| `band` | who asks to be a hero, what they learn, leading a squad, wounds, retiring and dying |
| `relics` | where each of the one-of-a-kind relics lies: hidden, in a store room, carried or on display; gifts and trades |
| `sites` | the places on the map, which are visited once, fade and are replaced by others elsewhere |
| `trips` | expeditions from setting out to coming home, friends who join, and the First Fire |
| `look` | what a realm gets to see: `heroes_for`, `parties_for` |

- A hero is a `Person` of `folk` with a calling, so they have a home, a family and a grave, and age like everybody else. Their page of life and
  the chronicle tell what became of them.
- An expedition is a row of scenes from `content/src/heroes/scenes.rs`. `Sim::trip_odds` weighs the craft a choice asks for against who went, what they
  carry, what they packed and who is hurt. A party that gets no answer in time takes the careful way, which never kills, so an absent ruler
  loses nothing but a chance. What an ally advises is shown to whoever decides and never counts as an answer. Stewards answer scenes and send nobody.
- `SceneWin` asks and then tells how it went, from the page that the answer has added to the story. It stays until it is put away, and the next
  question gets a window of its own (`HeroesDesk`). There is no notice of an outcome unless nobody answered. A party that is lost goes to `past`
  with `lost` set, under the number it had, so that the last page can still be read.
- A party on the map walks in straight legs (`Walk`) of about six tiles, like animals. Half way there is a camp with a scene. A way of a single
  leg has neither. Off the map (`Quest::FarIsles`, `LongRoad`, `FirstFire`) there is only a clock.
- One allied realm may join while a party gathers. Both see all of the story, the owner decides, the other can advise. The finds are shared.
- Five pieces of a torn map open the way to the First Fire. The first realm to see it earns the deed `the_first_hearth`. The world goes on afterwards.
- Realms know places they have explored, as they last saw them. They see parties of others only in sight, and never whose hands a relic is in.
- Views carry the tick at which something ends instead of what is left of it, so running clocks are not news.

### Faiths and agents

`faith` keeps `Sim::faiths`: the creeds that have been founded, and a *flock* for every town, the share of its people who follow
each faith. Every five seconds each town hears a voice for each faith, from its own shrines, temples and cathedral, from
neighbours within earshot and from trade routes, and its flock drifts a little towards that. Pilgrims (`UnitKind::Pilgrim`) set
out by themselves and give a push where they arrive.
- A town *keeps* a faith from a share of 35% on. Its tenets then count there like the works of a town, through `life_mods`.
- A creed belongs to its founder, but its *keeper*, who gets the letters of followers abroad, is whoever holds the town where it
  began. A faith whose founder has fallen and that nobody follows any more can be founded again.
- `Life::stance` is tolerance or fervour. Apart from the small price of a tenet, only one's own
  choice of fervour can make people unhappy about a faith.
- Computer realms leave the last two faiths for others.

`agents` keeps a realm's `Cloak`: its agents and where each is (`Post`), the foreign towns it has seen, and how lately it was
harmed. An errand is a single order; travel, work and return take care of themselves. `Sim::circumstances` is the only place that
makes errands easier or harder, and the client is sent the finished odds with the reasons.
- Off limits (`barred`): allies, realms under protection and realms left to a steward. Harmful errands also stop at pacts and
  truces, and are not open to those who are protected themselves (`harm_barred`).
- After any harm nobody can harm the victim again for `AGENT_PEACE_SECS`, whoever they are. Agents who arrive meanwhile wait in
  the town (`Post::Waiting`), and when the peace ends one of them has a turn. `place_in_line` decides who: enemies at war and those
  the victim resents, then strangers, then friends (a trade pact, or gifts lately), and among equals whoever did it longest ago.
  So friends who rob a realm by appointment cannot keep its enemies out. An errand that takes nothing brings no peace.
  A realm has to wait `AGENT_GRUDGE_SECS` before it sends anyone to harm the same victim again. The victim always gets a notice.
- What a realm is told about a foreign town is what it last saw (`Cloak::seen`); guards, moods and the peace only while it has eyes
  on it (`TargetView::fresh`). The dice use the truth.
- Agents never die. Captives are let go after eight minutes if nobody pays or frees them. Stewards call everyone home.

### Scenarios and rules

`Rules` holds the choices for a new world. Their defaults must leave the usual game untouched, tick for tick.
- `Pace` is how many seconds of economy pass in a second of the world (`Pace::beats`). Marching, fighting, trade routes and the
  seasons keep their own time. Everything `OwnCiv` says per minute is per minute of the world.
- `Temperament` scales how warlike rulers are, `RaiderMight` the size of raids and the rest between them, `age` is the least any
  realm starts with (`Sim::head_start`), and `map` the shape of the land (`worldgen::generate_kind`).

A scenario is a row in `crates/content/src/scenario.rs`: texts, the world, what is counted (`Tally`), how it is won (`Contest`) and
what the founder starts with. Rules that a table cannot hold are in `scenario.rs` of the simulation, which keeps a `Trial` in the
save: when the clock started, one `Run` for each realm that takes part and how it ended. The hooks elsewhere are single lines that
do nothing without a trial: the season, forbidden buildings, founding, joining.

Who takes part, and what becomes of the world:
- The clock waits for the first founder, and until then nobody can take over a realm. Whoever founds a realm in the first two
  minutes (`MUSTER`) was there at the start and gets a `Run`, with the gifts, oaths and walls that go with it. In Two Hearths the
  only other `Run` is for the town that is kept for a friend (`Sim::open_seat`), whenever that friend turns up.
- Whoever founds a realm later (`Trial::late`) plays along in an ordinary way: no gifts, no oath, no medal, and their realm is in
  nobody's tally, neither as a rival nor as a partner. In Two Hearths they are allies all the same.
- A `Run` belongs to its realm, whoever rules it. So does being a rival: taking over a rival brings no medal, and it stays one.
- When every run is over, the world is an ordinary one for good. Oaths and winters end, and founding a realm starts nothing.
  Another try takes a new world: "Try again" for a host, a new save file for a dedicated server. Neither happens by itself.
- `Sim::stage` tells the lobby which of these a newcomer can expect.
- `Sim::set_world_id` gives each new world a random number, which `TrialView` passes on, so that a client writes down a game once.
`cargo run --release -p hm-sim --example scenario` lets the computer play them; a test demands that it earns a medal in each.

`first_hearth` is the guided first game, with one pupil: the first founder, or whoever founds a realm after the pupil's has fallen.
It gives no medals: the neighbour teaches Trade on meeting, and one band of raiders comes
once there are two squads, or after a while. What the adviser says and waits for is up to the client, see below.

`worldgen` and `pathfind` are pure modules with no knowledge of `Sim`.

The sea (`naval`, and `ai/sea` for computer realms). Ships are units, `UnitKind::is_ship`, and share movement, combat and
trade with squads: every question about where something can go takes a `Mover`, an owner plus whether it floats. `Land`
numbers the connected stretches of water as it does those of land; *open water* is one of at least 900 tiles, and a
*berth* is a tile of it beside a building.
- Bridges never block ships, they only slow them down, so no road can cut the sea in two.
- Passengers are taken out of the unit table and kept in `Unit::cargo`. They are nowhere else in the world: nothing can
  see, hit or order them, but they are paid, counted and saved. A ship that sinks takes them along.
- `Order::Board` and `Order::Land` are worked off by `naval_step`, and so are the rounds of fishing boats (`Trip`).
- Swords cannot strike ships (`can_strike`). Frigates hit buildings as siege engines do, but as everywhere only troops
  on foot take a town. Ships are mended beside a dock or shipyard only.
- Pirates are raiders with ships: a cove is a `Camp` like any other and shares `Civ::next_raid`, so realms by the sea are
  not raided more often than others. They only bother realms with a dock or shipyard.
- Starts are on the largest landmass, or on several in worlds of islands and of two lands (`Gen::homelands`). More islands are raised
  in the open sea around them, some with room for a town.

AI and stewards (`ai`) act only through `Command`, exactly like humans. Stewards play conservatively: they keep people
fed, repair and defend, and never declare war, found towns, tear things down or spend below a reserve.

## Server (`hm-server`)

```rust
pub struct ServerConfig { pub bind: SocketAddr, pub name: String, pub password: Option<String>, pub max_players: u32,
                          pub save_path: Option<PathBuf>, pub autosave_secs: u32, pub solo: bool,
                          pub abandon_after: Duration, pub sim: SimConfig }
/// Runs on its own thread with its own tokio runtime. Dropping the handle stops and saves.
pub fn spawn(cfg: ServerConfig) -> anyhow::Result<ServerHandle>;   // ServerHandle { pub addr: SocketAddr, .. ; pub fn stop(self); pub fn door(&self) -> Door }
/// Lets more people into a running server by listening on a second address. Whoever is playing notices nothing.
impl Door { pub fn open(&self, bind: SocketAddr, max_players: u32) -> anyhow::Result<SocketAddr>;
            pub fn open_for(&self, bind: SocketAddr, max_players: u32, guests: Guests) -> anyhow::Result<SocketAddr>; }
```

The server a client talks to may be a stranger's. So `bound` (`crates/protocol/src/bounds.rs`) goes over every message as soon as it is decoded,
and cuts names, texts and lists that are longer than our own server would ever send them. It names every field there is, so a new one does not
compile until somebody has decided about it. The tests of the server check that nothing honest is cut. `GameClient` then takes on no more in a frame
than it can show, and of a flood of notices, chats, pings and effects only the latest. Whatever opens a window or plays a fanfare comes once.
A handler that builds something, starts a timer or adds to a list for each signal needs a limit across frames as well, as `EventBanner` has.
A server that shows more units, buildings, places or people than any world has (`Mirror::is_overfull`) is left for good.
What has to wait for the main thread is limited by `BACKLOG` in `net.rs`: from there on the game stops listening, and the server gets stuck
with whatever else it wants to say. Silence means nothing then, orders still go out, and an honest server sees its pings unanswered and
says less. `scripts/flood.sh` has a hostile server try all of this on the real game. Run it after changes to the protocol or to what listens to it.

Join flow and message order are documented on `ClientMsg` / `ServerMsg`. Updates go out at 5 Hz and only contain what changed.
Solo games may pause; shared games never do. A scenario stands still until its first player founds a realm.

Coming and going:
- `Goodbye { reason, back_soon }`: a dedicated server that stops sets `back_soon`, and clients keep trying to return for ten
  minutes. A host who quits an open solo game does not: guests are told that the world was closed.
- A connection that drops is replaced within the `grace` period without anyone else noticing. The client keeps its picture of the
  world, camera and selection, and the first update after `Welcome` corrects it. That first look always ends with `Market`;
  whatever it did not mention is gone (`Mirror::confirm`).
- `Join(Auto)` from someone who already plays is ignored, and clients answer only the first `Lobby` of a connection.
- When the last ruler of a realm goes or loses their connection, `away` takes a census and collects bad news. When they
  return they get a few notices: days passed, people, buildings, a new age, and trouble. It is kept in the save.
- Clients never send the same token to two servers: it is derived from `user://identity` and the address dialled
  (`files::identity_for`). Only the embedded server gets the identity itself, so solo saves do not depend on an address.
- Only the server of a solo game knows a `host`, who may change the speed and is exempt from the limits per address.
- That host is whoever comes from this very computer, through the ordinary door. See below for those who only seem to.
- `Tuning::time_lapse` runs the world faster than real time, for soak tests and for ageing worlds (`examples/bots.rs`).

### Online play with a code

[Lilypad](https://github.com/PNRxA/lilypad) finds a way between two computers that know the same short code and pretends to both games
that the other one is on `127.0.0.1`. `hm_server::online` is the hosting side, for the game and the dedicated server alike, and
`crates/client/src/online.rs` the joining one. It has threads of its own, and nothing the game asks of it waits.

**Hosting.** All guests seem to come from this computer, where a solo game knows its host. So they get a listener of their own
(`GuestDoor`, `Door::open_for`), and Lilypad hears of no other. Right after accepting, their address is replaced by a stand-in
from `PeerTable::guest_ip`, one for each guest, which all limits then count. Nobody at this door is ever local, `X-Forwarded-For` means
nothing there, and strangers who find the port on this computer have to answer the same question as everybody:

**Who is it?** A token as sent to addresses would be worthless here: a dishonest host could use it to pose as a player elsewhere, and
derived from `127.0.0.1` it would be the same for everybody's world. Instead the server speaks first:

1. `ServerMsg::Challenge { world, nonce, deed, lasting }`: the public key of the world, whose secret half is kept in its save, and a number
   for this connection. The `deed` is signed with the key of the world and names the host. The game checks it before it says anything, so
   nobody can claim to be a world they do not have, and find out which of its players has just come to them.
   Older saves get such a key when they are first loaded.
2. The game derives a key for this world from `user://identity` (`files::seed_for`) and answers with `Hello { token: public key, signature }`.
   What it signs (`hm_protocol::oath`) contains both numbers and `Joining::host_id()`, the key that the host has proven to own.
3. The server checks that with its own `Hosting::host_id()` of the moment, never with one that the guest names. Somebody in between, who
   passes the question of another world on to a guest, gets an answer for the wrong host. That holds for whoever runs the Lilypad server too.
   A wrong signature ends the connection and never leads to a new seat. The ordinary door in turn refuses signatures.

**The password** is never sent to a guest door. The game proves that it knows it (`Hello::watchword`), for this world, this connection and
this host, with a key that takes a moment to derive from the password. A dishonest host who hears it can only guess at the password, slowly.
The ordinary door still gets the password itself, which is why HOSTING.md recommends TLS there.

So a friend is the same person in the same world whatever its code is today, the hosts of two worlds cannot find out that they know the same
player (unless one has a copy of the other's save), and coming back works for worlds that are hosted anew each evening. Seats of keys and of
tokens are hashed differently, since a key is no secret. The key of the host does not change with `new_code()`, so guests who stayed can
lose their connection and come back. Whatever the client files about a host goes under `lilypad:` and that key, never under the address or
the code. What this does not do is to protect somebody new, who has no seat yet: a player who types the code of a dishonest host plays in
that host's world, or through them. Somebody who comes to a dedicated server by address and by code is two people.

**Limits for all guests together.** Joining with the code again gives a new stand-in, so a limit for each guest stops nobody. The door has
limits of its own as well: seats (`Guests::seats`; a dedicated server keeps some for the ordinary port), realms that newcomers may claim
in ten minutes, questions for a share in a realm, and wrong passwords. `keep_house` shows out who has been with Lilypad for 30 seconds without a
connection to the game (`Tuning::guest_patience`). When places run short that takes about 4 seconds, and those go too who have been in the
lobby for longest, 6 seconds at least, or 15 after they first asked to share a realm. They hear `CROWDED` and may come back at once. Nobody
goes whose seat waits for them. Whoever is cut off by Lilypad without a word reads that they can try again: only `REMOVED`, which the
game server says itself, means that the host wanted it. `max_guests` is well above the seats for that reason.

**Guessing the password** (`guesses.rs`). A stand-in has one guess. The game joins anew for every try, so players do not notice. All guests
together have 40, and one more each second; beyond that they wait for 5 seconds at most and are then told to come back later. A Lilypad server
since 0.2.0 lets one address join 30 times and then every other second, so one address never uses this up. Somebody with many can keep
newcomers out for as long as they go on, but not those whose key has an account in the save or has already shown the right password: they
have one free guess, which they get back if it was right. Right ones cost nothing. There is no other secret to guess at this door: seats open
to signatures.

**Removing a guest** (`Door::banish`) holds for every key that has been seen from them, as long as the server runs. This includes a key
that they show only afterwards, if they were removed before they had said who they are. Their seat ends at once, so does any share in a
realm, the host's own included, and a realm of theirs goes to the computer. Somebody with a new key and the current code is a new person,
which is why the game changes the code each time. A dedicated server keeps its code and has `--new-code`; its owner talks to it through
`control.rs`: a port on this computer alone, and a secret in a file beside the save.

**What a guest can get hold of**, and what becomes of it. "The same guest" means one stand-in address, one line in the host's list. Lilypad
does not tell us that somebody who joins again is the same person, so where the third column says so, a guest who keeps joining again can
still be a nuisance until the host removes them. That changes the code of an open game. On a dedicated server it takes `--new-code`.

| What | After a removal | Can one guest take it from all others? | Returning after a crash |
| --- | --- | --- | --- |
| Keys (`Game::seen`, 32 each) | all they have shown are banished; a 33rd is refused, so there are no others | no | same key, another address |
| Seat | ends at once, also while it waits for them to reconnect or after they have left | if they join again for more, until all `Guests::seats` are taken; the others belong to those who come by address | kept for 30 seconds (`Tuning::grace`), then as for newcomers |
| Realms of their own | go to the computer, for others to take, also those they left before | no more than claims allow | theirs until somebody takes it over |
| Share in a throne | forgotten, in the save too | only if its rulers let them in | theirs while the account has it |
| Claims (8 in ten minutes for all) | given back, with those of everybody who is not here any more | 2 for each guest, so it takes four joins | not needed |
| Question to the rulers | withdrawn, and may be asked by others at once | one for each guest in 20 seconds, three for all, so it takes three joins; it keeps a place at Lilypad for 15 seconds, once | asks again |
| Tries to join, bytes of mods | end with them | no, they are counted for each guest and not renewed by a new connection | a new allowance |
| Chat, pings on the map, questions about people | end with the connection | no, counted for each connection | a new allowance |
| Connections (3 each) | closed | no, there are enough for every place at Lilypad | not counted with the old ones |
| Wrong passwords (one each, one a second for all) | end with the connection | no. With many addresses they can keep newcomers out, see above | does not wait |
| Place at Lilypad | ends | not for longer than a few seconds, see above | a fifth of the places is kept free |

**Who has left** stays in the list (`Book` in `online.rs`) for ten minutes and can be removed like everybody else. Their key would open
their seat, or their share of the host's throne, whenever they come back. The last 12 are shown, those who have ruled first, and whoever
has come back as another guest is there only once. `Online::ban` works on this list and not on connections, and says so if nobody was removed.

A removal cannot reach what the same person got under another key while they were another guest, if they are not here at the time: such a realm
stays with its steward until it counts as abandoned, and that key still opens it for whoever has the current code.

**Slow lines** (`flow.rs`). Between the server and a guest sits Lilypad, which takes megabytes before a slow upload can be noticed, and the
guest would play in the past. So a ping follows every batch of news, and the server counts what has not been answered. The window grows
while answers come quickly and shrinks when they come late. While it is full, nothing more is queued: the next update has everything that has
changed since the last one, so guests get fewer updates, but of the present. What counts as late depends on the quickest answer so far. If
answers stay slow, the server holds the world back twice a minute at most until an answer has next to nothing before it, because the line
itself may have become longer. One rule stands above all of this, whatever the answers say and whatever else is sent: 1.5 seconds after the last
news of the world has arrived there is more, and if it does not arrive, 9 seconds after it was sent. On a line that needs longer than that for
one update the wait is twice what the last one took, and doubles while nothing arrives, or the guest would fall behind without end.
Questions about people wait until the guest has caught up. The first tiles come in portions for the same reason. This holds for
players at the ordinary door too.

**Joining.** `Target::Code` is a stranger's server like `Target::Remote`: none of what the own server may do (`ours`), mods are
checked on arrival. The address is dialled and otherwise never mentioned, not in errors either. When the connection to the game breaks,
the client asks Lilypad why. If the host has removed us or has closed the world, that ends the game. In all other cases it looks
for the same code again: for ten minutes if the server said that it will be back, as dedicated ones do, and else for two, or one if nobody
has that code any more. `Error::CodeNotFound` can also mean that the host has another code since a moment ago, or hides addresses now and did
not before. In the second case the next attempt works, as it asks the Lilypad server anew. In the first none does, and the text says so. `code_state()` tells the menus whether the code is of any use after the end. Menus remember a code only if
the challenge said that it is `lasting`.

**Versions.** What the games say to each other has `PROTOCOL_VERSION`, which Lilypad compares before anything else. Lilypad has versions of
its own: since 0.2.0 a guest shows in the first handshake that they know the code, or gets no address of the host. So Hearthmoor up to
0.2.1 (Lilypad 0.1) cannot join a newer host with a code. The Lilypad server tells them so with `NEWER` in place of a version, which they
show as "Your game is older than your friend's." Lilypad servers before 0.2.0 do not know that, and those guests read that the host could not
be reached. The host hears of neither, so its window says what to do if a friend cannot join. Newer games can join older hosts. Joining by
address has nothing to do with it.

**Long games.** A Lilypad server lets a host or guest use it for 48 hours at a time. `Hosting` gets a new leave by itself, also after the
server has started again or has another key, and the code stays. A guest gets one only by joining: if theirs has run out when they lose the
relay, their game looks for the host again as described above, which joins anew (`a_long_game_outlives_the_lilypad_server`).

**Which Lilypad server.** The variable `LILYPAD_SERVER` when the game runs, else the one it was built with, which only released versions
have. Set but empty, or `off`, it turns online play off; without any, menus say that it is not set up. A dedicated server
is built with the same address, but goes there only with `--join-code` (`online::address`), and an empty variable counts as none there,
because compose files pass such on. `release.yml` has the address at the top and looks for it in everything that it has built.
`platforms.yml` has it once more, for the library that it tests.

**The key of a world.** A dedicated server keeps it beside the save, as `<save>.lilypad.key` (`online::key_file`), so every world has its
own code. A lock keeps two servers from the same file, and one that finds a copy of its key in use beside it goes on without a code. Worlds
hosted from the game have no file and get another code each time.

**Addresses and routers.** Two players who meet learn each other's addresses, and the Lilypad server sees everybody's. Lilypad also asks
the router for a port (UPnP, NAT-PMP, PCP), which we leave on, because it often makes the difference between a direct way and a relay.
With "Hide my IP address" (`relay_only`) everything goes through that server and no router is asked. If a guest chooses it, the host does
not learn their address; the host's own goes on being sent. If the host does, or a dedicated server has `--hide-addresses`, it goes for
everybody who joins: Lilypad tells the guest's side before it connects to anything (`Invitation::host_hides`), and guests or Lilypad
servers from before 0.1.5 are refused. A host whose Lilypad server is that old gets no code but `Error::ServerCannotHide`. Hosting and
joining have a setting each (`hide_ip_hosting`, `hide_ip_joining`), in the window where one does it (`OnlineWin.hide_box`). What the host has
decided is shown while connecting, in the lobby and in the menu of the game, and never becomes the guest's own setting. Whoever goes
back to a world does so as they joined it.

**The last word.** Whoever is removed, refused or left behind by a server that stops has to hear why, and whether to come back, even if
their game was stuck or their line is slow. Once a socket is closed on one side, the first word from the other makes the systems throw away what
is under way, and on Windows also what has arrived and was not read yet. So after a goodbye the server asks for no more answers, and goes on
reading until the client has hung up, for 5 seconds at most, or 1.5 when it stops itself. The game reads through `patient.rs`, which takes everything
that has arrived before it says anything, and goes on reading when nobody hears it any more.

**Closing.** The server stops first, saves and says goodbye while the way still exists, then `Hosting` is dropped, and at the end of the
program `Lilypad::shut_down` comes last and takes half a second at most, also if the Lilypad server hangs.

**A connection that is gone** must not end the game. On Linux, writing to one raises SIGPIPE, which ends a program that does not ignore it, and
Godot does not. So every thread of ours that has to do with sockets begins with `sigpipe::block` (`crates/server/src/sigpipe.rs`), and
Lilypad does the same in its own since 0.1.6. A new thread or runtime of that kind has to do so too, unless one of these starts it. Tests are
Rust programs, which ignore the signal: to see what it does, set it back first, as `a_connection_that_is_gone_does_not_end_the_game` does.

**The library stays loaded.** Once `Lilypad::new` has been called, the operating system keeps our library in memory until the process
ends, because Lilypad's threads may still be running in it. For the game that changes nothing. The Godot editor, however, could not
reload the extension after a build any more and would ask for a restart. So nothing that runs in the editor itself may start Lilypad:
no `@tool` script, no class of ours with `#[class(tool)]`. A game started from the editor is a process of its own.

**A full game.** The game server counts the seats and refuses whoever is one too many. Lilypad's own limit is twice as high and more
(`online::max_guests`), because it notices only after half a minute that somebody's game has crashed, and they should be able to
return to their seat at once.

Tests: `crates/server/tests/online.rs`, `online.rs` in the client, and `scripts/online.sh` with two real games. All start a Lilypad
server of their own.

## Made by players: maps, scenarios and mods

`crates/mods` (`hm-mods`) reads, checks and packs everything players make. It is data from strangers, so the rules are strict:
nothing in it is ever run, no name in it is ever used as a path before it has been checked, every number has a range, every list a
length, and every text a size. A file that breaks a rule is refused with a sentence that names the file and the field.

**Format.** TOML: people can read and write it, it has comments and long texts, and mistakes can be reported with a line. A map is TOML
too, with one letter for each tile, so that it can be looked at, compared and repaired in any editor. Pictures are PNG.

| module | job |
|---|---|
| `read` | a TOML table that knows where it is, so that every complaint names file, entry and field; unknown fields are complaints |
| `limits` | every limit there is, in one place |
| `map` | `MapFile`: tiles, starting places, sites, camps, herds. Text to map and back |
| `check` | why a map cannot be played, or not well, in plain words |
| `edit` | the tools of the map editor: brushes, fill, rivers, mirrors, undo. No Godot in it |
| `scenario` | `Source`: a map or a seed, realms, rules, goals, happenings, endings. The scenario editor changes the table of the file itself |
| `package` | `Mod`, what one contains, and `compile`, which turns the chosen mods and scenario into a `Book` and how it looks |
| `rules` | what files may say about buildings, units, stories, conditions and outcomes, with the range of every number |
| `art` | pictures: PNG to plain pixels, with limits, so that the engine never decodes anything from a stranger |
| `loadout` | what one world is made of: mods, perhaps a scenario, perhaps a map. Whatever comes out can be played |
| `pack` | several files in one: the thing that is exported, and sent to whoever joins |
| `library` | the folders on disk. The only module that touches files |
| `samples` | the examples that come with the game, read like everything else |

Around it: `kept.rs` in the server (what a world and its save need, and handing it out), `packs.rs` in the protocol, `packs.rs` in the client (fetching
and checking on the network thread, which hands over the finished book), and `workshop/` in the client (the `Workshop` class).
[MODDING.md](MODDING.md) is the guide for players; `crates/mods/tests/guide.rs` reads every example in it and compares its lists of ids with the game.

### The book: how added content gets into fixed tables

`BuildingKind`, `UnitKind`, `Dilemma` and `Scenario` stay enums with tables, because saves, messages, art and a few hundred `match`es
depend on that. Added content uses two things on top:

1. **Spare places.** These four enums end with a fixed number of variants without a meaning of their own (`Added1`, `Added2`, ...:
   8 buildings, 8 units, 32 dilemmas, 1 scenario). `ALL` lists only what is built in, so everything that goes through a table is as it
   was; `COUNT` includes the spare places and sizes arrays; `in_play()` lists what exists in this world. An index on the wire or in a
   save therefore means the same for everybody who has the same book, and an index without a meaning is refused like any wrong order.
2. **The book.** `hm_content::Book` holds the definitions for one world: the built-in tables with the changes of the mods, plus what
   sits in the spare places, all as the same plain structs. `def()` and `name()` of the four enums, and the lists of names, look into the
   book that is open on this thread (`book::open`), and into the static tables if none is.

One world runs on one thread, so the book belongs to the thread: the server opens it on the thread of its game loop, before it makes or
loads the world; the client opens it on the main thread before the first `Welcome` and closes it when it leaves. A solo game has both in one
process and they do not touch. The hundreds of places that read a definition need no change, and cannot forget to pass anything along. What
could go wrong is a world stepped on a thread with another book open; so `Sim` keeps the *fingerprint* of its book and `step`,
`command` and `load` refuse to work with a different one. The open book is a variable of the thread, never of the process: a second world
on another thread cannot see or replace it, whatever mods it has. What the process shares is only the shelf, a table from fingerprint to finished
book, whose entries are never changed or removed. Two worlds with different mods stepping side by side are a test
(`two_worlds_two_books` in `crates/mods/tests`), and so are two on one thread that take turns.

Definitions are `&'static`. A book is leaked on purpose and kept in a table by fingerprint, so opening the same one again costs nothing.
`Book::BUDGET` limits what one run of the game may collect in this way; beyond it the player is asked to restart.

Without a book the cost is one read of a thread-local and a branch for each `def()`. `scripts/bench.sh` and `examples/stress.rs` show whether
that ever becomes visible.

**What this can carry, and what it cannot.** An added building or unit is only what its table entry says: recipes, services, storage, training,
knowledge, culture, upkeep and sites for buildings; numbers and class for soldiers. No rule elsewhere mentions it by name, so it cannot be a town hall,
a wonder, a wall, a dock or a ship. Kinds with rules of their own can be changed only in their numbers. New resources, technologies, cultures and faiths are not supported: the simulation keeps
arrays and bit masks by those, and computer rulers have opinions about each.

**Stories and happenings** share one small list of `Outcome`s (`hm_content::tale`): give, take, people, a mood, knowledge, raiders, a danger and so on.
`tale.rs` in the simulation carries them out. The text under an answer is written from its outcomes and never by the author, so it cannot
promise what does not happen. A sequel or a chance is part of the list, but there are no loops and no conditions beyond `Trigger`, so a story always ends.

### Playing with others

- `Lobby::packs` lists the mods, and the scenario if it was made by a player, each with name, version, size and SHA-256. The client looks for them by hash in its own
  folders and among what it received before, and asks for the rest (`ClientMsg::WantPack`). It comes in parts (`ServerMsg::PackPart`), each asked for by itself,
  so a slow line is never flooded. The hash is checked, then the client reads the pack with the same strict reader as any other, and only then may it join. All of that
  happens on the network thread. If anything is wrong the player gets a sentence and stays outside.
- The hash of each pack is what both sides compare, not the fingerprint of the book: a client compiles a scenario without its secrets, so its book differs from
  the server's in exactly those, and nothing else in it depends on them.
- Maps are not sent: tiles arrive as they are explored, as always. A scenario goes out without its happenings, its starting places and the seed, size and lie of
  its land, since they are secrets, and a mod goes out without its maps and scenarios. The hash of what is sent is the one in the lobby; a save keeps the hash of the
  whole mod.
- What a stranger wrote may be silly but not expensive. `tale.rs` lets eight happenings come to a realm in one second, sends no more than 40 warbands at a time, and stops
  at the usual number of squads. `Sim::seat` keeps a starting place in every world that a player has made until somebody founds a realm there. `tests/fuzz.rs` in
  `hm-mods` runs whole worlds from random mods and scenarios.
- A save begins with the id, version and hash of its mods, and holds the text of its scenario. Loading looks for the same mods and otherwise says which are missing or
  changed. The map is not needed again, and neither is what the settings ask for: `ServerConfig::trouble` only matters to a server without a save.
- Received packs lie in `user://received` under their hash, never among the player's own mods.

### The Workshop in the interface

`game/ui/workshop`: `WorkshopWin` lists what there is. `MapEditor` is a screen of its own around a `WorldView`; `ToolPanel` holds the tools, `EditorMap` the small map,
`EditorPad` the gamepad (a `ViewPad`, like `MapPad` in play). `ScenarioEditor` works on the table of the file; `Vocab` has a field for every word of `when` and `then`, so a
new `Trigger` or `Outcome` needs a line there, in `rules.rs` and in the guide. `ExtrasPage` is the page of the new game where maps and mods are chosen.

The map in progress lies on a desk inside the client library (`workshop/desk.rs`), which copies it into the mirror of the world, so the usual renderer draws it. It outlives the
screen: trying a map starts a solo world from the desk and comes back to it. A trial run is never saved.

## Client bridge (Rust <-> GDScript)

Three Rust classes. GDScript never touches the network or world state directly.

### `GameClient` (Node; one instance at `/root/Game` as an autoload scene)

State: `connect_state() -> String` ("offline", "connecting", "lobby", "joining", "playing").

Methods
- `start_solo(save_name: String, opts: Dictionary)` opts: `seed:int, size:int, ai_civs:int, raiders:bool, open:bool, new:bool`
  (open = as if `open_to_friends()` was called at once, new = fail if a world of that name exists instead of continuing it), and the
  rules by id: `map, start_age, temperament, raider_might, pace, wildness`, with `protection:int` in minutes. `scenario` plays that scenario
  and ignores everything else about the world. `lapse:int` lets the world run that many times faster, which only the tests use
- `is_hosting() -> bool` this world runs inside our own game; `is_open() -> bool` friends can join it
- `open_to_friends() -> String` opens the running solo game without interrupting it and returns the address friends type in.
  Prefers port 7777, takes any free one otherwise. "" on failure, with a warning `notice`. The pause menu shows it as "Open to
  friends" while `is_hosting() and not is_open()`, then as "Copy <address>"
- `online_trouble() -> String` why nobody can play online in this build, or "" if everything is ready for it
- `host_online(hide_ip: bool) -> String` puts our running world online, "" or why not. `start_solo` does it with the opts `online:bool,
  hide_ip:bool` once the world is there. `stop_online()` cuts off the guests who came with the code
- `online() -> Dictionary` `{status: "off|starting|online|retrying|failed", code, reason, open, hidden, guests:[{id, players: [{name, realm}],
  route: "direct|relayed", ping_ms, gone}]}`, cheap enough to ask often. `gone` are those who left in the last ten minutes. `reason` is a sentence for players. `players` has everybody who plays on that
  computer, or nobody yet; `realm` is "" while they are still in the lobby. `hidden` says whether we and our guests cannot find out each other's address.
  Losing the way to the Lilypad server and finding it again also comes as a `notice`
- `set_online_open(open: bool)` whether anybody new may come in; `remove_guest(id: String) -> Dictionary` changes the code and removes the
  guest for as long as the world is open, also one who is `gone`. Returns `{removed: bool, trouble: String}`: if the code could not be
  changed they are removed all the same, and `trouble` says why, as it does if nobody was removed
- `join_code(code: String, password: String, hide_ip: bool)` looks for the world with this code. `code_state() -> String` after the
  end: "removed" by the host, "spent" if they have closed the world and get another code next time, "wrong" if it cannot be a code, or ""
- `find_code(text: String) -> String` the code in a message that somebody has sent, or ""
- `connection() -> Dictionary` `{way: "own|address|code" or "", code, host, host_hides, lasting, route: "direct|relayed" or "", ping_ms}` how we got to the world we
  are in. The others are about codes; `host` is the public key of the host, the only thing to file anything about them under;
  `host_hides` says that they hide everyone's address, and is true as soon as the Lilypad server has told us
- `reconnect_reason() -> String` what happened to the connection, while `connecting` with a world still on screen
- `connect_to(address: String, password: String)` accepts `host`, `host:port`, `ws://`, `wss://`
- `set_profile(name: String, culture_id: String)` call before connecting
- `join(mode: String, civ_id: int)` mode: "auto" | "new" | "take_over" | "co_rule"
- `leave()`
- `list_saves() -> Array[Dictionary]` `{name, modified:int}`; `delete_save(name)`; `save_exists(name) -> bool` also true if a similar
  name would be kept in the same file
- `host_address() -> String` when hosting an open game, the LAN address friends type in
- `command(name: String, args: Dictionary) -> int` returns seq. `name` is the snake_case `Command` variant; args are its fields:
  enums by string id, tiles as `Vector2i` / `Array[Vector2i]`, positions as `Vector2` in tiles, ids as int, `null` for None.
  `embark {units, ship}` sends squads aboard a transport; `disembark {ships, at, only}` lands everyone, or just the
  passenger `only`, on the beach nearest to `at`.
  `found_faith {faith, tenets}` with two tenet ids, `set_faith_stance {stance}`, `hire_agent {}`, `send_agent {agent, town, mission}`,
  `recall_agent`, `ransom_agent` and `free_captive {agent}`.
  Deal: `{type:"peace"|"non_aggression"|"trade_pact"|"alliance"|"exchange", give:{res:amt}, take:{res:amt}}`
- `chat(channel: String, text: String)` "world" | "allies" | "civ"; `ping_map(at: Vector2)`; `set_speed(n: int)`; `answer_co_rule(player: int, accept: bool)`
- `own() -> Dictionary` the `OwnCiv` struct field for field; `stock`/`rates` keyed by resource id; factors as `[[label, value], ...]`;
  techs, policies, taxes as string ids; `score` a Dictionary plus `total`; `life` is
  `{governors, candidates, candidates_ticks, seats, fee, towns, saga, saga_progress, deeds, about}` where
  - a governor or candidate is `{id, name, face, trait, quirk, level, progress, town, loyalty, plea:{plea, ticks_left}|null,
    days_served, local, realm}`; `local` and `realm` are effects as `{text, good}`, in the town and for those who live there.
    A candidate's `id` is the `choice` of `hire_governor`
  - a town is `{town, focus, rank, renown, weight, needed, progress, change_fee, hall, done, work:{id, progress}|null, share}`;
    `work.id` is a project or "hall"
  - a deed is `{deed, holder, progress, goal}`; `saga` counts finished chapters; `about` names whom the open dilemma concerns
- `own().faith` is `{creeds:[{faith, tenets, founder, keeper, cradle, towns, followers}], towns:[{town, keeps, shares:[{faith, share}],
  voices:[{faith, voice}]}], ours, founded, stance, stance_wait, need_culture, fee, refusal, abroad, letter_gold, letter_culture}`: `creeds`
  are those of the whole world, `towns` our own, shares are in percent with the largest first, and `refusal` is why we cannot
  found a faith, or ""
- `own().agents` is `{agents:[{id, name, face, quirk, level, done, lessons, state, by, ransom, ticks_left, mission, town, place}],
  captives:[{agent, name, face, from, ransom, ticks_left}], targets:[{town, name, owner, odds, risk, factors:[{text, value}], refusal,
  harm_refusal, fresh, wait}], most, fee, refusal, peace}`: `state` is "learning|home|away|working|waiting|settled|returning|captive"; `odds` and `risk` hold for
  each mission the chance of success and of being caught in percent, for agents of level 1 to 3. `targets` is empty without agents
  `trial` is the scenario in progress or null: `{scenario, elapsed, value, medal, over, waves, next_wave, other:{name, value}|null,
  beaten}`; `medal` is what was earned, or would be if it ended now
- `chronicle() -> Dictionary` `{era, past:[{era, winner, winner_name, ended}], every, lines:[{civ, skip, score, population}],
  events:[{tick, civ, kind, text}]}`: measurements every `every` ticks, the first `skip` of them from before the realm existed
- `folk() -> Dictionary` `{notables, pins, stones, bonds, gazettes, children, elders, couples, away}`. A notable or pin is `{id, name, face, age, fame:[id],
  helps:[id], at, unit, latest, pinned}`, where `face` is the number of a `portrait/folk_<n>`, `helps` holds the titles that do something for the realm at
  the moment, `at` is where they live, or (-1, -1), and `unit` the squad they march with or null; a stone `{id, at, statue, name, face, title, words, age, tick, ours}`; a bond
  `{feud, families:[2], cause, heads:[2], since}`; a gazette `{issue, tick, name, motto, stories:[{head, body}], small, register, letter, ads, weather}`
- `nature() -> Dictionary` `{wildness, wind, hazards:[{id, kind, at, radius, stage, ticks_left, force, exposed, ready, ours, aid:[{to, cost, sent}]}],
  herds:{beast: heads in sight}, legends:[{legend, fate, by, seen, last, here}], weathered, helped}`: `wildness` is null where nature keeps quiet; `stage` is
  "omen|raging|aftermath"; `force` 1 to 3; `exposed` counts our buildings in its path and `ready` those that are prepared; `aid` lists neighbours whom
  `send_aid {hazard, to}` would help
- `heroes() -> Dictionary` `{on, most, heroes, asking, relics:[{relic, place: "stored|carried|shown", with, works}], shelves:[building ids with room for a relic],
  sites:[{id, quest, at, depth, spent, way, needs}], ways:[{quest, depth, way, needs, rests_until}], trips, invites:[{id, civ, quest, depth, party, until}], pieces,
  past:[{quest, tick, names, haul, pages}], fire, done}`. Times are ticks of the world, `needs` is what stands in the way or "", `fire` says who found the First Fire.
  A hero is `{id, name, face, age, calling, level, xp, next, before, crafts:{craft: n}, knacks, offer:[two knacks or none], gear:{slot: relic or null},
  post: "home|leading|away", with, hurt_until, story, trips, since}`; a trip `{id, civ, ally, quest, depth, party:[{civ, id, name, face, age, calling, level, hurt}], kit,
  stage: "gathering|walking|deciding|resting|returning", since, until, step, steps, scene, other, odds:[{chance, who, why}], advice, pages:[{scene, choice, won, text,
  finds}], haul}`
- `parties() -> Array[Dictionary]` `{id, civ, pos, faces}`: people on the road whom we can see; `trip_cost(quest, depth, heroes, kit) -> Dictionary`
- commands about heroes: `hire_hero {}`, `turn_away_hero {}`, `retire_hero {hero}`, `learn_knack {hero, second}`, `carry_relic {relic, hero or null}`, `show_relic {relic,
  building}`, `give_relic {relic, to}`, `lead_squad {hero, unit or null}`, `send_expedition {quest, site or null, heroes, kit, open}`, `join_expedition {trip, heroes}`,
  `decide_expedition {trip, step, choice}` (of an ally's party: advice), `recall_expedition {trip}`; a deal may be `{type: "relic", relic, gold}`
- `ask_person(id)`, then `person(id) -> Dictionary` once `person_updated(id)` comes: `{id, gone}` or with `civ, name, face, age, detail`; `detail` is null for
  foreigners, else `{nature, job, work, address, home, unit, faith, thought, kin:[{id, name, face, age, tie}], bonds, tale:[{tick, text}], fame, helps, pinned}`
- `ask_people(building)`, then `people_at(building) -> Array[Dictionary]` `{id, name, face, age, work, home}`: who lives in a home or works anywhere else.
  The `WorldView` asks by itself about whatever is in view. Command `follow {person, on}` has the realm told about somebody, five at most
- `civs() -> Array[Dictionary]` the `CivPublic` list (relation "war|neutral|non_aggression|allied", ruler "human|steward|ai|fallen", `wonders` building ids of finished wonders, known even for unmet civs; `laurels` eras named after them; `feast` the season whose festival decorates their streets, or null; `faith` what most of their people believe, and `stance`); `my_civ() -> int`
- `world() -> Dictionary` `WorldInfo`; `market() -> Dictionary` `{prices:{id:float}, history:{id:PackedFloat32Array}}`
- `players() -> Array[Dictionary]`; `is_host() -> bool`; `lobby() -> Dictionary`
- `building(id: int) -> Dictionary`, `unit(id: int) -> Dictionary` view structs field for field, empty if unknown.
  A unit's `cargo` is `[{id, kind, hp: 0..1}]` for our own ships and empty for everyone else's. Routes in `own()` have
  `by_sea`. Units in the catalogue have `ship`, `trades` and `hold`, the number of squads it carries.
  `state` is `{type:"working"|"constructing"|"no_workers"|..., value: float|String}`
- a `build` order shows on the map at once and vanishes if the server refuses; `my_buildings` only lists what the server knows
- `my_buildings(kind_id: String) -> PackedInt32Array` ("" = all); `my_units(kind_id: String) -> PackedInt32Array`
- `catalog() -> Dictionary` everything from `hm-content`, once, for tooltips:
  `resources, buildings, units, techs, policies, cultures, ages, dilemmas, house_tiers, taxes, services, governor_traits, pleas, focuses, halls, projects, deeds, saga, crafts, callings, knacks, kits, slots, relics, quests, scenes, road (the rules of the road in numbers), faiths, tenets, faith_stances, missions, terrain, features, scenarios, medals, maps, temperaments, raider_mights, paces, wildnesses, hazards, legends, legend_fates, beasts, troubles, covers` each
  `Array[Dictionary]` with `id, name, desc` and the def fields (costs as `{res: amt}`, effects as `Array[Dictionary]` `{text, good}`, tech requirements as ids)
- `can_afford(cost: Dictionary) -> bool`; `building_locked_reason(kind_id) -> String` ("" if buildable now)

Signals
`state_changed(state: String)`, `connection_failed(reason: String)`, `lobby_received(lobby: Dictionary)`, `co_rule_pending(civ: int)`,
`own_updated()`, `civs_updated()`, `world_updated()`, `market_updated()`, `players_updated()`,
`notice(kind: String, text: String, tile: Vector2i, which: String)` (tile (-1,-1) = none, `which` = the English text before anything is put in, to recognise it), `command_failed(seq: int, name: String, reason: String)`,
`chat_received(from: String, color: int, channel: String, text: String)`, `co_rule_request(player: int, name: String)`,
`map_ping(from: String, color: int, at: Vector2)`, `fx(name: String, at: Vector2, data: Dictionary)` ("built", "destroyed", "unit_died", "shot", "house_upgraded", "town_founded", "coins"),
`nature_updated()`, `heroes_updated()`, `parties_updated()`, `folk_updated()`, `person_updated(id: int)` with -1 for answers about places, `chronicle_updated()`, `era_began(era: int)` when an era has just closed, `dilemma_received(id: String)`, `age_reached(age_id: String)`, `tech_completed(tech_id: String)`: always after the
`own_updated` or `civs_updated` that shows them.
After a drop, orders without an answer get `command_failed` too, although the server may have carried them out.

For worlds with mods: signal `book_changed` when names, numbers and kinds are others than before (read the catalogue again); `fetching()` how far the mods of a server have
arrived; `own_picture(kind)` and `look_alike(kind)` for the icons of added kinds. `start_solo` also takes `mods` (ids), `custom_map`, `custom_scenario`, and `draft` with
`draft_scenario` for what lies on the desk of the Workshop.

### `Words` (static functions, used through `Say`)

`t(text, with)`, `c(context, text, with)`, `n(count, one, many, with)`, `cn(...)`, `known(text, with, context)`, `words(list)` "a, b and c", `many(list)` "a, b, c", `sentences(list)`,
`num(value, decimals)`, `signed(value, decimals)`. `languages() -> {code: own name}`, `language()`, `checked()` (by a native speaker), and for tests `watch()` and `strangers()`.

### `Workshop` (static functions)

Kinds are "map", "scenario" and "mod". What can fail returns an `error` text, one line for each problem.

- Folder: `folder()`, `list(kind)`, `entry(kind, id)`, `picture(map)`, `starts_of(map)`, `duplicate`, `rename`, `delete`, `export(kind, id, path)`, `offers()`, `import(path, replace)`
- Scenarios: `scenario(id)` is the table of the file as a Dictionary, `check_scenario(form)` lists `{file, field, text}`, `save_scenario(id, form)`, `lay_out_scenario(form)` puts it on the
  desk to be tried, `things_of(mods)` what those mods add
- Maps: `new_map(opts)`, `open_map(id)`, `scramble(seed, kind)`, `save_map()`, `describe_map(...)`, `map_state()`, `revision()` (grows with every change), `check_map()`, `starts()`, `look_at(tile)`,
  `show_map()` and `close_map()` for the mirror
- Drawing: `take_tool({tool, what, fresh, density})`, `set_brush(size, round)`, `set_symmetry(id)`, `mirror_map()`, `undo()`, `redo()`. The strokes come from the `WorldView` in its
  paint mode (`begin_paint()`), from the mouse and the gamepad alike

### `WorldView` (Node2D in `res://scenes/world.tscn`)

Draws the whole world and handles world input: camera pan (WASD, edges, middle drag), wheel and trackpad zoom in whole steps, selection, box select, right-click orders, placement.

Methods
- `begin_placement(kind_id: String)`; `begin_road(remove: bool)`; `begin_wall()`; `begin_demolish()`; `cancel_mode()`
- `begin_target(purpose: String)` next click emits `target_picked`, with the unit and whatever building stands behind it
- `route_start(trader: int, goal: int) -> int` the place of ours from which a caravan or trade ship had better trade with `goal`, or -1
- `is_home() -> bool` whether the camera is about where `focus_home` takes it, or as near as the edge of the map allows
- `suggest_site(kind_id: String) -> Vector2i` a good free place near our capital for a building, or (-1, -1)
- `foes_in_sight() -> PackedInt32Array` raiders and pirates, the nearest to our capital first
- `focus_tile(tile: Vector2i)`; `focus_home()`; `select_units(ids: PackedInt32Array)`; `select_building(id: int)`; `clear_selection()`
- `select_person(id: int)`; `person_spot(id: int) -> Vector2` where somebody walks right now, or (-1, -1)
- `minimap_texture() -> Texture2D` one pixel per tile, kept up to date; `camera_rect() -> Rect2` visible area in tiles
- `earshot() -> Dictionary` `{water, woods, sand, snow, places:{building kind: nearness}}`: what there is to hear in the visible area. The first four are
  shares of it, without what is built over. `places` holds finished buildings of anybody in sight, 1 around the middle down to 0 at the edge
- `set_overlay(name: String)` "" | "fertility" | "service:<id>" | "borders" | "workers" | "faith"
- `set_option(name: String, value: Variant)` "edge_scroll", "screen_shake", "weather", "grid", "show_health", "tap_drag" (roads, walls
  and boxes take two clicks instead of a drag), "text_size" (of names on the map, 1.0 as usual), those under **Comfort**, and
  "quality" with "low" (no clouds, lamplight, weather, people or animals
  except hungry wolves and locusts, which matter), "medium" (no clouds, fewer people, less rain) or "high"
- **Comfort.** Anything that shakes, sways, bobs, flashes or blinks must ask first, and so must anything that means something by
  colour alone. In GDScript: `Settings.on("reduced_motion")`, `Settings.on("reduced_flashing")`, `Settings.on("markers")`. In the
  view: `comfort::reduced_motion()`, `comfort::reduced_flashing()`, `comfort::marks()`, `comfort::palette()` from
  `view/comfort.rs`, callable anywhere. The HUD passes the settings on with `set_option` under the same names ("palette" is
  "usual", "red_green" or "blue_yellow")
- `set_zoom_level(level: int)` 1..5; `zoom_level() -> int`; `show_ping(from: String, color: int, at: Vector2)` (already connected to `Game.map_ping`)

- `begin_box()` begins a selection box at the pointer that the next click ends
- For gamepads: `set_pad(on: bool)` swaps the mouse for a cursor of its own. `pad_push(dir: Vector2)` moves it, every frame, and
  the camera follows; `pad_press(down: bool)` does what a left click does, except that lines take one press for each end;
  `pad_order()` is a right click; `pad_box(down: bool)` spans a box while held, or takes every soldier in view when tapped;
  `pad_nudge(by: Vector2i)` moves by tiles; `pad_zoom(steps: int)`; `pad_cancel() -> bool` drops a line or box that was begun;
  `pad_drawing() -> bool`; `pad_tile() -> Vector2` where the cursor is in tiles, `pad_screen() -> Vector2` on the screen

Keys come from the `InputMap`: `cam_*`, `back`, `slot_1` to `slot_9`. Mouse: Alt-click pings the map, Ctrl+right-click attack-moves, right-clicking a trade stop with caravans selected starts a route,
right-clicking with a training building selected sets its rally point. Squads right-clicked onto one of our transports go
aboard, and a laden transport right-clicked onto land puts them ashore.
`mode_changed` sends "", "place:<kind>", "road", "remove_road", "wall", "demolish" or "target:<purpose>".
`hover_changed` keys: `tile, sight, terrain, feature, cover, road, owner, building, unit, person`.

`view/wild.rs` draws floods, fires, storms and beasts from `NatureView` and `Tile::cover`. It keeps a clock of its own that follows the ticks of the
server at `WorldInfo::pace`. For pictures of it: `scripts/build.sh --release --bench`, then `tests/wild.gd`, which plays a world up to
the disaster in question (`view/fixture_wild.rs`). In the interface `ui/wild` has the strip of what is coming (`WildDesk`, `WildStrip`) and
the page in the realm window (`WildPage`); both read `Wild.own()`, which tests can replace with `Wild.pretend`.

`view/road.rs` draws old places, parties on the road and the star over a squad that a hero leads. The interface is in `ui/heroes`: `HeroesPanel` with its pages,
`PlanWin`, `SceneWin`, `TaleWin`, `GearWin`, and `HeroesDesk`, which watches for scenes. All of it reads `Heroes.own()`, which tests can replace with
`Heroes.pretend` (`tests/made_up.gd`). `tests/heroes.gd` takes pictures of a world that was really played, with a library built with `--bench`.

What it costs: the ground and fog shaders are expensive, but give every screen pixel of an art pixel the same colour. From
1.5 screen pixels per art pixel on, `pane` draws them into a texture with one texel per art pixel and enlarges it. Sprites
outside the view are dropped before they are uploaded, and empty pixels are discarded before they are lit. Per-tile textures
are updated only where something changed. `Wardrobe`, driven by `GameClient`, loads the art in pieces and builds the shaders
behind the title screen, so entering a world does not freeze. `scripts/bench.sh` measures all of it.

Signals
`selection_changed(sel: Dictionary)` `{type:"none"|"building"|"units"|"person"|"tile", ids: PackedInt32Array, tile: Vector2i}`,
`mode_changed(mode: String)`, `placement_info(valid: bool, reason: String, detail: String)`, `hover_changed(info: Dictionary)`,
`target_picked(tile: Vector2i, unit: int, building: int)`, `sound(id: String, at: Vector2)` a sound effect id heard at a place in tiles: shots, blades, hammers, thunder, gulls, harbour bells, ships launched and sunk

## Scenarios and the guided first game in the interface

`ui/trial` has the cards, the strip beside the map, the result and the best results (`Trials`, in `user://records.cfg`). `TrialDesk`
is the only part the HUD knows: it does nothing without a trial. A result is shown and written down on computers that have seen the
game in progress, so that somebody who comes to rule along afterwards is not handed the medal.

`ui/learn` is the guided first game. `Lesson` lists the steps. Each has a text, a condition and something to point at, and all three
look only at the state of the world and the screen, never at what the player clicked. That is why steps may be done early, late or in
any order. `Guide` shows them and stands where it covers least. `Highlight` is reusable: set `find` to a function that returns a
Control, a `Rect2`, a `Rect2i` of map tiles or null.

## Gamepads, keys and comfort

`ui/pad` is everything about gamepads. The autoload `Pad` gets every event of a controller before anyone else, knows which device is in
use (`Pad.on`, signal `changed`), what its buttons are called (`Pad.glyph`, `Pad.mark`), and sends each press to one of two places:
- `Navigator` while a window is open. It moves real Godot focus, so screen readers follow, but finds the way by itself: it looks for
  what can be pressed in the topmost control of the group `nav_scope`, takes the best neighbour in the direction of the push and
  scrolls it into sight. Every frame it checks that something has the focus, and finds the same row again after a rebuild.
  With a mouse, buttons never take the keyboard: they can be focused only while they are visited, or by a screen reader.
- `MapPad` on the map: the cursor of the `WorldView`, `Wheel`s for orders, commands and windows, the shelf (`BuildBar`), jumps between
  towns, squads and news. `HintBar` shows what the buttons do right now; `MapPad.hints` and `pad_hints()` of a window say what.

`Bindings` has the table of all actions, their keys and buttons and where they count. Default keys are in `project.godot`, what the
player changed is in the setting "bindings", and `apply` puts both into the `InputMap`. `OnScreenKeyboard` types into any `LineEdit`.
The actions in `Bindings.VITAL` always keep a button of their own, or nobody could get back to the settings: others change places with them.
Texts are written once for both devices, see `Ui.keyed`. Button pictures are drawn by `tools/art/ui_glyphs.py`.

`Settings` has the comfort options. `Ui.font_px(16)` and `Ui.em(50.0)` give sizes that follow the player's text size, for whatever draws
or measures text by itself. Colours with a meaning (`Ui.GOOD`, `Ui.BAD`, `Ui.MUTED`, ...) are variables that depend on the settings, so they
must not be copied into constants. When letters or colours change, the theme follows at once and the HUD is made anew as soon as its
last window closes; `Hud.keepsake` and `recall` hand over what the world does not know, like groups and the chat. Banners have a second set, `banners_safe` in `palette.json`. `Captions` writes down what `Sound.heard` reports.

`WorldInfo.speed` may be `HALF_SPEED` (4), which is slower than 1: use `WorldInfo::pace()` for arithmetic. A computer that was asleep,
like a suspended Steam Deck, keeps its solo world: both ends of the connection count silence in naps and beats, not by the clock.

## Art

16 px per tile, view from above and slightly south (you see roofs and south faces), light from the north-west,
1 px dark outlines tinted from the palette (never pure black), no anti-aliasing against transparency, no gradients.
All colours come from `tools/art/palette.py`. Everything is generated by `python3 tools/art/build.py` into `game/assets/atlas/`.

Each atlas is `<name>.png` + `<name>.json`:
`{"frames": {"<sprite id>": {"x","y","w","h", "ox","oy", "n": frames, "fps": number, ...extra}}}`. Animation frames sit side by side.
`(ox, oy)` is the anchor inside the frame: north-west *ground* corner of the footprint for buildings and tiles, centre of the feet for units.
Sprites are taller than their footprint, so `oy` is usually positive.

Ground shadows are translucent `INK_SOFT` pixels, so sprites need alpha blending.

Terrain drawing: at each tile corner, for each distinct terrain present in enum order, draw it with mask = corners whose terrain is `>=` it.
`t/<terrain>/wide` holds 4x4 blocks of mask sheets (block = corner position & 3) and replaces the base sheet and variants, which repeat visibly.
`t/shore` (mask = land corners, also `/wide`) goes after water and before the first land layer. `t/<terrain>/autumn` and `/winter` exist for some terrains.

Team colour: pixels in the four `TEAM` key colours are recoloured by shader to the civ's banner (16 banner ramps in `palette.py`, exported to `game/assets/atlas/palette.json`).

| atlas | ids |
|---|---|
| `terrain` | `t/<terrain>`: dual-grid sheet of 16 cells laid out 4x4, cell index = bitmask NW=1 NE=2 SW=4 SE=8 of corners that are this terrain (0 empty, 15 full); full cell variants `t/<terrain>/v0..v3`; water sheets have `n`=4 animation frames side by side (each a 4x4 sheet). `road/0..15` and `bridge/0..15` by N=1 E=2 S=4 W=8 neighbours; `border/0..15` territory edge dashes using TEAM colours, same mask of sides |
| `features` | `f/<feature>/<season>/v0..v3` for trees and plants, `f/<feature>/v0..v3` for deposits and fish (animated); decorations `d/<name>` (flowers, pebbles, tufts, reeds, logs, mushrooms, driftwood, snow lumps); `poi/<kind>`, `poi/<kind>/spent` |
| `buildings` | `b/<building>` plus `b/house/t1..t4/v0..v2`, `b/wall/0..15`, `b/gate/h`, `b/gate/v`, `b/farm/<season>`, `b/<building>/night` lit-window overlay (same frame size), `b/scaffold/1..4` by size, `b/rubble/1..4`. Extra key `"smoke": [x,y]` where smoke rises |
| `units` | `u/<unit>/<idle or walk or attack>/<s or e or n>` (west is mirrored), one figure each; ships (centre of the hull at the waterline) also have `u/<ship>/sink/e`, and only those with guns an `attack`; `u/villager/<v0..v19>/walk/<dir>` (who wears which: `LOOKS` in `folk.rs` of `hm-content`), `u/villager/.../work/<dir>`; `u/<animal>` for sheep, deer, chicken, dog, gull |
| `nature` | `cover/<flood or silt or ash or cracks or drift>`: edge sheets and variants of what lies on the ground; `f/<stumps, saplings, charred or beaver_dam>`; `u/<beast or legend>`; `wild/<flames, flotsam, locust, prints, swarm_shade>`; `site/<quest>` and `site/<quest>/spent` for places of expeditions |
| `scenes` | `scene/<id>`: vignettes of expeditions, 192x128, opaque |
| `fx` | `fx/smoke, fx/fire, fx/dust, fx/arrow, fx/boulder, fx/sparkle, fx/coin, fx/splash, fx/blood_puff, fx/heal, fx/ping, fx/select_ring, fx/flag, fx/rain, fx/snow, fx/leaf, fx/cloud_shadow, fx/bird`; `fx/sign/<focus>` (a frame for each rank from 0), `fx/faith/<faith>` standard of a town that keeps it, `fx/hall/2..4` worn over `b/town_center`, `fx/garland/<season>/house` and `/hall`, `fx/laurel`, `fx/torch`, `fx/glow`, `fx/grave/<0..2>`, `fx/statue/<0..1>` |
| `ui` | exported at 2x, details in [ART.md](ART.md): `icon/<category>/<id>` for content, `icon/<verb>` for actions and status; `crest/<culture>`; nine-patches `panel/<name>` with extra keys `"l","t","r","b"`; `cursor/<name>`; `portrait/<culture>`; `dilemma/<id>`; `scenario/<id>`; `logo` |
| `title` | menu backdrop: 480x270 layers at 1x, tiling horizontally, plus `title/campfire` |

## Audio

`game/assets/audio/music/*.ogg`, `game/assets/audio/sfx/*.wav`, listed with volumes in `game/assets/audio/manifest.json`.
`game/assets/audio_studio` replaces some of them by id, and may be missing: see [AUDIO.md](AUDIO.md).
