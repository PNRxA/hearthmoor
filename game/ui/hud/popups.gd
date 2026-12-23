class_name Popups
extends VBoxContainer
## Requests that wait for an answer without stopping the game: co-rulers and postponed decisions.

## As long as the server keeps a request open.
const REQUEST_SECS := 60.0
## More would cover the view; whoever is left out can ask again.
const MAX_REQUESTS := 3

var _hud: Hud
var _dilemma: Button
var _court: Button
## What the button is about is a plea rather than somebody new.
var _plea_first := false
## Open requests: the panel of each player who wants to rule with us.
var _requests: Dictionary = {}
## Who that is, and when they asked.
var _asked: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override("separation", 6)
	_dilemma = Ui.button("", "dilemma", func() -> void: _hud.open_dilemma())
	_dilemma.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_dilemma.visible = false
	Ui.tip(_dilemma, Say.t("A decision is waiting\nIf you do not choose in time, your council will."))
	add_child(_dilemma)
	_court = Ui.button("", "governor", _open_court)
	_court.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_court.visible = false
	_court.add_theme_constant_override("icon_max_width", 32)
	add_child(_court)
	Game.co_rule_request.connect(_on_request)
	Game.own_updated.connect(refresh)


## Whether anybody wants an answer.
func waiting() -> bool:
	return get_children().any(func(c: Control) -> bool: return c.visible and not c.is_queued_for_deletion())


func refresh() -> void:
	var d: Variant = Db.own().get("dilemma")
	_refresh_court()
	_dilemma.visible = d is Dictionary and not _hud.dilemma_open()
	if _dilemma.visible:
		Ui.set_text(_dilemma, "%s  %s" % [Db.label("dilemmas", str((d as Dictionary)["dilemma"])), Ui.ticks(float((d as Dictionary)["ticks_left"]))])


## Whichever runs out first: would-be governors at the gate, if there is a chair for one, or what those in office want.
func _refresh_court() -> void:
	var l := Life.own()
	var text := ""
	var left := INF
	_plea_first = false
	var all: Array = l.get("governors", [])
	if not (l.get("candidates", []) as Array).is_empty() and all.size() < int(l["seats"]):
		left = float(l["candidates_ticks"])
		text = Say.t("Three would like to govern a town") + "  " + Ui.ticks(left)
	for g: Dictionary in all:
		if g["plea"] != null and float((g["plea"] as Dictionary)["ticks_left"]) < left:
			var p: Dictionary = g["plea"]
			left = float(p["ticks_left"])
			_plea_first = true
			text = Say.t("{name} asks: {plea}", {name = g["name"], plea = Db.label("pleas", str(p["plea"]))}) + "  " + Ui.ticks(left)
	_court.visible = not text.is_empty()
	if _court.visible:
		Ui.set_text(_court, text)


func _open_court() -> void:
	if _plea_first:
		_hud.open_realm("court")
	else:
		_hud.open_window(GovernorWin.new())


## Open requests as `[player, name, when]`, for a new interface over the same world.
func keepsake() -> Array[Array]:
	var out: Array[Array] = []
	for player: int in _requests:
		out.append([player] + (_asked[player] as Array))
	return out


func recall(requests: Array[Array]) -> void:
	for r in requests:
		_ask(int(r[0]), str(r[1]), int(r[2]))


func _on_request(player: int, name: String) -> void:
	if _ask(player, name, Time.get_ticks_msec()):
		Sound.play("notice_info")


## Puts up a request that came in at `at`. False if there are too many already.
func _ask(player: int, name: String, at: int) -> bool:
	if _requests.has(player):
		_close_request(player, _requests[player])
	elif _requests.size() >= MAX_REQUESTS:
		return false
	var text := Ui.para(Say.t("{name} would like to rule alongside you.", {name = name}), "")
	text.custom_minimum_size.x = 300
	text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var p := Ui.box("TipPanel")
	var answer := func(yes: bool) -> void:
		Game.answer_co_rule(player, yes)
		_close_request(player, p)
	var row := Ui.hbox(8, [Ui.button(Say.t("Welcome them"), "check", answer.bind(true)), Ui.button(Say.t("Not now"), "cross", answer.bind(false))])
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	p.add_child(Ui.vbox(8, [text, row]))
	p.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_requests[player] = p
	_asked[player] = [name, at]
	add_child(p)
	Ui.pop_in(p)
	var t := p.create_tween()
	t.tween_interval(maxf(0.1, REQUEST_SECS - (Time.get_ticks_msec() - at) / 1000.0))
	t.tween_callback(_close_request.bind(player, p))
	return true


func _close_request(player: int, panel: Control) -> void:
	if _requests.get(player) == panel:
		_requests.erase(player)
	panel.queue_free()
