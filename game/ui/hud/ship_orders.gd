class_name ShipOrders
extends VBoxContainer
## Going aboard and ashore: who a transport carries, and the orders to load and land.

const EVERYONE := -1

var _hud: Hud
var _ids := PackedInt32Array()
var _squads := PackedInt32Array()
var _laden := PackedInt32Array()
var _aboard: Label
var _list: HFlowContainer
var _key := ""
var _embark: Button
var _land: Button


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 4)
	_aboard = Ui.label("", "Muted")
	add_child(_aboard)
	_list = HFlowContainer.new()
	_list.add_theme_constant_override("h_separation", 4)
	_list.add_theme_constant_override("v_separation", 4)
	add_child(_list)
	_embark = Ui.button(Say.t("Go aboard"), "embark", _pick_ship, "SmallButton")
	Ui.tip(_embark, Say.t("Go aboard\nPick a Transport Cog. If it is at rest it comes to the nearest shore. <<You can also right-click the ship.|{pad_order} on the ship does the same.>>"))
	_land = Ui.button(Say.c("order to a ship", "Land"), "disembark", _pick_shore.bind(EVERYONE), "SmallButton")
	Ui.tip(_land, Say.t("Land\nPick a place ashore. The ship finds the nearest beach and everyone walks on from there. <<You can also right-click the land.|{pad_order} on the land does the same.>>"))
	add_child(Ui.hbox(4, [_embark, _land]))


func show_units(units: Array[Dictionary]) -> void:
	_squads.clear()
	_laden.clear()
	_ids.clear()
	var room := 0
	var passengers: Array[Dictionary] = []
	for u in units:
		var def := Db.unit(str(u["kind"]))
		if not bool(def.get("ship", false)):
			_squads.append(int(u["id"]))
			continue
		_ids.append(int(u["id"]))
		room += int(def.get("hold", 0))
		var cargo: Array = u["cargo"]
		if not cargo.is_empty():
			_laden.append(int(u["id"]))
			for c: Dictionary in cargo:
				passengers.append(c)
	_embark.visible = not _squads.is_empty() and not Game.my_units("transport_cog").is_empty()
	_land.visible = not _laden.is_empty()
	_aboard.visible = room > 0
	_aboard.text = Say.t("Squads aboard: {n} of {room}", {n = passengers.size(), room = int(room)}) if not passengers.is_empty() else Say.n(room, "Room for {n} squad", "Room for {n} squads")
	visible = _embark.visible or _land.visible or _aboard.visible
	_list.visible = not passengers.is_empty()
	var key := str(passengers)
	if key == _key:
		return
	_key = key
	for c in _list.get_children():
		_list.remove_child(c)
		c.queue_free()
	for p in passengers:
		var id := int(p["id"])
		var b := Ui.button("", "unit/" + str(p["kind"]), _pick_shore.bind(id), "SlotButton")
		b.custom_minimum_size = Vector2(46, 44)
		Ui.tip(b, Db.label("units", str(p["kind"])) + "\n" + Say.t("At {hp}% strength. <<Click|Press>> to land only this squad.", {hp = roundi(float(p["hp"]) * 100.0)}))
		_list.add_child(b)


func _pick_ship() -> void:
	var units := _squads.duplicate()
	_hud.pick_target("embark", "[i embark] " + Say.t("<<Click|Pick>> a Transport Cog to go aboard."), func(_tile: Vector2i, unit: int, _building: int) -> void:
		if unit < 0 or int(Db.unit(str(Game.unit(unit).get("kind", ""))).get("hold", 0)) == 0:
			_hud.toast(Say.t("Pick one of your Transport Cogs"))
			return
		Game.command("embark", {"units": units, "ship": unit}))


func _pick_shore(only: int) -> void:
	var ships := _laden.duplicate()
	_hud.pick_target("disembark", "[i disembark] " + Say.t("<<Click|Pick>> where to land."), func(tile: Vector2i, _unit: int, _building: int) -> void:
		var one: Variant = null if only == EVERYONE else only
		Game.command("disembark", {"ships": ships, "at": Vector2(tile) + Vector2(0.5, 0.5), "only": one}))
