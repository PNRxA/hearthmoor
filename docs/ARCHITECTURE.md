# Hearthmoor architecture

Hearthmoor is a top-down pixel-art civilisation manager in one shared, persistent, real-time world.
Anyone can drop in at any moment, rule, and leave; a steward keeps their realm running until they return.

```
crates/content    static game data (no behaviour)
crates/protocol   wire types, views and codec
crates/sim        the world simulation: no IO, no clocks, no threads
crates/server     tokio WebSocket server, sessions, replication, saves (library + binary)
crates/client     gdext cdylib: connection, world mirror, world renderer, embedded solo server
game/             Godot 4.7 project; UI in GDScript, everything heavy in Rust
tools/            asset generators (Python): pixel art, music and sound
```

Rules: the server is the only authority. The client never simulates rules, it only predicts looks
(placement previews, ambient villagers, interpolation). Solo play runs the *same* server inside the
client on a loopback port, so "open to friends" is just a bind address.

## Simulation (`hm-sim`)

`Sim` owns everything and is advanced by `step()` at `TICKS_PER_SECOND`. Same seed + same commands = same world.

```rust
pub struct SimConfig { pub seed: u64, pub width: u16, pub height: u16, pub ai_civs: u16, pub raiders: bool,
                       pub protection_ticks: u32 }          // Default: 256x256, 5 AIs, raiders on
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

Late joiners get a fair start: a good site away from strong neighbours, starting stock and known techs scaled to the
median living civ (never better than it), and `protection_ticks` of truce that ends early if they attack someone.

`worldgen` and `pathfind` are pure modules with no knowledge of `Sim`.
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
impl Door { pub fn open(&self, bind: SocketAddr, max_players: u32) -> anyhow::Result<SocketAddr>; }
```

Join flow and message order are documented on `ClientMsg` / `ServerMsg`. Updates go out at 5 Hz and only contain what changed.
Solo games may pause; shared games never do.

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
- `Tuning::time_lapse` runs the world faster than real time, for soak tests and for ageing worlds (`examples/bots.rs`).

## Client bridge (Rust <-> GDScript)

Two Rust classes. GDScript never touches the network or world state directly.

### `GameClient` (Node; one instance at `/root/Game` as an autoload scene)

State: `connect_state() -> String` ("offline", "connecting", "lobby", "joining", "playing").

Methods
- `start_solo(save_name: String, opts: Dictionary)` opts: `seed:int, size:int, ai_civs:int, raiders:bool, open:bool, new:bool`
  (open = as if `open_to_friends()` was called at once, new = fail if a world of that name exists instead of continuing it)
- `is_hosting() -> bool` this world runs inside our own game; `is_open() -> bool` friends can join it
- `open_to_friends() -> String` opens the running solo game without interrupting it and returns the address friends type in.
  Prefers port 7777, takes any free one otherwise. "" on failure, with a warning `notice`. The pause menu shows it as "Open to
  friends" while `is_hosting() and not is_open()`, then as "Copy <address>"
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
  Deal: `{type:"peace"|"non_aggression"|"trade_pact"|"alliance"|"exchange", give:{res:amt}, take:{res:amt}}`
- `chat(channel: String, text: String)` "world" | "allies" | "civ"; `ping_map(at: Vector2)`; `set_speed(n: int)`; `answer_co_rule(player: int, accept: bool)`
- `own() -> Dictionary` the `OwnCiv` struct field for field; `stock`/`rates` keyed by resource id; factors as `[[label, value], ...]`;
  techs, policies, taxes as string ids; `score` a Dictionary plus `total`
- `civs() -> Array[Dictionary]` the `CivPublic` list (relation "war|neutral|non_aggression|allied", ruler "human|steward|ai|fallen", `wonders` building ids of finished wonders, known even for unmet civs); `my_civ() -> int`
- `world() -> Dictionary` `WorldInfo`; `market() -> Dictionary` `{prices:{id:float}, history:{id:PackedFloat32Array}}`
- `players() -> Array[Dictionary]`; `is_host() -> bool`; `lobby() -> Dictionary`
- `building(id: int) -> Dictionary`, `unit(id: int) -> Dictionary` view structs field for field, empty if unknown.
  `state` is `{type:"working"|"constructing"|"no_workers"|..., value: float|String}`
- a `build` order shows on the map at once and vanishes if the server refuses; `my_buildings` only lists what the server knows
- `my_buildings(kind_id: String) -> PackedInt32Array` ("" = all); `my_units(kind_id: String) -> PackedInt32Array`
- `catalog() -> Dictionary` everything from `hm-content`, once, for tooltips:
  `resources, buildings, units, techs, policies, cultures, ages, dilemmas, house_tiers, taxes, services, terrain, features` each
  `Array[Dictionary]` with `id, name, desc` and the def fields (costs as `{res: amt}`, effects as `Array[String]` descriptions, tech requirements as ids)
- `can_afford(cost: Dictionary) -> bool`; `building_locked_reason(kind_id) -> String` ("" if buildable now)

Signals
`state_changed(state: String)`, `connection_failed(reason: String)`, `lobby_received(lobby: Dictionary)`, `co_rule_pending(civ: int)`,
`own_updated()`, `civs_updated()`, `world_updated()`, `market_updated()`, `players_updated()`,
`notice(kind: String, text: String, tile: Vector2i)` (tile (-1,-1) = none), `command_failed(seq: int, name: String, reason: String)`,
`chat_received(from: String, color: int, channel: String, text: String)`, `co_rule_request(player: int, name: String)`,
`map_ping(from: String, color: int, at: Vector2)`, `fx(name: String, at: Vector2, data: Dictionary)` ("built", "destroyed", "unit_died", "shot", "house_upgraded", "town_founded", "coins"),
`dilemma_received(id: String)`, `age_reached(age_id: String)`, `tech_completed(tech_id: String)`: always after the
`own_updated` or `civs_updated` that shows them.
After a drop, orders without an answer get `command_failed` too, although the server may have carried them out.

### `WorldView` (Node2D in `res://scenes/world.tscn`)

Draws the whole world and handles world input: camera pan (WASD, edges, middle drag), wheel and trackpad zoom in whole steps, selection, box select, right-click orders, placement.

Methods
- `begin_placement(kind_id: String)`; `begin_road(remove: bool)`; `begin_wall()`; `begin_demolish()`; `cancel_mode()`
- `begin_target(purpose: String)` next click emits `target_picked`
- `focus_tile(tile: Vector2i)`; `focus_home()`; `select_units(ids: PackedInt32Array)`; `select_building(id: int)`; `clear_selection()`
- `minimap_texture() -> Texture2D` one pixel per tile, kept up to date; `camera_rect() -> Rect2` visible area in tiles
- `set_overlay(name: String)` "" | "fertility" | "service:<id>" | "borders" | "workers"
- `set_option(name: String, value: Variant)` "edge_scroll", "screen_shake", "weather", "grid", "show_health"
- `set_zoom_level(level: int)` 1..5; `zoom_level() -> int`; `show_ping(from: String, color: int, at: Vector2)` (already connected to `Game.map_ping`)

Mouse: Alt-click pings the map, Ctrl+right-click attack-moves, right-clicking a trade stop with caravans selected starts a route,
right-clicking with a training building selected sets its rally point.
`mode_changed` sends "", "place:<kind>", "road", "remove_road", "wall", "demolish" or "target:<purpose>".
`hover_changed` keys: `tile, sight, terrain, feature, road, owner, building, unit`.

Signals
`selection_changed(sel: Dictionary)` `{type:"none"|"building"|"units"|"tile", ids: PackedInt32Array, tile: Vector2i}`,
`mode_changed(mode: String)`, `placement_info(valid: bool, reason: String, detail: String)`, `hover_changed(info: Dictionary)`,
`target_picked(tile: Vector2i, unit: int, building: int)`, `sound(id: String, at: Vector2)` a sound effect id heard at a place in tiles: shots, blades, hammers, thunder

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
| `units` | `u/<unit>/<idle or walk or attack>/<s or e or n>` (west is mirrored), one figure each; `u/villager/<v0..v5>/walk/<dir>`, `u/villager/.../work/<dir>`; `u/<animal>` for sheep, deer, chicken, dog, gull |
| `fx` | `fx/smoke, fx/fire, fx/dust, fx/arrow, fx/boulder, fx/sparkle, fx/coin, fx/splash, fx/blood_puff, fx/heal, fx/ping, fx/select_ring, fx/flag, fx/rain, fx/snow, fx/leaf, fx/cloud_shadow, fx/bird` |
| `ui` | exported at 2x, details in [ART.md](ART.md): `icon/<category>/<id>` for content, `icon/<verb>` for actions and status; `crest/<culture>`; nine-patches `panel/<name>` with extra keys `"l","t","r","b"`; `cursor/<name>`; `portrait/<culture>`; `dilemma/<id>`; `logo` |
| `title` | menu backdrop: 480x270 layers at 1x, tiling horizontally, plus `title/campfire` |

## Audio

`game/assets/audio/music/*.ogg`, `game/assets/audio/sfx/*.wav`, listed with volumes in `game/assets/audio/manifest.json`.
`game/assets/audio_studio` replaces some of them by id, and may be missing: see [AUDIO.md](AUDIO.md).
