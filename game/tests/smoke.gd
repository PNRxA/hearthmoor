extends SceneTree
## End-to-end check of the native client against its own embedded server.
## Run: godot --headless --path game --script res://tests/smoke.gd

const SAVE := "Smoke Test"
const TIMEOUT_MS := 60_000

var game: Node
var failures: PackedStringArray = []
var rejected: Dictionary = {}  # seq -> reason
var signals_seen: Dictionary = {}
var checks := 0


func _initialize() -> void:
	# With --script the autoload may exist already; use it, as the game does.
	await process_frame
	game = root.get_node_or_null("Game")
	if game == null:
		if not ClassDB.class_exists("GameClient"):
			printerr("GameClient is missing: run scripts/build.sh, then godot --headless --path game --import")
			quit(1)
			return
		game = ClassDB.instantiate("GameClient")
		game.name = "Game"
		root.add_child(game)
	game.command_failed.connect(func(seq: int, _name: String, reason: String): rejected[seq] = reason)
	game.connection_failed.connect(func(reason: String): _fail("connection failed: " + reason))
	for s in ["own_updated", "civs_updated", "world_updated", "market_updated", "players_updated"]:
		signals_seen[s] = 0
		game.connect(s, func(): signals_seen[s] += 1)

	_check_catalog()
	await _play()
	_finish()


func _play() -> void:
	if _saves().has(SAVE):
		game.delete_save(SAVE)
	game.set_profile("Smoke", "frostvale")
	if not await _enter():
		return
	var civ: int = game.my_civ()
	var me := _me()
	_check(await _until(func(): return game.players().size() == 1), "one player is listed")
	_check(game.is_host(), "a solo player is host")
	_check(me.get("culture") == "frostvale", "the chosen culture is used")
	_check(me.get("ruler") == "human", "we rule our civ")
	_check(game.host_address() == "", "a closed game has no address to share")
	var own: Dictionary = game.own()
	_check(own.stock.wood > 0.0, "we start with wood")
	_check(game.can_afford({"wood": 1}) and not game.can_afford({"wood": 1e9}), "can_afford compares with the stock")
	_check(game.building_locked_reason("house") == "", "houses are available")
	_check(game.building_locked_reason("university") != "", "universities are not")

	var town: PackedInt32Array = game.my_buildings("town_center")
	_check(town.size() == 1, "we start with one town")
	if town.is_empty():
		return
	var hall: Dictionary = game.building(town[0])
	_check(hall.owner == civ and hall.detail is Dictionary, "we see the details of our town hall")

	# Orders
	_check(game.command("build", {}) == -1, "missing arguments are refused")
	_check(game.command("nonsense", {}) == -1, "unknown commands are refused")
	_check(game.command("set_taxes", {"rate": "low", "extra": 1}) == -1, "extra arguments are refused")
	var before: int = game.my_buildings("house").size()
	var seq := -1
	var placed := false
	for at in _ring(hall.at):
		seq = game.command("build", {"kind": "house", "at": at})
		_check(seq > 0, "a build order gets a number")
		placed = await _until(func(): return rejected.has(seq) or game.my_buildings("house").size() > before)
		if not placed or not rejected.has(seq):
			break
	_check(placed and not rejected.has(seq), "a house can be placed: %s" % rejected.get(seq, "ok"))
	_check(await _until(func(): return game.own().stock.wood < own.stock.wood), "the house costs wood")
	game.command("set_taxes", {"rate": "high"})
	_check(await _until(func(): return game.own().taxes == "high"), "taxes change")
	game.command("research", {"tech": "pottery"})
	_check(await _until(func(): return game.own().researching == "pottery"), "research starts")
	seq = game.command("research", {"tech": "enlightenment"})
	_check(await _until(func(): return rejected.has(seq)), "impossible orders are rejected with a reason")
	var tick: int = game.world().tick
	_check(await _until(func(): return game.world().tick > tick), "time passes")
	for s in signals_seen:
		_check(signals_seen[s] > 0, s + " was emitted")

	# Leave and come back
	var houses: int = game.my_buildings("house").size()
	var capital: Vector2i = me.capital
	var realm: String = me.name
	game.leave()
	_check(game.connect_state() == "offline" and game.my_civ() == -1, "leaving goes offline")
	_check(game.own().population == 0, "leaving forgets the realm")
	_check(_saves().has(SAVE), "leaving saves the world")
	if not await _enter():
		return
	me = _me()
	_check(game.my_civ() == civ and me.name == realm and me.capital == capital, "the same civ is waiting")
	_check(await _until(func(): return game.my_buildings("house").size() >= houses), "the houses still stand")
	_check(game.own().taxes == "high", "taxes were kept")
	game.leave()
	game.delete_save(SAVE)
	_check(not _saves().has(SAVE), "saves can be deleted")


func _enter() -> bool:
	game.start_solo(SAVE, {"seed": 7, "size": 128, "ai_civs": 2, "raiders": false, "open": false})
	_check(game.connect_state() == "connecting", "starting a game is connecting")
	var ok := await _until(func(): return game.connect_state() == "playing" and not _me().is_empty())
	_check(ok, "joined a solo game")
	return ok


func _me() -> Dictionary:
	for c: Dictionary in game.civs():
		if c.id == game.my_civ():
			return c
	return {}


func _saves() -> Array:
	return game.list_saves().map(func(s: Dictionary) -> String: return s.name)


## Tiles around the town hall, nearest first.
func _ring(center: Vector2i) -> Array[Vector2i]:
	var tiles: Array[Vector2i] = []
	for y in range(-7, 9):
		for x in range(-7, 9):
			tiles.append(center + Vector2i(x, y))
	tiles.sort_custom(func(a, b): return (a - center).length_squared() < (b - center).length_squared())
	return tiles


func _check_catalog() -> void:
	var catalog: Dictionary = game.catalog()
	for list in ["resources", "buildings", "units", "techs", "policies", "cultures", "ages", "dilemmas",
			"house_tiers", "taxes", "services", "terrain", "features"]:
		var entries: Array[Dictionary] = catalog.get(list, [] as Array[Dictionary])
		_check(not entries.is_empty(), "catalog has " + list)
		for e in entries:
			_check(e.has_all(["id", "name", "desc"]), "%s in catalog.%s is complete" % [e.get("id"), list])
	_check(is_same(catalog, game.catalog()), "the catalog is built once")


func _until(done: Callable) -> bool:
	var deadline := Time.get_ticks_msec() + TIMEOUT_MS
	while not done.call():
		if Time.get_ticks_msec() > deadline or not failures.is_empty() and game.connect_state() == "offline":
			return false
		await process_frame
	return true


func _check(ok: bool, what: String) -> void:
	checks += 1
	if not ok:
		_fail(what)


func _fail(what: String) -> void:
	failures.append(what)
	printerr("FAILED: ", what)


func _finish() -> void:
	print("smoke: %d checks, %d failures" % [checks, failures.size()])
	quit(0 if failures.is_empty() else 1)
