class_name SelectionPanel
extends PanelContainer
## Whatever is selected: a building, one or many units, or a piece of land.

const WIDTH := 336.0

var _hud: Hud
var _building: BuildingCard
var _units: UnitCard
var _tile: TileCard
var _person: PersonCard
var _timer: Timer
var _sel: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	_building = BuildingCard.new(_hud)
	_units = UnitCard.new(_hud)
	_tile = TileCard.new(_hud)
	_person = PersonCard.new(_hud)
	for c: Control in [_building, _units, _tile, _person]:
		c.visible = false
		add_child(c)
	visible = false
	_hud.view.selection_changed.connect(_on_selection)
	_timer = Timer.new()
	_timer.wait_time = 0.2
	_timer.timeout.connect(refresh)
	add_child(_timer)
	Game.own_updated.connect(refresh)


func _on_selection(sel: Dictionary) -> void:
	_sel = sel
	var type := str(sel.get("type", "none"))
	var was := visible
	visible = type != "none"
	_building.visible = type == "building"
	_units.visible = type == "units"
	_tile.visible = type == "tile"
	_person.visible = type == "person"
	if not visible:
		_timer.stop()
		Ui.hide_tip()
		_hud.layout.call_deferred()
		return
	var ids: PackedInt32Array = sel.get("ids", PackedInt32Array())
	match type:
		"building":
			_building.show_buildings(ids)
		"units":
			_units.show_units(ids)
			if _units.mine():
				Sound.play("select_unit")
		"tile":
			_tile.show_tile(sel)
		"person":
			_person.show_person(ids[0])
			Sound.play("ui_click")
	_timer.start()
	if not was:
		modulate.a = 0.0
		create_tween().tween_property(self, "modulate:a", 1.0, 0.12)
	_hud.layout.call_deferred()


func refresh() -> void:
	if not visible:
		return
	if _building.visible:
		_building.refresh()
	elif _units.visible:
		_units.refresh()
	elif _person.visible:
		_person.refresh()


## Units of ours are selected.
func has_units() -> bool:
	return visible and _units.visible and _units.mine()


func selected() -> PackedInt32Array:
	return _sel.get("ids", PackedInt32Array()) if visible else PackedInt32Array()


func has_selection() -> bool:
	return visible
