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


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_theme_constant_override("separation", 6)
	_dilemma = Ui.button("", "dilemma", func() -> void: _hud.open_dilemma())
	_dilemma.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_dilemma.visible = false
	Ui.tip(_dilemma, "A decision is waiting\nIf you do not choose in time, your council will.")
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
		text = "Three would like to govern a town  %s" % Ui.ticks(left)
	for g: Dictionary in all:
		if g["plea"] != null and float((g["plea"] as Dictionary)["ticks_left"]) < left:
			var p: Dictionary = g["plea"]
			left = float(p["ticks_left"])
			_plea_first = true
			text = "%s asks for %s  %s" % [g["name"], Db.label("pleas", str(p["plea"])).to_lower(), Ui.ticks(left)]
	_court.visible = not text.is_empty()
	if _court.visible:
		Ui.set_text(_court, text)


func _open_court() -> void:
	if _plea_first:
		_hud.open_realm("court")
	else:
		_hud.open_window(GovernorWin.new())


func _on_request(player: int, name: String) -> void:
	if _requests.has(player):
		_close_request(player, _requests[player])
	elif _requests.size() >= MAX_REQUESTS:
		return
	Sound.play("notice_info")
	var text := Ui.para("%s would like to rule alongside you." % name, "")
	text.custom_minimum_size.x = 300
	text.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var p := Ui.box("TipPanel")
	var answer := func(yes: bool) -> void:
		Game.answer_co_rule(player, yes)
		_close_request(player, p)
	var row := Ui.hbox(8, [Ui.button("Welcome them", "check", answer.bind(true)), Ui.button("Not now", "cross", answer.bind(false))])
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	p.add_child(Ui.vbox(8, [text, row]))
	p.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_requests[player] = p
	add_child(p)
	Ui.pop_in(p)
	var t := p.create_tween()
	t.tween_interval(REQUEST_SECS)
	t.tween_callback(_close_request.bind(player, p))


func _close_request(player: int, panel: Control) -> void:
	if _requests.get(player) == panel:
		_requests.erase(player)
	panel.queue_free()
