class_name HeroesDesk
extends Node
## Watches our heroes during a game: a button at the top for whatever waits for an answer, the page of a scene when the ruler has
## a moment, and a sound for what has just happened.

var _hud: Hud
var _button: Button
## What the button opens.
var _open := Callable()
var _known := false
var _trips: Dictionary = {}
var _relics := 0
var _heroes := 0
var _asker := ""
var _scene: SceneWin


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	_button = Ui.button("", "expedition", func() -> void: _open.call())
	_button.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_button.visible = false
	_button.set_meta("nav_id", "road")
	_hud._popups.add_child(_button)
	Game.heroes_updated.connect(refresh)
	Game.world_updated.connect(_clock)
	refresh()


func refresh() -> void:
	if not Heroes.on():
		_button.visible = false
		return
	var o := Heroes.own()
	_listen(o)
	_hud._set_badge("heroes", Heroes.waiting())
	_clock()


## Sounds and the page of a new scene. What was there when we came in is not news.
func _listen(o: Dictionary) -> void:
	var seen: Dictionary = {}
	var ask := -1
	for t: Dictionary in o["trips"]:
		var id := int(t["id"])
		seen[id] = [str(t["stage"]), int(t["step"])]
		if not _known:
			continue
		var before: Array = _trips.get(id, ["", -1])
		if str(t["stage"]) != str(before[0]):
			if str(t["stage"]) == "walking":
				Sound.play("road_start")
			elif Heroes.must_decide(t):
				Sound.play("road_scene")
				ask = id
	if _known and _trips.keys().any(func(id: int) -> bool: return not seen.has(id)):
		Sound.play("road_home")
	_trips = seen
	var relics := (o["relics"] as Array).size()
	if _known and relics > _relics:
		Sound.play("relic_found")
	_relics = relics
	var heroes := (o["heroes"] as Array).size()
	var asker := str((o["asking"] as Dictionary)["name"]) if o["asking"] != null else ""
	if _known and (heroes > _heroes or not asker.is_empty() and asker != _asker):
		Sound.play("hero_joins")
	_heroes = heroes
	_asker = asker
	_known = true
	if ask >= 0 and _hud.idle():
		open_scene(ask)


func open_scene(trip: int) -> void:
	if _hud._must_answer() or _scene != null:
		return
	_hud._build.open("")
	_scene = SceneWin.new(trip)
	var told := _scene.told
	_scene.closed.connect(func() -> void:
		_after.call_deferred(told.call())
		_scene = null)
	_hud.open_window(_scene)
	_clock()


## Whoever has read how it went goes on with what came up meanwhile. Whoever has put a question aside has not asked for another.
func _after(told: bool) -> void:
	var t := Heroes.deciding()
	var free := _hud.idle() or _hud._windows.size() == 1 and _hud._windows[0] is HeroesPanel
	if told and not t.is_empty() and free:
		open_scene(int(t["id"]))
	_clock()


## The button names whatever runs out first in order of weight: a decision, friends who are leaving, somebody at the door.
func _clock() -> void:
	if not Heroes.on():
		return
	var o := Heroes.own()
	var text := ""
	var icon := "expedition"
	var until := 0
	var t := Heroes.deciding()
	if not t.is_empty() and _scene == null:
		text = Say.t("{quest}: what do they do?", {quest = Db.label("quests", str(t["quest"]))})
		until = int(t["until"])
		_open = open_scene.bind(int(t["id"]))
	elif not (o["invites"] as Array).is_empty() and not Heroes.at_home().is_empty():
		var i: Dictionary = (o["invites"] as Array)[0]
		text = Say.t("Friends are leaving for: {quest}", {quest = Db.label("quests", str(i["quest"]))})
		until = int(i["until"])
		_open = func() -> void: _hud.open_heroes("roads")
	elif o["asking"] != null:
		var a: Dictionary = o["asking"]
		text = Say.t("{name} would like to be a hero", {name = a["name"]})
		icon = "heroes"
		until = int(a["until"])
		_open = func() -> void: _hud.open_heroes("band")
	_button.visible = not text.is_empty()
	if _button.visible:
		_button.icon = Ui.icon(icon)
		Ui.set_text(_button, "%s  %s" % [text, Heroes.left(until)])
