class_name Navigator
extends Node
## Moves the focus through windows without a mouse. It finds everything that can be pressed by itself, goes to whatever lies in
## the direction of the push, scrolls it into sight, and picks the focus up again when a window rebuilds what had it.
##
## Real Godot focus is used, so that screen readers follow. Controls only become focusable while they are visited: with a mouse,
## a click still takes the keyboard from nobody.
##
## A window is any control in the group `nav_scope`; the topmost visible one counts. It may have the methods
## - `pad_action(action: String, pressed: bool) -> bool`: true if it dealt with the button itself,
## - `first_focus() -> Control`: where to begin.
## Controls may have `nav_step(way: Vector2) -> bool`, to do something with a push themselves, like a slider.

const SCOPE := "nav_scope"
## Controls in this group can be reached from every window, like the adviser of the guided game.
const EXTRA := "nav_extra"
## Milliseconds between a press and what it opens, at most, and how long a window that nobody asked for ignores presses.
const SURPRISE := 600
## Whoever keeps pressing has not looked up yet: each press that is ignored adds this much, up to a limit.
const HASTE := 400
const PATIENCE := 2500
## Meta of a window that opened by itself, however busy the player was. `Navigator.unasked(window)` sets it.
const UNASKED := "nav_unasked"

## What has the focus, or null.
var current: Control
## Stops at everything that has something to say, not only at what can be pressed.
var inspecting := false
## The HUD itself is being walked through, without a window.
var in_hud := false
var frame: FocusFrame
var _scope: Control
var _mode_was := Control.FOCUS_NONE
var _sig: Array = []
var _center := Vector2.ZERO
## What it was in, from the inside out.
var _around: Array = []
var _down: Control
var _scrolled := Vector2.ZERO
var _asked := -1
var _found: Control
## The window has been given a place to begin.
var _began := false
## The tabs that were just turned, and when.
var _turned: Segments
var _deaf_until := 0
var _deaf_most := 0
var _turned_at := 0


func _ready() -> void:
	frame = FocusFrame.new()
	Ui.layer_root(110, self).add_child(frame)


# --- Where we are -------------------------------------------------------------

## The window that the buttons belong to, or null when they belong to the map. Looked up once a frame.
func scope() -> Control:
	var now := Engine.get_process_frames()
	if _asked == now and (_found == null or is_instance_valid(_found) and _found.is_visible_in_tree()):
		return _found
	_asked = now
	_found = null
	var best := -1000
	for n in get_tree().get_nodes_in_group(SCOPE):
		var c := n as Control
		if c == null or not c.is_visible_in_tree() or c.is_queued_for_deletion() or c.has_meta("nav_off"):
			continue
		var layer := _layer(c)
		if layer > best or layer == best and c.is_greater_than(_found):
			best = layer
			_found = c
	if _found == null and Pad.map != null:
		_found = Pad.map.hud_scope() if in_hud else null
	return _found


## Something opened or closed in this very frame.
func look_again() -> void:
	_asked = -1


## Marks a window that opens without anybody having asked for it. Whatever is pressed just then was meant for something else.
static func unasked(window: Control) -> void:
	window.set_meta(UNASKED, true)


static func _layer(c: Control) -> int:
	var l := c.get_canvas_layer_node()
	return l.layer if l != null else 0


static func pressable(c: Control) -> bool:
	if c is BaseButton or c is LineEdit or c.has_meta("press") or c.has_meta("second") or c.has_method("nav_step"):
		return true
	return c is Slider and (c as Slider).editable


## Everything the focus can go to, in reading order of the tree.
func stops(from: Control = null) -> Array[Control]:
	var root := from if from != null else scope()
	var out: Array[Control] = []
	if root == null:
		return out
	_collect(root, out, root)
	if not root.has_meta("nav_own"):
		for n in get_tree().get_nodes_in_group(EXTRA):
			var c := n as Control
			if c != null and c.is_visible_in_tree() and not root.is_ancestor_of(c):
				_collect(c, out, c)
	return out


func _collect(c: Control, out: Array[Control], root: Control) -> void:
	if not c.visible or c.is_queued_for_deletion() or c.has_meta("nav_off"):
		return
	# A window on top of its own parent is not part of it.
	if c != root and c.is_in_group(SCOPE):
		return
	if c != root and c.size.x > 0.0 and c.size.y > 0.0 and (pressable(c) or inspecting and c.has_meta("tip")):
		out.append(c)
	for n in c.get_children():
		if n is Control:
			_collect(n as Control, out, root)


## Where a control is on the screen, in interface units.
static func rect_of(c: Control) -> Rect2:
	return c.get_global_rect()


static func scroller_of(c: Node) -> ScrollContainer:
	var p := c.get_parent()
	while p is Control:
		if p is ScrollContainer:
			return p
		p = p.get_parent()
	return null


# --- Keeping it ----------------------------------------------------------------

func _process(_delta: float) -> void:
	if not is_instance_valid(current):
		current = null
	keep()


## Makes sure that something has the focus while it should. Cheap when nothing changed.
func keep() -> void:
	if not Pad.focusing():
		if current != null or _scope != null:
			_drop()
		_scope = null
		return
	var s := scope()
	if s != _scope:
		if is_instance_valid(_scope) and is_instance_valid(current):
			_scope.set_meta("nav_last", current)
			_scope.set_meta("nav_sig", _sig)
		_scope = s
		# A window that opens by itself must not be answered by a press that was meant for the map.
		var at := Time.get_ticks_msec()
		var by_itself := s != null and (s.has_meta(UNASKED) or at - Pad.pressed_at > SURPRISE)
		_deaf_until = at + SURPRISE if by_itself else 0
		_deaf_most = at + PATIENCE
		if s != null and s.has_meta(UNASKED):
			s.remove_meta(UNASKED)
		_leave()
		# What it was about is behind something else now.
		Ui.hide_tip()
		_began = false
		frame.jump()
	if s == null or s.has_meta("nav_own"):
		return
	# Somebody asked for text: a field that opens in place of a name, or the chat.
	var owner_now := get_viewport().gui_get_focus_owner()
	if owner_now is LineEdit and owner_now != current:
		_take(owner_now as Control)
		return
	# Somebody writes a long text, which hands the focus back itself.
	if owner_now is TextEdit and s.is_ancestor_of(owner_now):
		return
	if _turned != null and Engine.get_process_frames() > _turned_at + 1:
		_enter_page(s)
	if not _began:
		_begin(s)
	elif not _holds(current, s):
		_recover(s)
	else:
		_center = rect_of(current).get_center()
		if owner_now != current:
			current.focus_mode = Control.FOCUS_ALL
			current.grab_focus()


## `what` may have been freed meanwhile, which is why it has no type.
func _holds(what: Variant, s: Control) -> bool:
	if not is_instance_valid(what):
		return false
	var c: Control = what
	if c.is_queued_for_deletion() or not c.is_visible_in_tree():
		return false
	if s.is_ancestor_of(c):
		return pressable(c) or inspecting and c.has_meta("tip")
	return get_tree().get_nodes_in_group(EXTRA).any(func(n: Node) -> bool: return n == c or n.is_ancestor_of(c))


## Where a window begins: where we left it, where it says, at its main button, or at the first thing below the tabs.
func _begin(s: Control) -> void:
	_leave()
	var last: Variant = s.get_meta("nav_last") if s.has_meta("nav_last") else null
	if _holds(last, s):
		focus(last as Control)
		return
	var all := stops(s)
	if s.has_meta("nav_sig"):
		_sig = s.get_meta("nav_sig")
		var twin := _twin(all)
		if twin != null:
			focus(twin)
			return
	var first: Control = s.call("first_focus") if s.has_method("first_focus") else null
	if first != null and all.has(first):
		focus(first)
		return
	for c in all:
		if c is Button and (c as Button).theme_type_variation == "PrimaryButton" and not (c as Button).disabled:
			focus(c)
			return
	for c in all:
		if not c.has_meta("nav_late") and not (c is Button and (c as Button).theme_type_variation == "TabButton") and _in_sight(c):
			focus(c)
			return
	if not all.is_empty():
		focus(all[0])


## What had the focus is gone. Its double takes over, or else its nearest neighbour. Lists reach
## under other things with what is scrolled away, which only looks near.
func _recover(s: Control) -> void:
	var all := stops(s)
	_leave()
	if all.is_empty():
		return
	var twin := _twin(all)
	if twin != null:
		focus(twin, true)
		return
	# It stays on the card where it was, if that is still there.
	for box: Variant in _around:
		if is_instance_valid(box) and (box as Control).is_visible_in_tree():
			var beside := all.filter(func(c: Control) -> bool: return (box as Control).is_ancestor_of(c))
			if not beside.is_empty():
				all.assign(beside)
				break
	var best: Control = null
	var least := INF
	for c in all:
		var d := rect_of(c).get_center().distance_to(_center) + (400.0 if c.has_meta("nav_late") or not _in_sight(c) else 0.0)
		if d < least:
			least = d
			best = c
	focus(best, true)


func _twin(all: Array[Control]) -> Control:
	var best: Control = null
	var least := INF
	for c in all:
		if _signature(c) == _sig:
			var d := rect_of(c).get_center().distance_to(_center)
			if d < least:
				least = d
				best = c
	return best


static func _signature(c: Control) -> Array:
	if c.has_meta("nav_id"):
		return [c.get_meta("nav_id")]
	var b := c as Button
	# A number on a button may count down while we look at it.
	return [c.get_class(), b.text.rstrip("0123456789:. %") if b != null else "", b.icon if b != null else null, c.theme_type_variation]


# --- Moving it -----------------------------------------------------------------

## Goes to a control. `quiet` when nobody asked for it.
func focus(c: Control, quiet := false) -> void:
	if c == null:
		return
	if c != current:
		_leave()
		current = c
		_mode_was = c.focus_mode
	c.focus_mode = Control.FOCUS_ALL
	_show(c)
	c.grab_focus()
	_began = true
	_sig = _signature(c)
	_around.clear()
	var outside := c.get_parent()
	while outside is Control:
		_around.append(outside)
		outside = outside.get_parent()
	_center = rect_of(c).get_center()
	if not quiet:
		Sound.play("ui_hover")
	if Pad.tips and c.has_meta("tip"):
		Ui.show_tip(c)
	else:
		Ui.hide_tip()


## Takes over a text field that somebody else gave the focus to.
func _take(c: Control) -> void:
	_leave()
	_began = true
	current = c
	_mode_was = c.focus_mode
	_sig = _signature(c)
	_center = rect_of(c).get_center()
	Ui.hide_tip()
	if Pad.on and c.has_meta("type_now"):
		_type(c as LineEdit)


## Back from writing a long text to the box that it is in.
func leave_text(from: TextEdit) -> void:
	from.release_focus()
	var all := stops()
	var c: Control = from
	while c != null and not all.has(c):
		c = c.get_parent() as Control
	if c != null:
		focus(c, true)


func _leave() -> void:
	if is_instance_valid(current):
		_let_go()
		if current.has_focus() and _mode_was != Control.FOCUS_ALL:
			current.release_focus()
		current.focus_mode = _mode_was
	current = null


## The mouse or the keyboard is back.
func _drop() -> void:
	var typing := is_instance_valid(current) and current is LineEdit
	if typing:
		current = null
	_leave()
	in_hud = false
	Ui.hide_tip()


func _in_sight(c: Control) -> bool:
	var s := scroller_of(c)
	return s == null or rect_of(s).grow(2.0).encloses(rect_of(c).intersection(rect_of(s))) and rect_of(s).intersection(rect_of(c)).get_area() > 0.4 * rect_of(c).get_area()


## Scrolls every list around a control until it is in sight, with a little of what comes next.
func _show(c: Control) -> void:
	var s := scroller_of(c)
	while s != null:
		var r := rect_of(c)
		var box := rect_of(s)
		var room := Vector2(minf(24.0, maxf(0.0, (box.size.x - r.size.x) * 0.5)), minf(24.0, maxf(0.0, (box.size.y - r.size.y) * 0.5)))
		var by := Vector2.ZERO
		for axis in 2:
			if r.position[axis] < box.position[axis] + room[axis]:
				by[axis] = r.position[axis] - box.position[axis] - room[axis]
			elif r.end[axis] > box.end[axis] - room[axis]:
				by[axis] = r.end[axis] - box.end[axis] + room[axis]
		if s.horizontal_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED:
			s.scroll_horizontal += int(by.x)
		if s.vertical_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED:
			s.scroll_vertical += int(by.y)
		s = scroller_of(s)


## A push in one of four directions.
func move(way: Vector2, again := false) -> void:
	keep()
	var s := scope()
	if s == null:
		return
	if s.has_method("pad_action") and bool(s.call("pad_action", _name_of(way), true)):
		return
	if s.has_meta("nav_own"):
		return
	if current == null:
		_begin(s)
		return
	if current is Slider and way.x != 0.0:
		var r := current as Slider
		r.value += r.step * way.x * (2.0 if again and r.max_value - r.min_value > r.step * 30.0 else 1.0)
		return
	if current.has_method("nav_step") and bool(current.call("nav_step", way)):
		return
	var to := next(current, way, stops(s))
	if to != null:
		focus(to)
	else:
		_nudge_list(way)


static func _name_of(way: Vector2) -> String:
	return "nav_up" if way.y < 0.0 else ("nav_down" if way.y > 0.0 else ("nav_left" if way.x < 0.0 else "nav_right"))


## Nothing more in that direction: at least show what is written there.
func _nudge_list(way: Vector2) -> void:
	var list := _list()
	if list != null:
		list.scroll_vertical += int(way.y * 60.0)
		if list.horizontal_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED:
			list.scroll_horizontal += int(way.x * 60.0)


## The best neighbour of `from`: near, and in line with it. Whatever another list has scrolled out of sight does not count.
static func next(from: Control, way: Vector2, all: Array[Control]) -> Control:
	# A card may hold buttons of its own. Down and right go into it, up and left come out again.
	var inward := way.x > 0.0 or way.y > 0.0
	var card: Control = null
	for c in all:
		if inward and c != from and from.is_ancestor_of(c):
			return c
		if not inward and c.is_ancestor_of(from):
			card = c
	if card != null:
		var beside := _nearest(from, way, all.filter(func(c: Control) -> bool: return card.is_ancestor_of(c)))
		return beside if beside != null else card
	return _nearest(from, way, all)


static func _nearest(from: Control, way: Vector2, all: Array[Control]) -> Control:
	var a := rect_of(from)
	var home := scroller_of(from)
	# Where it is for things outside its list: at the edge, until the list has scrolled to it.
	var edge := a
	if home != null:
		# A thing larger than its list is left from the part one can see.
		var seen := a.intersection(rect_of(home))
		if seen.has_area():
			a = seen
			edge = seen
		else:
			var box := rect_of(home)
			edge = Rect2(a.get_center().clamp(box.position, box.end), Vector2.ONE)
	var axis := 0 if way.x != 0.0 else 1
	var side := 1 - axis
	var sgn := way[axis]
	var best: Control = null
	var least := INF
	for c in all:
		if c == from or from.is_ancestor_of(c) or c.is_ancestor_of(from):
			continue
		var b := rect_of(c)
		var list := scroller_of(c)
		if list != null and list != home and not list.is_ancestor_of(from):
			var box := rect_of(list)
			var seen := b.intersection(box)
			if seen.get_area() < 0.3 * b.get_area():
				# Out of sight in another list, which is entered at its edge if nothing in it can be seen.
				if _any_in_sight(list, all):
					continue
				var at := b.get_center().clamp(box.position, box.end)
				b = Rect2(at, Vector2.ONE)
			else:
				b = seen
		var here := a if list == home else edge
		var ahead := (b.get_center()[axis] - here.get_center()[axis]) * sgn
		var near := (b.position[axis] - here.end[axis]) if sgn > 0.0 else (here.position[axis] - b.end[axis])
		if ahead <= 1.0 or near < -minf(here.size[axis], b.size[axis]) * 0.6:
			continue
		var gap := maxf(0.0, maxf(b.position[side] - here.end[side], here.position[side] - b.end[side]))
		var off := absf(b.get_center()[side] - here.get_center()[side])
		# Sideways one stays in the row. Up and down, a step to the side matters less.
		var cost := maxf(0.0, near) + gap * (6.0 if axis == 0 else 2.2) + off * 0.12
		if gap > 0.0:
			cost += 40.0 if axis == 0 else 12.0
		if list != home:
			# Buttons with "nav_after" wait until the list above them has been walked to its end, wherever in it the next one stands.
			cost += 100000.0 if home != null and c.has_meta("nav_after") and way.y > 0.0 else 14.0
		if cost < least:
			least = cost
			best = c
	return best


static func _any_in_sight(list: ScrollContainer, all: Array[Control]) -> bool:
	var box := rect_of(list)
	for c in all:
		if list.is_ancestor_of(c) and rect_of(c).intersection(box).get_area() >= 0.3 * rect_of(c).get_area():
			return true
	return false


## To the next or previous stop in reading order, as Tab does.
func step(by: int) -> void:
	keep()
	var all := stops()
	if not all.is_empty():
		focus(all[posmod(all.find(current) + by, all.size())])


# --- Buttons --------------------------------------------------------------------

func act(action: String, pressed: bool) -> void:
	keep()
	var s := scope()
	if s == null:
		return
	match action:
		"nav_accept":
			var at := Time.get_ticks_msec()
			if pressed and at < _deaf_until:
				_deaf_until = mini(maxi(_deaf_until, at + HASTE), _deaf_most)
				return
			if pressed:
				_press()
			else:
				_let_go()
		"nav_second":
			if pressed and is_instance_valid(current) and current.has_meta("second"):
				Sound.play("ui_click")
				((current.get_meta("second") as Array)[1] as Callable).call()
		"back" when pressed:
			_back(s)
		"nav_prev_tab", "nav_next_tab":
			if pressed:
				_turn_tab(s, -1 if action == "nav_prev_tab" else 1)
		"nav_prev_window", "nav_next_window":
			if pressed:
				_page(-1 if action == "nav_prev_window" else 1)
		"nav_tips" when pressed:
			Pad.tips = not Pad.tips
			if Pad.tips and is_instance_valid(current) and current.has_meta("tip"):
				Ui.show_tip(current)
			else:
				Ui.hide_tip()
		"nav_inspect" when pressed:
			inspecting = not inspecting
			Pad.tips = Pad.tips or inspecting
			Sound.play("ui_tab")


func _press() -> void:
	if not is_instance_valid(current):
		return
	if current is BaseButton and (current as BaseButton).disabled:
		Sound.play("ui_error")
		Pad.rumble(0.3)
	elif current.has_meta("press"):
		# Before anything else: some buttons only listen to the mouse themselves.
		Sound.play("ui_click")
		(current.get_meta("press") as Callable).call()
	elif current is OptionButton:
		PickList.open(current as OptionButton)
		look_again()
	elif current is BaseButton:
		_down = current
		_accept(true)
	elif current is LineEdit:
		_type(current as LineEdit)


## The release belongs to the button that was pressed, even if the focus has moved on.
func _let_go() -> void:
	if _down == null:
		return
	var b := _down
	_down = null
	if is_instance_valid(b) and b.is_inside_tree() and b.has_focus():
		_accept(false)


func _accept(pressed: bool) -> void:
	var e := InputEventAction.new()
	e.action = "ui_accept"
	e.pressed = pressed
	get_viewport().push_input(e)
	look_again()


func _type(line: LineEdit) -> void:
	if not Pad.on:
		line.edit()
	elif line.editable:
		OnScreenKeyboard.open(line)
		look_again()


func _back(s: Control) -> void:
	if in_hud and Pad.map != null and s == Pad.map.hud_scope():
		in_hud = false
		look_again()
		Sound.play("ui_close")
	elif Pad.map != null and Pad.map.has_window(s):
		Pad.map.back()
		look_again()
	elif s is Win:
		# This very window, whatever else is open behind it. Some want an answer and cannot be closed.
		if (s as Win).closable:
			(s as Win).close()
			look_again()
	else:
		var e := InputEventAction.new()
		e.action = "back"
		e.pressed = true
		get_viewport().push_input(e)
		look_again()


## The row of tabs of a window: the first one in sight.
static func tabs_of(s: Node) -> Segments:
	for n in s.get_children():
		if n is Control and not (n as Control).visible:
			continue
		if n is Segments and (n as Segments).is_tabs():
			return n
		var deeper := tabs_of(n)
		if deeper != null:
			return deeper
	return null


func _turn_tab(s: Control, by: int) -> void:
	var t := tabs_of(s)
	if t == null:
		return
	t.step(by)
	look_again()
	focus(t.button(t.selected), true)
	# A new page takes a moment to find its shape.
	_turned = t
	_turned_at = Engine.get_process_frames()


## Below the tabs, where a page begins that was just turned to.
func _enter_page(s: Control) -> void:
	var t := _turned
	_turned = null
	if not is_instance_valid(t) or current != t.button(t.selected):
		return
	for c in stops(s):
		if not c.has_meta("nav_late") and rect_of(c).position.y > rect_of(t).end.y - 8.0 and _in_sight(c):
			focus(c, true)
			return


## Turns to the neighbouring window of the game, or a page of a long list.
func _page(by: int) -> void:
	if Pad.map != null and Pad.map.turn_window(by):
		look_again()
		return
	var list := _list()
	if list != null:
		list.scroll_vertical += int(by * list.size.y * 0.8)


## The list that scrolling is about: the one around the focus, or the largest there is.
func _list() -> ScrollContainer:
	if is_instance_valid(current):
		var s := scroller_of(current)
		if s != null and _scrolls(s):
			return s
	var root := scope()
	var best: ScrollContainer = null
	if root != null:
		for n: ScrollContainer in root.find_children("*", "ScrollContainer", true, false):
			if n.is_visible_in_tree() and _scrolls(n) and (best == null or n.size.y * n.size.x > best.size.x * best.size.y):
				best = n
	return best


static func _scrolls(s: ScrollContainer) -> bool:
	return s.get_v_scroll_bar().visible or s.get_h_scroll_bar().visible


func can_scroll() -> bool:
	return _list() != null


## The right stick. Remembers what is less than a pixel.
func scroll(by: Vector2) -> void:
	if by == Vector2.ZERO:
		return
	var list := _list()
	if list == null:
		return
	_scrolled += by * 1100.0
	var whole := Vector2i(_scrolled)
	_scrolled -= Vector2(whole)
	list.scroll_vertical += whole.y
	if list.horizontal_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED:
		list.scroll_horizontal += whole.x
