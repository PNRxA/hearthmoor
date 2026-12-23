class_name PersonCard
extends VBoxContainer
## Somebody from the street: who they are, what they do, whom they love and what is on their mind.

## Asked again this often, because people change their minds.
const ASK_SECS := 4.0
const PAGES := 2
## Faces that fit side by side on a wide card, and on a narrow one.
const ROW := 7
const FACES := 6

var _hud: Hud
var _id := -1
var _wait := 0.0
var _seen := ""
var _p: Dictionary = {}
var _portrait: HBoxContainer
var _name: Label
var _job: Label
var _fame: Rich
var _thought: Rich
var _thought_box: Control
var _facts: VBoxContainer
var _kin_title: Label
var _kin: HFlowContainer
var _tale: VBoxContainer
var _buttons: HBoxContainer
var _pin: Button


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	add_theme_constant_override("separation", 6)
	_portrait = Ui.hbox(0)
	_name = Ui.label("", "Head")
	_name.clip_text = true
	_name.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var close := Ui.button("", "close", func() -> void: _hud.view.clear_selection(), "SmallButton")
	close.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_job = Ui.para("")
	_fame = Rich.new().wrap()
	var words := Ui.vbox(2, [Ui.hbox(4, [_name, close]), _job, _fame])
	words.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(Ui.hbox(8, [_portrait, words]))
	_thought = Rich.new().wrap()
	_thought_box = Ui.box("InsetPanel", _thought)
	add_child(_thought_box)
	_facts = Ui.vbox(2)
	add_child(_facts)
	_kin_title = Ui.label(Say.t("Family"), "Muted")
	add_child(_kin_title)
	_kin = HFlowContainer.new()
	_kin.add_theme_constant_override("h_separation", 2)
	_kin.add_theme_constant_override("v_separation", 2)
	add_child(_kin)
	_tale = Ui.vbox(2)
	add_child(_tale)
	_pin = Ui.button(Say.t("Follow"), "pin", _toggle_pin, "SmallButton")
	Ui.tip(_pin, func() -> String:
		var on: bool = bool(_det().get("pinned", false))
		return (Say.t("Stop following") if on else Say.t("Follow this life")) + "\n" + Say.t("News of weddings, jobs, wounds and everything else is brought to you. A realm can follow five people at a time."))
	var story := Ui.button(Say.t("Whole story"), "chronicle", _open_story, "SmallButton")
	var find := Ui.button("", "search", _find, "SmallButton")
	Ui.tip(find, Say.t("Find\nFly to wherever they are."))
	# Above everything that can be long, so that it is always in reach.
	_buttons = Ui.hbox(4, [_pin, story, Ui.spacer(), find])
	add_child(_buttons)
	move_child(_buttons, _thought_box.get_index() + 1)
	Game.person_updated.connect(func(id: int) -> void:
		if id == _id and is_visible_in_tree():
			_fill(Game.person(id) as Dictionary))


func _det() -> Dictionary:
	var d: Variant = _p.get("detail")
	return d if d is Dictionary else {}


## With large letters there is only room for the essentials. The whole story is one click away.
static func _low() -> bool:
	return Ui.screen().y < Ui.em(600.0)


func show_person(id: int) -> void:
	_id = id
	_seen = ""
	_wait = ASK_SECS
	_p = {}
	Game.ask_person(id)
	# The face is known already if they are out in the street.
	_name.text = ""
	_job.text = Say.t("One moment...")
	_blank()
	# They do nothing yet, but without them a gamepad would lose its place on the card.
	_buttons.visible = true


func _blank() -> void:
	for c: Control in [_fame, _thought_box, _facts, _kin_title, _kin, _tale, _buttons]:
		c.visible = false
	HudWin.clear(_portrait)


## Called several times a second while the card is up.
func refresh() -> void:
	_wait -= 0.2
	if _wait <= 0.0:
		_wait = ASK_SECS
		Game.ask_person(_id)


func _fill(p: Dictionary) -> void:
	if p.is_empty() or str(p) == _seen:
		return
	_seen = str(p)
	if bool(p["gone"]):
		_blank()
		_job.text = Say.t("Nobody here has seen them lately.")
		return
	_p = p
	HudWin.clear(_portrait)
	_portrait.add_child(Folk.portrait(int(p["face"]), 64.0))
	_name.text = str(p["name"])
	var d := _det()
	if d.is_empty():
		_blank()
		_portrait.add_child(Folk.portrait(int(p["face"]), 64.0))
		var civ := _hud.civ(int(p["civ"]))
		_job.text = Say.sentences([Say.stop(Say.many([civ.get("name", Say.t("Another realm")), Folk.aged(int(p["age"]))])), Say.t("Nods politely, and says nothing about the neighbours.")])
		return
	_job.text = Say.many([d["job"], Folk.aged(int(p["age"]))])
	_fame.visible = not (d["fame"] as Array).is_empty()
	_fame.set_rich(Folk.fame_line(d["fame"] as Array))
	if _fame.visible:
		Ui.tip(_fame, Folk.fame_tips(d))
	_thought_box.visible = true
	_thought.set_rich(Ui.colored(Say.quote(Ui.plain(str(d["thought"]))), Ui.CREAM))
	_fill_facts(d)
	_fill_kin(d["kin"] as Array)
	_fill_tale(d["tale"] as Array)
	_buttons.visible = true
	var on: bool = d["pinned"]
	Ui.set_text(_pin, Say.t("Following") if on else Say.t("Follow"))
	_pin.theme_type_variation = "SmallButton"
	_pin.modulate = Ui.GOLD.lerp(Color.WHITE, 0.4) if on else Color.WHITE
	_hud.layout.call_deferred()


func _fill_facts(d: Dictionary) -> void:
	_facts.visible = true
	HudWin.clear(_facts)
	var nature := Db.entry("natures", str(d["nature"]))
	_facts.add_child(_fact("nature/" + str(d["nature"]), str(nature["name"]), "%s\n%s" % [nature["name"], nature["desc"]]))
	_facts.add_child(_place("housing", str(d["address"]), d["home"]))
	if d["work"] != null:
		var b: Dictionary = Game.building(int(d["work"]))
		if not b.is_empty():
			var kind := str(b["kind"])
			var name := Db.label("buildings", kind) if kind != "house" else str(Db.house_tier(int(b["tier"]))["name"])
			_facts.add_child(_place("building/" + kind, name, d["work"]))
	if d["faith"] != null:
		_facts.add_child(_fact("faith/" + str(d["faith"]), Say.t("Follows: {faith}", {faith = Db.label("faiths", str(d["faith"]))}), ""))
	for feud: bool in [false, true]:
		var bonds := (d["bonds"] as Array).filter(func(b: Dictionary) -> bool: return bool(b["feud"]) == feud)
		if bonds.is_empty():
			continue
		var names := Say.many(bonds.map(func(b: Dictionary) -> String: return str((b["families"] as Array)[1])))
		var line := _fact("feud" if feud else "friends", Say.t("Not speaking to: {names}", {names = names}) if feud else Say.t("Close to: {names}", {names = names}),
			"%s\n%s" % [Say.t("Feuds") if feud else Say.t("Friends"), "\n".join(bonds.map(Folk.bond_line))])
		(line.get_child(1) as Label).clip_text = true
		(line.get_child(1) as Label).size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_facts.add_child(line)


func _fact(icon: String, text: String, tip: String) -> Control:
	var row := Ui.hbox(6, [Ui.img(Ui.icon(icon), 16), Ui.label(text)])
	if not tip.is_empty():
		Ui.tip(row, tip)
	return row


## A line that leads to a building.
func _place(icon: String, text: String, id: Variant) -> Control:
	if id == null:
		return _fact(icon, text, "")
	var b := Ui.button(text, "", func() -> void: _hud.view.select_building(int(id)), "GhostButton")
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	Ui.tip(b, Say.t("Go and look"))
	return Ui.hbox(6, [Ui.img(Ui.icon(icon), 16), b])


func _fill_kin(all: Array) -> void:
	var near := all.filter(func(k: Dictionary) -> bool: return str(k["tie"]) != "housemate")
	_kin_title.visible = not all.is_empty() and not _low()
	_kin_title.text = Say.t("Family") if not near.is_empty() else Say.t("Under the same roof")
	_kin.visible = not all.is_empty()
	HudWin.clear(_kin)
	# Family first. Lodgers only fill up the row.
	var shown: Array = all.slice(0, FACES if _low() else clampi(near.size(), ROW, 2 * ROW))
	for k: Dictionary in shown:
		var lodger := str(k["tie"]) == "housemate"
		var b := Folk.face(_hud, k, "%s\n%s" % [k["name"], Say.known(str(Folk.TIES[k["tie"]]), {name = _p["name"]}, "what somebody is to another")])
		b.modulate.a = 0.6 if lodger else 1.0
		_kin.add_child(b)


func _fill_tale(all: Array) -> void:
	_tale.visible = not all.is_empty() and not _low()
	HudWin.clear(_tale)
	for i in range(maxi(0, all.size() - PAGES), all.size()):
		var t: Dictionary = all[i]
		_tale.add_child(Ui.para(Say.pair(Timeline.when(int(t["tick"])), t["text"])))


func _toggle_pin() -> void:
	if _det().is_empty():
		return
	var on: bool = not bool(_det().get("pinned", false))
	if on and (Folk.own()["pins"] as Array).size() >= 5:
		_hud.toast(Say.t("You follow five people already. Let one of them go first"))
		return
	Game.command("follow", {"person": _id, "on": on})
	_wait = 0.0


func _open_story() -> void:
	if _det().is_empty():
		return
	_hud.open_window(LifeWin.new(_hud, _p))


func _find() -> void:
	if _det().is_empty():
		return
	var at: Vector2 = _hud.view.person_spot(_id)
	var d := _det()
	if at.x >= 0.0:
		_hud.view.focus_tile(Vector2i(at))
	elif d["unit"] != null and not (Game.unit(int(d["unit"])) as Dictionary).is_empty():
		_hud.view.focus_tile(Vector2i(Game.unit(int(d["unit"]))["pos"] as Vector2))
	elif d["home"] != null:
		_hud.view.focus_tile(Game.building(int(d["home"]))["at"] as Vector2i)
	else:
		_hud.toast(Say.t("Nobody knows where they are right now"), false)
