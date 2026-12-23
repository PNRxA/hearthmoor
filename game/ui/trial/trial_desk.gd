class_name TrialDesk
extends Node
## Watches the scenario during a game: keeps the strip up to date, announces the end, and brings the adviser along to the
## guided first game. Does nothing in an ordinary world.

var _hud: Hud
var _strip: TrialStrip
var _guide: Guide
var _seen := false
var _playing := false
## The game is over and its result has yet to be shown.
var _pending := false


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	Game.own_updated.connect(refresh)
	refresh()


func refresh() -> void:
	var t := Trials.now()
	if t.is_empty():
		return
	if bool(Trials.def(str(t["scenario"]))["lesson"]):
		# Guests of somebody's first game look after themselves.
		if _guide == null and Game.is_hosting() and not Guide.finished():
			_guide = Guide.new(_hud)
			_hud.add_child(_guide)
		return
	if _strip == null:
		_strip = TrialStrip.new(_hud)
		_hud._left.add_child(_strip)
		_hud._left.move_child(_strip, 1)
		_strip.minimum_size_changed.connect(func() -> void: _hud.layout.call_deferred())
		_strip.visibility_changed.connect(func() -> void: _hud.layout.call_deferred())
		_hud.layout.call_deferred()
	_strip.refresh(t)
	_strip.visible = not bool(t["over"])
	if _seen:
		return
	if not bool(t["over"]):
		if not _playing:
			_playing = true
			Trials.play(t)
	else:
		_seen = true
		if Trials.played(t) and not Trials.counted(t):
			_finish(t)


## Whether a result will be shown shortly now that our realm has fallen, which then has the last word.
func ends_with_us() -> bool:
	return _pending or _playing and not _seen


## What the strip takes from the column it stands in.
func height() -> float:
	return _strip.get_combined_minimum_size().y + 6.0 if _strip != null and _strip.visible else 0.0


func _finish(t: Dictionary) -> void:
	_pending = true
	var before := Trials.best(str(t["scenario"]))
	var record := Trials.record(t)
	# Whatever happened last is worth a look, and nothing covers a question.
	await get_tree().create_timer(2.0).timeout
	while _hud._must_answer():
		await get_tree().create_timer(1.0).timeout
	_hud._close_all()
	_hud._build.open("")
	_hud.view.cancel_mode()
	_pending = false
	var w := ResultWin.new(_hud, t, record, before)
	Navigator.unasked(w)
	_hud.open_window(w)
