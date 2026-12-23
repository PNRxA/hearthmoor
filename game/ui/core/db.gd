extends Node
## Read-only game content from `Game.catalog()`, indexed by id. Autoload `Db`.

const TICKS_PER_SECOND := 10

const RAW: Array[String] = ["gold", "food", "wood", "stone"]

var _lists: Dictionary = {}
var _by_id: Dictionary = {}
var _own: Dictionary = {}


func _ready() -> void:
	# Autoloads connect first, so every listener after us sees the new state.
	Game.own_updated.connect(_own_changed)
	Game.state_changed.connect(func(_state: String) -> void: _own_changed())
	# A world with mods brings a book of its own.
	Game.book_changed.connect(forget)


## Everything is asked for anew, because another world or another language calls it something else.
func forget() -> void:
	_lists = {}
	_by_id = {}
	_own_changed()


func _own_changed() -> void:
	_own = {}


## `Game.own()`, converted once per update instead of once per question.
func own() -> Dictionary:
	if _own.is_empty():
		_own = Game.own()
	return _own


func list(cat: String) -> Array:
	_load()
	return _lists.get(cat, [])


func entry(cat: String, id: String) -> Dictionary:
	_load()
	var table: Dictionary = _by_id.get(cat, {})
	return table.get(id, {})


func label(cat: String, id: String) -> String:
	return str(entry(cat, id).get("name", id.capitalize()))


func building(id: String) -> Dictionary:
	return entry("buildings", id)


func unit(id: String) -> Dictionary:
	return entry("units", id)


func tech(id: String) -> Dictionary:
	return entry("techs", id)


func age_index(id: String) -> int:
	var ages := list("ages")
	for i in ages.size():
		if (ages[i] as Dictionary)["id"] == id:
			return i
	return 0


## House tier definition, 1-based.
func house_tier(tier: int) -> Dictionary:
	var tiers := list("house_tiers")
	return tiers[clampi(tier - 1, 0, tiers.size() - 1)] if not tiers.is_empty() else {}


## Buildings that make (`"outputs"`) or use (`"inputs"`) a resource.
func workshops(resource: String, side: String) -> Array[String]:
	var out: Array[String] = []
	for b: Dictionary in list("buildings"):
		var r: Variant = b.get("recipe")
		if r is Dictionary and ((r as Dictionary).get(side, {}) as Dictionary).has(resource):
			out.append(str(b["name"]))
	return out


## Everything that lists `tech` as its requirement: `[icon id, name]` pairs.
func unlocked_by(tech_id: String) -> Array[PackedStringArray]:
	var out: Array[PackedStringArray] = []
	for b: Dictionary in list("buildings"):
		if str(b.get("tech")) == tech_id:
			out.append(PackedStringArray(["building/" + str(b["id"]), str(b["name"])]))
	for u: Dictionary in list("units"):
		if str(u.get("tech")) == tech_id:
			out.append(PackedStringArray(["unit/" + str(u["id"]), str(u["name"])]))
	return out


func _load() -> void:
	if not _lists.is_empty():
		return
	_lists = Game.catalog()
	for cat: String in _lists:
		if not _lists[cat] is Array:
			continue
		var table := {}
		for e: Dictionary in _lists[cat]:
			table[str(e.get("id", ""))] = e
		_by_id[cat] = table
