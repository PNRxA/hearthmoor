class_name TechPanel
extends HudWin
## The technology tree: ages from left to right, branches from top to bottom.

## Wide enough for larger letters too, see `TechNode.size_now`.
var COL := TechNode.size_now().x + 54.0
var ROW := TechNode.size_now().y + 2.0
const LEFT := 34.0
const HEAD := 28.0

var _nodes: Dictionary = {}
var _tree: Control
var _scroll: ScrollContainer
var _plan: HBoxContainer
var _plan_key := ""
var _hot := ""
var _lanes: Array[Dictionary] = []
var _drag := false


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Technologies"), Vector2(1262, 690))
	wide = true


func build() -> void:
	_tree = Control.new()
	_tree.mouse_filter = Control.MOUSE_FILTER_PASS
	_tree.draw.connect(_draw_tree)
	_place_nodes()
	_scroll = ScrollContainer.new()
	_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_scroll.add_child(_tree)
	_scroll.gui_input.connect(_pan)
	body.add_child(_scroll)
	body.add_theme_constant_override("separation", 2)
	_plan = Ui.hbox(6)
	_plan.custom_minimum_size.y = Ui.em(30.0)
	body.add_child(_plan)
	Game.own_updated.connect(refresh)
	Pad.changed.connect(func() -> void:
		_plan_key = ""
		refresh())
	refresh()
	_reveal.call_deferred()


func _place_nodes() -> void:
	var cells: Dictionary = {}
	for t: Dictionary in Db.list("techs"):
		var key := "%s/%s" % [t["branch"], t["age"]]
		if not cells.has(key):
			cells[key] = []
		(cells[key] as Array).append(t)
	var y := HEAD
	for b: Dictionary in Db.list("branches"):
		var rows := 1
		for a: Dictionary in Db.list("ages"):
			rows = maxi(rows, (cells.get("%s/%s" % [b["id"], a["id"]], []) as Array).size())
		_lanes.append({"id": b["id"], "y": y, "h": rows * ROW})
		for i in Db.list("ages").size():
			var list: Array = cells.get("%s/%s" % [b["id"], (Db.list("ages")[i] as Dictionary)["id"]], [])
			for j in list.size():
				var node := TechNode.new(list[j] as Dictionary)
				node.position = Vector2(LEFT + i * COL + 6.0, y + j * ROW + 1.0)
				node.pressed.connect(func() -> void: _choose(node.id, Input.is_key_pressed(KEY_SHIFT)))
				Pad.second(node, Say.t("Plan it"), _choose.bind(node.id, true))
				node.focus_entered.connect(_set_hot.bind(node.id))
				node.focus_exited.connect(_set_hot.bind(""))
				node.mouse_entered.connect(_set_hot.bind(node.id))
				node.mouse_exited.connect(_set_hot.bind(""))
				_tree.add_child(node)
				_nodes[node.id] = node
		y += rows * ROW + 4.0
	_tree.custom_minimum_size = Vector2(LEFT + COL * Db.list("ages").size() - 44.0, y)


func _set_hot(id: String) -> void:
	_hot = id
	_tree.queue_redraw()


func _draw_tree() -> void:
	var f := get_theme_default_font()
	var ages := Db.list("ages")
	var now := Db.age_index(str(ResearchWidget.age_progress()["age"]))
	for i in ages.size():
		var a: Dictionary = ages[i]
		var x := LEFT + i * COL
		if i <= now:
			_tree.draw_rect(Rect2(x - 4, 0, COL - 34, _tree.size.y - 6), Color("e6c285", 0.35))
		_tree.draw_texture_rect(Ui.icon("age/" + str(a["id"])), Rect2(x + 6, 3, 16, 16), false)
		_tree.draw_string(f, Vector2(x + 28, 17), str(a["name"]), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16), Ui.INK)
		if i > now:
			# translators: how many technologies an age needs, beside its name
			var need := Say.t("at {n}", {n = int(a["techs_needed"])})
			_tree.draw_string(f, Vector2(x + 6, 17), need, HORIZONTAL_ALIGNMENT_RIGHT, TechNode.size_now().x, Ui.font_px(16), Ui.INK_MUTED)
	for lane in _lanes:
		var y := float(lane["y"])
		_tree.draw_rect(Rect2(0, y, 26, float(lane["h"]) - 2.0), Color("dcc394"))
		_tree.draw_texture_rect(Ui.icon("branch/" + str(lane["id"])), Rect2(5, y + 6, 16, 16), false)
		_tree.draw_set_transform(Vector2(18, y + float(lane["h"]) - 8.0), -PI / 2)
		_tree.draw_string(f, Vector2.ZERO, Db.label("branches", str(lane["id"])), HORIZONTAL_ALIGNMENT_LEFT, -1, Ui.font_px(16), Ui.INK_MUTED)
		_tree.draw_set_transform(Vector2.ZERO)
	var hot := _ancestors(_hot)
	for pass_no in 2:
		for id: String in _nodes:
			for r: String in Db.tech(id)["requires"]:
				var lit := hot.has(id) and hot.has(r)
				if lit == (pass_no == 1):
					_edge(r, id, lit)


func _edge(from: String, to: String, lit: bool) -> void:
	var a: TechNode = _nodes[from]
	var b: TechNode = _nodes[to]
	var c := Color("c9a26c")
	if a.state == "known":
		c = Color("9c5b2f") if b.state == "known" else Color("cf8b32")
	if lit:
		c = Color("2f4077")
	var w := 4.0 if lit else 2.0
	var requires: Array = Db.tech(to)["requires"]
	var port := (requires.find(from) + 1.0) / (requires.size() + 1.0)
	var end := Vector2(b.position.x, roundf(b.position.y + TechNode.size_now().y * port))
	var points := PackedVector2Array()
	if is_equal_approx(a.position.x, b.position.x):
		var x := a.position.x + 24.0
		points = [Vector2(x, a.position.y + TechNode.size_now().y), Vector2(x, b.position.y)]
	else:
		var start := Vector2(a.position.x + TechNode.size_now().x, a.position.y + TechNode.size_now().y * 0.5)
		var lane := fposmod(roundf(a.position.y / ROW) * 7.0, 35.0)
		var x := b.position.x - 44.0 + lane
		points = [start, Vector2(x, start.y), Vector2(x, end.y), end]
	for i in points.size() - 1:
		var p := points[i].min(points[i + 1]) - Vector2(w, w) * 0.5
		var s := (points[i + 1] - points[i]).abs() + Vector2(w, w)
		_tree.draw_rect(Rect2(p.round(), s.round()), c)


## `id` and everything it builds on.
static func _ancestors(id: String) -> Dictionary:
	var out: Dictionary = {}
	var todo: Array[String] = [id]
	while not todo.is_empty():
		var t: String = todo.pop_back()
		if t.is_empty() or out.has(t):
			continue
		out[t] = true
		for r: String in Db.tech(t).get("requires", []):
			todo.append(r)
	return out


func refresh() -> void:
	var own := Db.own()
	var known: Array = own.get("known", [])
	var queue: Array = own.get("research_queue", [])
	var now := str(own.get("researching"))
	var changed := false
	for id: String in _nodes:
		var n: TechNode = _nodes[id]
		var was := n.state
		var s := "locked"
		if known.has(id):
			s = "known"
		elif id == now:
			s = "now"
		elif _age_reached(id) and (Db.tech(id)["requires"] as Array).all(func(r: Variant) -> bool: return known.has(r)):
			s = "open"
		n.set_state(s, queue.find(id) + 1, own)
		changed = changed or was != s
	if changed:
		_tree.queue_redraw()
	_refresh_plan(own, now, queue)


func _refresh_plan(own: Dictionary, now: String, queue: Array) -> void:
	var rate := float(own.get("knowledge_rate", 0.0))
	var key := "%s|%s|%d" % [now, queue, int(rate)]
	if key == _plan_key:
		return
	_plan_key = key
	clear(_plan)
	_plan.add_child(Ui.img(Ui.icon("knowledge"), 16))
	_plan.add_child(Ui.label(Say.t("{n} per minute", {n = Ui.signed(rate)})))
	_plan.add_child(VSeparator.new())
	if Db.tech(now).is_empty():
		_plan.add_child(Ui.label(Say.t("Pick something to study"), "Amber"))
	else:
		_plan.add_child(Ui.label(Say.t("Studying"), "Muted"))
		_plan.add_child(Ui.img(Ui.icon("tech/" + now), 16))
		_plan.add_child(Ui.label(Db.label("techs", now)))
	if not queue.is_empty():
		_plan.add_child(Ui.label("then", "Muted"))
	for q: String in queue:
		var b := Ui.button(Db.label("techs", q) if queue.size() < 5 else "", "tech/" + q, func() -> void:
			Game.command("queue_research", {"techs": plan(without(queue, q), own.get("known", []) as Array, now)}), "SmallButton")
		Ui.tip(b, Db.label("techs", q) + "\n" + Say.t("<<Click|Press>> to take it off the plan, with all that builds on it."))
		_plan.add_child(b)
	_plan.add_child(Ui.spacer())
	if Ui.screen().x >= 1000.0:
		var how := Rich.new()
		how.add_theme_color_override("default_color", Color("97684a"))
		how.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		how.set_rich(Ui.keyed(Say.t("<<Shift + click|{nav_second}>> plans ahead")))
		_plan.add_child(how)


## Studies a technology next, or adds it to the end of the plan.
func _choose(id: String, later := false) -> void:
	var own := Db.own()
	var known: Array = own.get("known", [])
	var now := str(own.get("researching"))
	if known.has(id) or id == now:
		return
	var path := _path(id, known)
	var queue: Array = own.get("research_queue", [])
	var busy := not Db.tech(now).is_empty()
	if later and busy:
		var wanted := without(queue, id) if queue.has(id) else queue + [id]
		Game.command("queue_research", {"techs": plan(wanted, known, now)})
		return
	# Technologies of a later age can be planned but not studied yet.
	var first := ""
	for t in path:
		if _age_reached(t) and (Db.tech(t)["requires"] as Array).all(func(r: Variant) -> bool: return known.has(r)):
			first = t
			break
	if not first.is_empty() and first != now:
		Game.command("research", {"tech": first})
		now = first
	elif not _age_reached(id):
		hud.toast(Say.t("Planned. It has to wait for this age: {age}", {age = Db.label("ages", str(Db.tech(id)["age"]))}), false)
	elif path.size() > 1:
		hud.toast(Say.t("Planned. First comes: {tech}", {tech = Db.label("techs", path[path.size() - 2])}), false)
	Game.command("queue_research", {"techs": plan([id] + queue, known, now)})


## A queue the server accepts: everything in `wanted`, each after whatever it still needs. `now` is being studied.
static func plan(wanted: Array, known: Array, now: String) -> Array[String]:
	var out: Array[String] = []
	for id: String in wanted:
		for t in _path(id, known):
			if t != now and not out.has(t):
				out.append(t)
	return out


## The queue less `id` and all that builds on it.
static func without(queue: Array, id: String) -> Array:
	return queue.filter(func(t: String) -> bool: return not _ancestors(t).has(id))


static func _age_reached(id: String) -> bool:
	return Db.age_index(str(Db.tech(id)["age"])) <= Db.age_index(str(ResearchWidget.age_progress()["age"]))


## What is still missing for `id`, in an order that works.
static func _path(id: String, known: Array) -> Array[String]:
	var out: Array[String] = []
	if known.has(id):
		return out
	for r: String in Db.tech(id)["requires"]:
		for t in _path(r, known):
			if not out.has(t):
				out.append(t)
	out.append(id)
	return out


func _pan(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var b := event as InputEventMouseButton
		if b.button_index == MOUSE_BUTTON_LEFT or b.button_index == MOUSE_BUTTON_MIDDLE:
			_drag = b.pressed
	elif event is InputEventMouseMotion and _drag:
		var d := (event as InputEventMouseMotion).relative
		_scroll.scroll_horizontal -= int(d.x)
		_scroll.scroll_vertical -= int(d.y)


func _reveal() -> void:
	var now := Db.age_index(str(ResearchWidget.age_progress()["age"]))
	_scroll.scroll_horizontal = int(maxf(0.0, LEFT + now * COL - 200.0))
