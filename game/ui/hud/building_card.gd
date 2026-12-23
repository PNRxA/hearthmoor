class_name BuildingCard
extends VBoxContainer
## Everything about one building, and the orders its owner can give.

# translate
const STATES := {
	"constructing": ["Under construction", "Amber", "builders"], "working": ["Working", "Good", "check"], "passive": ["In good order", "Muted", "check"],
	"paused": ["Paused", "Amber", "pause"], "no_workers": ["No workers", "Bad", "workers"], "missing_input": ["Waiting for: {goods}", "Bad", "warning"],
	"storage_full": ["The stores are full: {goods}", "Amber", "storage"], "burning": ["On fire!", "Bad", "danger"],
}
const RAISABLE: Array[String] = ["town_center"]

var _hud: Hud
var _id := -1
## Everything selected; orders go to all of them, the card describes the first.
var _ids := PackedInt32Array()
var _view: Dictionary = {}
var _kind := ""
var _icon: TextureRect
var _name: Label
var _rename: Button
var _edit: LineEdit
var _state_icon: TextureRect
var _state: Label
var _hp: Meter
var _progress: Meter
var _owner: HBoxContainer
var _owner_crest: Crest
var _owner_name: Label
var _detail: VBoxContainer
var _staff: HBoxContainer
var _workers: Stepper
var _auto: Button
var _priority: Segments
var _output: HBoxContainer
var _flows: Tokens
var _cycle: Meter
var _efficiency: Label
var _offers: Rich
var _home: VBoxContainer
var _residents: Label
var _needs: GridContainer
var _upgrade: Tokens
var _needs_title: Label
var _train: VBoxContainer
var _train_row: HBoxContainer
var _queue_row: HBoxContainer
var _queue_bar: Meter
var _queue_icons: Array[Button] = []
var _rally: Button
var _pause: Button
var _repair: Button
var _raze: Button
var _raze_armed := false
var _hall: HallStrip
var _faith: Rich
var _folk: FaceRow


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 6)
	_icon = Ui.img(null, 32)
	_name = Ui.label("", "Head")
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_rename = Ui.button("", "edit", _begin_rename, "SmallButton")
	_rename.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	Ui.tip(_rename, Say.t("Rename this town"))
	_rename.set_meta("nav_late", true)
	_edit = Form.line("", Say.t("Town name"), 24)
	_edit.visible = false
	_edit.set_meta("type_now", true)
	_edit.text_submitted.connect(_finish_rename)
	_edit.focus_exited.connect(func() -> void: _end_rename())
	var close := Ui.button("", "close", func() -> void: _hud.view.clear_selection(), "SmallButton")
	close.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(Ui.hbox(8, [_icon, _name, _edit, _rename, close]))
	_state_icon = Ui.img(null, 16)
	_state = Ui.label("")
	_state.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_state.clip_text = true
	_hp = Meter.new(8, "green")
	_hp.size_flags_horizontal = Control.SIZE_FILL
	_hp.custom_minimum_size.x = 90
	_hp.mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(_hp, func() -> String: return Say.t("Condition\n{hp} of {max_hp}", {hp = int(_view.get("hp", 0)), max_hp = int(_view.get("max_hp", 0))}))
	add_child(Ui.hbox(6, [_state_icon, _state, _hp]))
	_progress = Meter.new(16, "gold")
	add_child(_progress)
	_owner_crest = Crest.new(24)
	_owner_name = Ui.label("", "Muted")
	_owner = Ui.hbox(8, [_owner_crest, _owner_name])
	add_child(_owner)
	_faith = Rich.new().wrap()
	Ui.tip(_faith, func() -> String: return Creed.tip(_hud, str(_view["faith"])) if _view.get("faith") != null else "")
	add_child(_faith)
	_folk = FaceRow.new(_hud)
	add_child(_folk)
	_detail = Ui.vbox(6)
	add_child(_detail)
	_hall = HallStrip.new(_hud)
	_detail.add_child(_hall)
	_build_staff()
	_build_output()
	_build_home()
	_build_training()
	_build_footer()


func _build_staff() -> void:
	_workers = Stepper.new(50)
	_workers.stepped.connect(_step_workers)
	_auto = Ui.button(Say.t("Auto"), "", func() -> void:
		_order("set_workers", {"workers": null if _auto.button_pressed else _workers_now()}), "SmallButton")
	_auto.toggle_mode = true
	Ui.tip(_auto, Say.t("Automatic staffing\nWorkers come and go as the realm needs them."))
	_priority = Segments.new(0)
	for p: Array in [["0", "arrow_down", Say.t("Low priority\nStaffed last")], ["1", "workers", Say.t("Normal priority")], ["2", "arrow_up", Say.t("High priority\nStaffed first")]]:
		_priority.add(str(p[0]), "", str(p[1]), p[2], "SpeedButton")
	_priority.picked.connect(func(id: String) -> void: _order("set_priority", {"priority": id.to_int()}))
	var icon := Ui.img(Ui.icon("workers"), 16)
	Ui.tip(icon, Say.t("Workers"))
	_staff = Ui.hbox(6, [icon, _workers, _auto, Ui.spacer(), _priority])
	_detail.add_child(_staff)


func _build_output() -> void:
	_flows = Tokens.new()
	_flows.mouse_filter = Control.MOUSE_FILTER_PASS
	Ui.tip(_flows, func() -> String:
		var out := Say.t("Goods per minute")
		var flows: Dictionary = _det().get("flows", {})
		for r: String in flows:
			out += "\n[i resource/%s] %s  %s" % [r, Db.label("resources", r), Ui.delta(float(flows[r]))]
		return out)
	_efficiency = Ui.label("")
	Ui.tip(_efficiency, _efficiency_tip)
	_cycle = Meter.new(8, "blue")
	_output = Ui.hbox(8, [_flows, Ui.label(Say.t("per min"), "Dim"), _cycle, _efficiency])
	_detail.add_child(_output)
	_offers = Rich.new().wrap()
	_detail.add_child(_offers)


func _build_home() -> void:
	_residents = Ui.label("")
	_needs_title = Ui.label("", "Muted")
	_needs = GridContainer.new()
	_needs.columns = 2
	_needs.add_theme_constant_override("h_separation", 16)
	_needs.add_theme_constant_override("v_separation", 2)
	_upgrade = Tokens.new()
	_home = Ui.vbox(4, [Ui.hbox(6, [Ui.img(Ui.icon("housing"), 16), _residents]), _needs_title, _needs, _upgrade])
	_detail.add_child(_home)


func _build_training() -> void:
	_train_row = Ui.hbox(4)
	_queue_row = Ui.hbox(4)
	_queue_bar = Meter.new(16, "blue")
	_rally = Ui.button("", "rally", _set_rally, "SmallButton")
	Ui.tip(_rally, Say.t("Rally point\nNew units walk here. <<Right click|{nav_second}>> to clear."))
	# translators: a button that takes the rally point or the key away
	Pad.second(_rally, Say.t("Clear"), func() -> void: Game.command("set_rally", {"building": _id, "at": null}))
	_rally.gui_input.connect(func(e: InputEvent) -> void:
		var b := e as InputEventMouseButton
		if b != null and b.pressed and b.button_index == MOUSE_BUTTON_RIGHT:
			Game.command("set_rally", {"building": _id, "at": null}))
	var top := Ui.hbox(6, [Ui.label(Say.t("Train"), "Muted"), Ui.spacer(), _rally])
	_train = Ui.vbox(4, [top, _train_row, _queue_row, _queue_bar])
	_detail.add_child(_train)


func _build_footer() -> void:
	_pause = Ui.button(Say.t("Pause"), "pause", func() -> void:
		_order("set_paused", {"paused": str((_view["state"] as Dictionary)["type"]) != "paused"}), "SmallButton")
	_repair = Ui.button(Say.t("Repair"), "repair", func() -> void: _order("repair", {}), "SmallButton")
	Ui.tip(_repair, Say.t("Repair\nBuilders mend the damage for a share of the building's cost."))
	_raze = Ui.button("", "demolish", _demolish, "SmallButton")
	Ui.tip(_raze, Say.t("Demolish\nTear it down for some of the materials."))
	_detail.add_child(Ui.hbox(4, [_pause, _repair, Ui.spacer(), _raze]))


func show_buildings(ids: PackedInt32Array) -> void:
	_ids = ids
	_id = ids[0]
	_view = {}
	_kind = ""
	_disarm()
	_end_rename()
	refresh()


func _order(command: String, args: Dictionary) -> void:
	for id in _ids:
		var a := args.duplicate()
		a["building"] = id
		Game.command(command, a)


func _det() -> Dictionary:
	var d: Variant = _view.get("detail")
	return d if d is Dictionary else {}


func refresh() -> void:
	var b: Dictionary = Game.building(_id)
	if b.is_empty():
		_hud.view.clear_selection()
		return
	_view = b
	var kind := str(b["kind"])
	var def := Db.building(kind)
	if kind != _kind:
		_kind = kind
		_icon.texture = Ui.icon("building/" + kind)
		Ui.tip(_icon, Tips.building.bind(kind, false))
		_fill_training(def)
		_offers.set_rich(_offer_text(def))
	var mine: bool = int(b["owner"]) == Game.my_civ()
	var town := b.get("name") != null
	if _ids.size() > 1:
		_name.text = "%d x %s" % [_ids.size(), def["name"]]
	else:
		_name.text = str(b["name"]) if town else (str(Db.house_tier(int(b["tier"]))["name"]) if kind == "house" else str(def["name"]))
	_rename.visible = town and mine and _ids.size() == 1 and not _edit.visible
	_refresh_state(b)
	_owner.visible = not mine
	if not mine:
		var c := _hud.civ(int(b["owner"]))
		if not c.is_empty():
			_owner_crest.set_civ(str(c["culture"]), int(c["color"]))
			_owner_name.text = Say.pair(c["name"], Ui.relation(str(c["relation"])))
	_faith.visible = b.get("faith") != null
	if _faith.visible:
		_faith.set_rich("[i faith/%s] %s" % [b["faith"], Say.t("Faith: {faith}", {faith = Db.label("faiths", str(b["faith"]))})])
	var home := kind == "house" or town
	_folk.show_place(_id if _ids.size() == 1 and (home or mine) else -1, home and str((b["state"] as Dictionary)["type"]) != "constructing")
	var d := _det()
	_detail.visible = mine
	if d.is_empty():
		return
	_refresh_detail(b, d, def)


func _refresh_state(b: Dictionary) -> void:
	var st: Dictionary = b["state"]
	var type := str(st["type"])
	var spec: Array = STATES.get(type, [type.capitalize(), "Muted", "info"])
	var text := Say.known(str(spec[0]), {goods = Db.label("resources", str(st.get("value", "")))})
	var hp := float(b["hp"]) / maxf(1.0, float(b["max_hp"]))
	if type == "passive" and hp < 0.95:
		text = Say.t("Damaged")
		spec = ["", "Amber", "repair"]
	var det: Variant = b.get("detail")
	var trouble: Variant = (det as Dictionary).get("trouble") if det is Dictionary else null
	if trouble != null and type in ["working", "passive", "no_workers"]:
		text = Db.label("troubles", str(trouble))
		spec = ["", "Amber", "trouble/" + str(trouble)]
	_state.text = text
	_state.theme_type_variation = str(spec[1])
	_state_icon.texture = Ui.icon(str(spec[2]))
	Ui.tip(_state_icon, "" if trouble == null else "%s\n%s" % [Db.label("troubles", str(trouble)), Db.entry("troubles", str(trouble))["desc"]])
	_hp.set_value(hp)
	_hp.fill = "green" if hp > 0.6 else ("gold" if hp > 0.3 else "red")
	_progress.visible = type == "constructing"
	if type == "constructing":
		_progress.set_value(float(st["value"]))
		_progress.caption = "%d%%" % int(float(st["value"]) * 100.0)


func _refresh_detail(b: Dictionary, d: Dictionary, def: Dictionary) -> void:
	var type := str((b["state"] as Dictionary)["type"])
	var built := type != "constructing"
	var jobs := int(def["workers"])
	_hall.visible = built and _kind == "town_center"
	if _hall.visible:
		_hall.show_town(_id)
	_staff.visible = built and jobs > 0
	if _staff.visible:
		var wanted: Variant = d["workers_wanted"]
		var now := int(d["workers"])
		_workers.set_text("%d / %d" % [now if wanted == null else int(wanted), jobs], "Bad" if now == 0 else "")
		_workers.minus.disabled = _workers_now() <= 0
		_workers.plus.disabled = _workers_now() >= jobs
		_auto.set_pressed_no_signal(wanted == null)
		_priority.select(str(int(d["priority"])))
	var flows: Dictionary = d["flows"]
	_output.visible = built and (def.get("recipe") != null or not flows.is_empty())
	if _output.visible:
		_flows.set_flows(flows)
		_cycle.visible = def.get("recipe") != null
		_efficiency.visible = _cycle.visible
		_cycle.set_value(float(d["progress"]))
		var e := float(d["efficiency"])
		_efficiency.text = "%d%%" % roundi(e * 100.0)
		_efficiency.theme_type_variation = "Good" if e >= 0.95 else ("Amber" if e >= 0.5 else "Bad")
	_offers.visible = built and _kind != "house" and not _offers.text.is_empty()
	_home.visible = built and _kind == "house"
	if _home.visible:
		_refresh_home(b, d)
	_train.visible = built and _train_row.get_child_count() > 0
	if _train.visible:
		_refresh_training(d)
	_pause.visible = built and (jobs > 0 or def.get("recipe") != null)
	var paused := type == "paused"
	_pause.text = Say.t("Resume") if paused else Say.t("Pause")
	_pause.icon = Ui.icon("play" if paused else "pause")
	_repair.visible = built and float(b["hp"]) < float(b["max_hp"]) - 0.5


func _workers_now() -> int:
	var d := _det()
	if d.is_empty():
		return 0
	return int(d["workers"]) if d["workers_wanted"] == null else int(d["workers_wanted"])


func _step_workers(dir: int) -> void:
	var n := clampi(_workers_now() + dir, 0, int(Db.building(_kind)["workers"]))
	_order("set_workers", {"workers": n})


func _efficiency_tip() -> String:
	var def := Db.building(_kind)
	var t := Say.t("Efficiency") + "\n" + Ui.colored(Say.t("Staff, surroundings and realm bonuses together."), Ui.MUTED)
	if not str(def.get("site", "")).is_empty():
		t += "\n" + str(def["site"])
	return t


func _offer_text(def: Dictionary) -> String:
	var parts: Array[String] = []
	for s: String in def.get("services", []):
		parts.append("[i service/%s] %s" % [s, Db.label("services", s)])
	if float(def.get("knowledge", 0.0)) > 0.0:
		parts.append("[i knowledge] +%s" % Ui.trim(float(def["knowledge"])))
	if float(def.get("culture", 0.0)) > 0.0:
		parts.append("[i culture] +%s" % Ui.trim(float(def["culture"])))
	if float(def.get("storage", 0.0)) > 0.0:
		parts.append("[i storage] +%s" % Ui.num(float(def["storage"])))
	if float(def.get("upkeep", 0.0)) > 0.0:
		parts.append("[i upkeep] -%s" % Ui.trim(float(def["upkeep"])))
	return "   ".join(parts)


func _refresh_home(b: Dictionary, d: Dictionary) -> void:
	_residents.text = Say.t("{residents} of {capacity} live here", {residents = int(d["residents"]), capacity = int(d["capacity"])})
	var tier := int(b["tier"])
	var top := tier >= Db.list("house_tiers").size()
	var next := Db.house_tier(tier + 1)
	var missing: Array = d["missing"]
	var shown: Array = Db.house_tier(tier)["needs"] if top else next["needs"]
	if top:
		_needs_title.text = Say.t("As fine as homes get. Keep it supplied:")
	elif missing.is_empty():
		var ready: bool = Game.can_afford(next["upgrade_cost"] as Dictionary)
		_needs_title.text = Say.t("Soon it grows: {house}", {house = next["name"]}) if ready else Say.t("Goods are missing for the next home: {house}", {house = next["name"]})
	else:
		_needs_title.text = Say.t("For the next home: {house}", {house = next["name"]})
	Ui.tip(_needs_title, "" if top else Tips.house_needs(tier))
	_upgrade.visible = not top and missing.is_empty()
	if _upgrade.visible:
		_upgrade.set_cost(next["upgrade_cost"] as Dictionary)
	var key := "%s|%s|%d" % [shown, missing, tier]
	if _needs.get_meta("key", "") == key:
		return
	_needs.set_meta("key", key)
	for c in _needs.get_children():
		_needs.remove_child(c)
		c.queue_free()
	for s: String in shown:
		var has := not missing.has(s)
		var service := Db.entry("services", s)
		var row := Ui.hbox(4, [Ui.img(Ui.icon("check" if has else "cross"), 16), Ui.img(Ui.icon("service/" + s), 16),
			Ui.label(str(service["name"]), "" if has else "Bad")])
		# translators: whether a service reaches a house
		Ui.tip(row, "%s\n%s\n%s" % [service["name"], Ui.colored(Say.t("In reach"), Ui.GOOD) if has else Ui.colored(Say.t("Missing"), Ui.BAD), service["desc"]])
		_needs.add_child(row)


func _fill_training(def: Dictionary) -> void:
	for c in _train_row.get_children():
		_train_row.remove_child(c)
		c.queue_free()
	for u: String in def.get("trains", []):
		var b := Ui.button("", "unit/" + u, func() -> void: Game.command("train", {"building": _id, "unit": u}), "SlotButton")
		b.custom_minimum_size = Vector2(46, 44)
		b.set_meta("unit", u)
		Ui.tip(b, Tips.unit.bind(u))
		_train_row.add_child(b)


func _refresh_training(d: Dictionary) -> void:
	var known: Array = Db.own().get("known", [])
	for c: Button in _train_row.get_children():
		var u := Db.unit(str(c.get_meta("unit")))
		var tech := str(u.get("tech"))
		var locked := not Db.tech(tech).is_empty() and not known.has(tech)
		c.disabled = locked
		var poor: bool = not Game.can_afford(u["cost"] as Dictionary)
		c.modulate = Color(1, 1, 1, 0.45) if locked else (Color(1.0, 0.72, 0.68) if poor else Color.WHITE)
	var queue: Array = d["queue"]
	while _queue_icons.size() < mini(queue.size(), 7):
		var i := _queue_icons.size()
		var b := Ui.button("", "", func() -> void: Game.command("cancel_train", {"building": _id, "index": i}), "SlotButton")
		b.custom_minimum_size = Vector2(28, 28)
		b.expand_icon = true
		Ui.tip(b, Say.t("Cancel\nYou get the full cost back."))
		_queue_icons.append(b)
		_queue_row.add_child(b)
	for i in _queue_icons.size():
		_queue_icons[i].visible = i < queue.size()
		if i < queue.size():
			_queue_icons[i].icon = Ui.icon("unit/" + str(queue[i]))
	_queue_row.visible = not queue.is_empty()
	_queue_bar.visible = not queue.is_empty()
	if not queue.is_empty():
		var p := float(d["train_progress"])
		_queue_bar.set_value(p)
		_queue_bar.caption = "%s, %d%%" % [Db.label("units", str(queue[0])), int(p * 100.0)]


func _set_rally() -> void:
	var id := _id
	_hud.pick_target("rally", "[i rally] " + Say.t("<<Click|Pick>> where new units should gather."), func(tile: Vector2i, _u: int, _b: int) -> void:
		Game.command("set_rally", {"building": id, "at": Vector2(tile) + Vector2(0.5, 0.5)}))


func _demolish() -> void:
	if _raze_armed:
		_order("demolish", {})
		_disarm()
		return
	_raze_armed = true
	Ui.set_text(_raze, Say.t("Really?"))
	get_tree().create_timer(2.5).timeout.connect(_disarm)


func _disarm() -> void:
	_raze_armed = false
	Ui.set_text(_raze, "")


func _begin_rename() -> void:
	_name.visible = false
	_rename.visible = false
	_edit.visible = true
	_edit.text = _name.text
	_edit.grab_focus()
	_edit.select_all()


func _finish_rename(text: String) -> void:
	text = text.strip_edges()
	if not text.is_empty() and text != _name.text:
		Game.command("rename_town", {"town": _id, "name": text})
	_end_rename()


func _end_rename() -> void:
	_edit.visible = false
	_name.visible = true
