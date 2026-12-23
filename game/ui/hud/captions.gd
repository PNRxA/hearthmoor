class_name Captions
extends VBoxContainer
## Says what can be heard, and from where, for players who cannot hear it. Off unless asked for.

const LIFE := 4.5
const MOST := 4

## What matters. Sounds that come from a place on the map are captioned even if they are missing here.
const TEXTS := {
	"notice_danger": "Alarm", "notice_warning": "A warning bell", "raiders": "War drums. Raiders!", "sword_hit": "Blades clash", "arrow_shot": "Arrows fly",
	"catapult": "A catapult looses", "cannon": "Cannon fire", "ship_cannon": "Cannon fire at sea", "boulder_hit": "A boulder lands", "unit_death": "Somebody falls",
	"building_destroyed": "A building comes down", "fire": "Flames crackle", "pirate_horn": "A pirate horn", "ship_sink": "A ship goes down",
	"harbour_bell": "A harbour bell", "ship_launch": "A ship is launched", "thunder": "Thunder", "dilemma": "A messenger knocks", "festival": "Music and dancing",
	"build_complete": "A building is finished", "train_complete": "A new squad reports", "research_complete": "The scholars cheer", "town_founded": "A town is founded",
	"governor_arrives": "Somebody new at court", "deed": "A fanfare", "victory": "A great fanfare", "age_up": "Music for a new age", "wonder": "Music for a wonder",
	"defeat": "Sad music", "peace": "Music for peace", "epic": "A gong", "join": "Somebody arrives", "leave": "Somebody leaves", "ping": "Somebody points at the map",
	"chat": "A message", "omen": "The bell of the fire watch", "flood_rush": "Rushing water", "wild_wind": "A howling wind", "locust_hum": "A great humming",
	"hero_joins": "Somebody knocks", "road_start": "A horn at the gate", "road_scene": "A page is turned", "relic_found": "Something old rings",
	"road_home": "Donkey bells, coming home",
	"wolf_howl": "Wolves howl", "earth_rumble": "The ground rumbles",
}
## Heard all the time, and nothing to worry about.
const QUIET: Array[String] = ["hammer", "chop", "seagulls", "coins", "torch", "house_upgrade", "arrow_hit", "oars", "ship_move"]

var _hud: Hud
## Rows by what they say, so that a battle takes one line.
var _rows: Dictionary = {}


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	alignment = BoxContainer.ALIGNMENT_END
	add_theme_constant_override("separation", 2)
	accessibility_live = AccessibilityServer.LIVE_POLITE
	Sound.heard.connect(_on_heard)


func _on_heard(id: String, at: Vector2) -> void:
	if not Settings.on("captions") or id in QUIET:
		return
	var placed := at.is_finite()
	if not TEXTS.has(id) and (not placed or id.begins_with("ui_")):
		return
	var text := str(TEXTS.get(id, id.replace("_", " ").capitalize()))
	var where := _where(at) if placed else ""
	# May have faded and be gone by now, which only a value without a type may be.
	var known: Variant = _rows.get(text)
	var row: Label = known if is_instance_valid(known) and not (known as Label).is_queued_for_deletion() else null
	if row == null:
		row = Ui.label("", "Shadowed")
		row.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_rows[text] = row
		add_child(row)
		if get_child_count() > MOST:
			get_child(0).queue_free()
	row.text = "[%s%s]" % [text, where]
	if row.has_meta("fade"):
		(row.get_meta("fade") as Tween).kill()
	var t := row.create_tween()
	t.tween_interval(LIFE)
	t.tween_callback(row.queue_free)
	row.set_meta("fade", t)


## Where a sound comes from, seen from the middle of the view.
func _where(at: Vector2) -> String:
	var cam: Rect2 = _hud.view.camera_rect()
	if cam.has_point(at):
		return ""
	var way := at - cam.get_center()
	const NAMES: Array[String] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"]
	return ", to the " + NAMES[posmod(roundi(way.angle() / (PI / 4.0)), 8)]
