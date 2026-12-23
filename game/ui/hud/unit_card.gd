class_name UnitCard
extends VBoxContainer
## One squad in detail or many in groups, with stances and orders.

# translate
const STANCES := {
	"aggressive": ["aggressive", "Aggressive\nChase anything hostile in sight."],
	"defensive": ["defend", "Defensive\nFight what comes close, then return."],
	"hold_ground": ["hold", "Hold ground\nNever leave this position."],
}
## Whoever can be sent to look around alone.
const EXPLORERS: Array[String] = ["scout", "transport_cog", "galley", "frigate"]
# translate "what a squad is doing"
const ACTIVITY := {"idle": "Standing by", "moving": "On the move", "fighting": "Fighting", "trading": "Trading", "exploring": "Exploring",
	"fishing": "Fishing"}

var _hud: Hud
var _ids := PackedInt32Array()
var _mine := false
var _icon: TextureRect
var _name: Label
var _sub: Label
var _stars: HBoxContainer
var _hp: Meter
var _stats: Tokens
var _groups: HFlowContainer
var _group_key := ""
var _orders: VBoxContainer
var _stances: Segments
var _explore: Button
var _found: Button
var _route: Button
var _attack: Button
var _disband: Button
var _ship: ShipOrders
var _captain: CaptainRow
var _armed := false


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 6)
	_icon = Ui.img(null, 32)
	_name = Ui.label("", "Head")
	_name.clip_text = true
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_stars = Ui.hbox(0)
	for i in 3:
		_stars.add_child(Ui.img(Ui.icon("star"), 16))
	Ui.tip(_stars, Say.t("Veterans\nExperience makes them hit harder and last longer."))
	var close := Ui.button("", "close", func() -> void: _hud.view.clear_selection(), "SmallButton")
	close.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(Ui.hbox(8, [_icon, _name, _stars, close]))
	_sub = Ui.label("", "Muted")
	_sub.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hp = Meter.new(16, "green")
	add_child(Ui.hbox(8, [_sub, _hp]))
	_stats = Tokens.new()
	add_child(_stats)
	_groups = HFlowContainer.new()
	_groups.add_theme_constant_override("h_separation", 4)
	_groups.add_theme_constant_override("v_separation", 4)
	add_child(_groups)
	_orders = Ui.vbox(6)
	add_child(_orders)
	_stances = Segments.new(0)
	for id: String in STANCES:
		_stances.add(id, "", str((STANCES[id] as Array)[0]), Say.known(str((STANCES[id] as Array)[1])), "SpeedButton")
	_stances.picked.connect(func(id: String) -> void: Game.command("set_stance", {"units": _ids, "stance": id}))
	_attack = Ui.button(Say.t("Attack"), "attack", _attack_move, "SmallButton")
	Ui.tip(_attack, Say.t("Attack move\nMarch somewhere and fight everything on the way."))
	var stop := Ui.button("", "stop", func() -> void: Game.command("stop", {"units": _ids}), "SmallButton")
	Ui.tip(stop, Say.t("Stop"))
	_disband = Ui.button("", "disband", _do_disband, "SmallButton")
	Ui.tip(_disband, Say.t("Disband\nOn your own land they hang up their gear and go home as citizens. Anywhere else they scatter, and you lose them."))
	_orders.add_child(Ui.hbox(4, [_attack, stop, _stances, Ui.spacer(), _disband]))
	_explore = Ui.button(Say.t("Explore"), "explore", func() -> void:
		Game.command("auto_explore", {"units": _ids, "on": not _exploring()}), "SmallButton")
	Ui.tip(_explore, Say.t("Explore on their own\nThey look for ruins and unknown lands or waters until told otherwise."))
	_found = Ui.button(Say.t("Found town here"), "found_town", func() -> void: Game.command("found_town", {"unit": _ids[0]}), "SmallButton")
	Ui.tip(_found, Say.t("Found a town\nThe settlers build a new Town Hall where they stand. Keep some distance from other towns."))
	_route = Ui.button(Say.t("Trade route"), "route", _pick_route, "SmallButton")
	Ui.tip(_route, Say.t("Create a trade route\nCaravans go to towns, markets, docks and trading posts. Trade ships sail from dock to dock. Longer trips earn more."))
	_orders.add_child(Ui.hbox(4, [_explore, _found, _route]))
	_captain = CaptainRow.new(_hud)
	_orders.add_child(_captain)
	_ship = ShipOrders.new(_hud)
	_orders.add_child(_ship)


## What can be ordered now, for the wheel of the gamepad: `Wheel.entries`.
func orders() -> Array[Dictionary]:
	refresh()
	var all: Array[Dictionary] = []
	for b in _orders.find_children("*", "Button", true, false):
		var button := b as Button
		if not button.is_visible_in_tree() or button.get_parent() == _ship._list:
			continue
		var text := button.text if not button.text.is_empty() else str(button.get_meta("tip", "")).get_slice("\n", 0)
		all.append({"icon": button.icon, "text": text, "action": func() -> void: button.pressed.emit(), "off": button.disabled,
			"lit": button.button_pressed, "note": Say.t("Then once more") if button == _disband and not _armed else ""})
	return all


func mine() -> bool:
	return _mine


func show_units(ids: PackedInt32Array) -> void:
	_ids = ids
	_group_key = ""
	_disarm()
	refresh()


func refresh() -> void:
	var units: Array[Dictionary] = []
	var alive := PackedInt32Array()
	for id in _ids:
		var u: Dictionary = Game.unit(id)
		if not u.is_empty():
			units.append(u)
			alive.append(id)
	_ids = alive
	if units.is_empty():
		_hud.view.clear_selection()
		return
	var first := units[0]
	var owner_id: Variant = first.get("owner")
	_mine = owner_id != null and int(owner_id) == Game.my_civ()
	var single := units.size() == 1
	var kinds: Dictionary = {}
	var hp := 0.0
	var max_hp := 0.0
	for u in units:
		var k := str(u["kind"])
		if not kinds.has(k):
			kinds[k] = [] as Array[int]
		(kinds[k] as Array[int]).append(int(u["id"]))
		hp += float(u["hp"])
		max_hp += float(u["max_hp"])
	var kind := str(first["kind"])
	var def := Db.unit(kind)
	_icon.texture = Ui.icon("unit/" + kind)
	Ui.tip(_icon, Tips.unit.bind(kind, false))
	_name.text = str(def["name"]) if kinds.size() == 1 else Say.n(units.size(), "{n} squad", "{n} squads")
	if kinds.size() == 1 and not single:
		_name.text = "%d x %s" % [units.size(), def["name"]]
	_stars.visible = single and int(first["rank"]) > 0
	for i in 3:
		(_stars.get_child(i) as Control).visible = i < int(first["rank"])
	_hp.set_value(hp / maxf(1.0, max_hp))
	_hp.caption = "%d / %d" % [int(hp), int(max_hp)]
	_hp.fill = "green" if hp > max_hp * 0.6 else ("gold" if hp > max_hp * 0.3 else "red")
	if owner_id == null:
		_sub.text = Say.t("Pirates") if bool(def.get("ship", false)) else Say.t("Raiders")
	elif not _mine:
		_sub.text = str(_hud.civ(int(owner_id)).get("name", Say.t("Foreign")))
	elif single:
		_sub.text = Say.known(str(ACTIVITY.get(str(first["activity"]), "")), {}, "what a squad is doing")
	else:
		_sub.text = Say.t("Together")
	_sub.theme_type_variation = "Bad" if owner_id == null else "Muted"
	_stats.visible = kinds.size() == 1
	if _stats.visible:
		var items: Array[Array] = [["attack", str(int(def["attack"])), Ui.CREAM], ["armor", str(int(def["armor"])), Ui.CREAM],
			["speed", Ui.trim(float(def["speed"])), Ui.CREAM], ["vision", str(int(def["vision"])), Ui.CREAM]]
		if float(def["range"]) > 2.0:
			items.insert(2, ["range", Ui.trim(float(def["range"])), Ui.CREAM])
		if float(def["upkeep"]) > 0.0 and _mine:
			items.append(["upkeep", Ui.trim(float(def["upkeep"]) * units.size()), Ui.MUTED])
		_stats.set_items(items)
	_refresh_groups(kinds)
	_orders.visible = _mine
	if _mine:
		_refresh_orders(units, kinds, def)


func _refresh_groups(kinds: Dictionary) -> void:
	_groups.visible = kinds.size() > 1
	var key := str(kinds)
	if key == _group_key:
		return
	_group_key = key
	for c in _groups.get_children():
		_groups.remove_child(c)
		c.queue_free()
	for k: String in kinds:
		var ids := PackedInt32Array(kinds[k] as Array[int])
		var b := Ui.button("%d" % ids.size(), "unit/" + k, func() -> void: _hud.view.select_units(ids), "SlotButton")
		Ui.tip(b, Db.label("units", k) + "\n" + Say.t("<<Click|Press>> to select only these."))
		_groups.add_child(b)


func _refresh_orders(units: Array[Dictionary], kinds: Dictionary, def: Dictionary) -> void:
	var fighters := units.any(func(u: Dictionary) -> bool: return bool(Db.unit(str(u["kind"])).get("military", false)))
	_stances.visible = fighters
	_attack.visible = fighters
	var stance := str(units[0]["stance"])
	_stances.select(stance if units.all(func(u: Dictionary) -> bool: return str(u["stance"]) == stance) else "")
	var kind := str(def["id"])
	_explore.visible = kinds.size() == 1 and kind in EXPLORERS
	_explore.text = Say.t("Stop exploring") if _exploring() else Say.t("Explore")
	_found.visible = units.size() == 1 and kind == "settler"
	_route.visible = units.size() == 1 and bool(def.get("trades", false))
	_route.text = Say.t("Change route") if str(units[0]["activity"]) == "trading" else (Say.t("Sea route") if kind == "trade_ship" else Say.t("Trade route"))
	_ship.show_units(units)
	_captain.show_unit(int(units[0]["id"]) if units.size() == 1 and fighters and not bool(def.get("ship", false)) else -1)


func _exploring() -> bool:
	return not _ids.is_empty() and str(Game.unit(_ids[0]).get("activity", "")) == "exploring"


func _attack_move() -> void:
	var ids := _ids
	_hud.pick_target("attack", "[i attack] " + Say.t("<<Click|Pick>> where to attack."), func(tile: Vector2i, unit: int, building: int) -> void:
		if unit >= 0 and _hostile(Game.unit(unit)):
			Game.command("attack_unit", {"units": ids, "target": unit})
		elif building >= 0 and _hostile(Game.building(building)):
			Game.command("attack_building", {"units": ids, "target": building})
		else:
			Game.command("move", {"units": ids, "to": Vector2(tile) + Vector2(0.5, 0.5), "attack": true}))


func _hostile(thing: Dictionary) -> bool:
	if thing.is_empty():
		return false
	var o: Variant = thing.get("owner")
	return o == null or str(_hud.civ(int(o)).get("relation", "")) == "war"


func _pick_route() -> void:
	_hud.pick_route(_ids[0])


func _do_disband() -> void:
	if _armed:
		Game.command("disband", {"units": _ids})
		_disarm()
		return
	_armed = true
	Ui.set_text(_disband, Say.t("Really?"))
	if Pad.on:
		_hud.toast(Say.t("Disband them? Say so once more."), false)
	get_tree().create_timer(2.5).timeout.connect(_disarm)


func _disarm() -> void:
	_armed = false
	Ui.set_text(_disband, "")
