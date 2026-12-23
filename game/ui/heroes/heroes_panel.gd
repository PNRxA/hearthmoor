class_name HeroesPanel
extends HudWin
## Our heroes, the relics they brought home, and where they could go next.

static var tab := "band"

var _tabs: Segments
var _pages: Dictionary = {}
var _none: Label


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Heroes"), Vector2(976, 640))


func build() -> void:
	_tabs = tabs([PackedStringArray(["band", Say.t("Heroes"), "heroes"]), PackedStringArray(["roads", Say.t("Expeditions"), "expedition"]),
		PackedStringArray(["relics", Say.t("Relics"), "relic"])], show_tab)
	body.add_child(_tabs)
	_none = Ui.para(Say.t("There are no heroes in this world. Scenarios and the guided first game do without them."))
	body.add_child(_none)
	_pages = {"band": BandPage.new(hud), "roads": RoadsPage.new(hud), "relics": RelicsPage.new(hud)}
	for id: String in _pages:
		var p: Control = _pages[id]
		p.size_flags_vertical = Control.SIZE_EXPAND_FILL
		body.add_child(p)
	Game.heroes_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	var t := Timer.new()
	t.wait_time = 0.5
	t.autostart = true
	t.timeout.connect(tick)
	add_child(t)
	show_tab(tab)


func show_tab(id: String) -> void:
	tab = id
	_tabs.select(id)
	refresh()


func refresh() -> void:
	var on := Heroes.on()
	_none.visible = not on
	for id: String in _pages:
		(_pages[id] as Control).visible = on and id == tab
	if on:
		_pages[tab].refresh()


## Clocks run on between two updates.
func tick() -> void:
	if Heroes.on():
		_pages[tab].tick()
