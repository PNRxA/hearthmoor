class_name CaptainRow
extends HFlowContainer
## Who leads a squad, or who could.

var _hud: Hud
var _unit := -1
var _key := ""


func _init(hud: Hud) -> void:
	_hud = hud
	add_theme_constant_override("h_separation", 4)
	add_theme_constant_override("v_separation", 4)
	visible = false


## `unit` is -1 where nobody could lead.
func show_unit(unit: int) -> void:
	_unit = unit
	var by := Heroes.leader_of(unit) if unit >= 0 else {}
	var free := Heroes.at_home().filter(func(h: Dictionary) -> bool: return not Heroes.hurt(h))
	visible = unit >= 0 and (not by.is_empty() or not free.is_empty())
	var key := str([unit, by.get("id"), free.map(func(h: Dictionary) -> int: return int(h["id"]))])
	if not visible or key == _key:
		return
	_key = key
	HudWin.clear(self)
	if not by.is_empty():
		add_child(Ui.img(Ui.icon("captain_star"), 16))
		var name := Ui.label(Say.t("Led by: {hero}", {hero = by["name"]}))
		name.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		add_child(name)
		var home := Ui.button(Say.c("a squad from its hero", "Take over"), "home", func() -> void: Game.command("lead_squad", {"hero": int(by["id"]), "unit": null}), "SmallButton")
		Ui.tip(home, Say.t("Take over\n{hero} goes home, and the squad goes on without a hero.", {hero = by["name"]}))
		add_child(home)
		return
	var ask := Ui.label(Say.t("A hero to lead them"), "Muted")
	ask.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	add_child(ask)
	for h: Dictionary in free:
		var b := Ui.button("", "", func() -> void: Game.command("lead_squad", {"hero": int(h["id"]), "unit": _unit}), "SmallButton")
		b.icon = Folk.head(int(h["face"]))
		b.add_theme_constant_override("icon_max_width", 24)
		b.set_meta("nav_id", "lead %d" % int(h["id"]))
		Ui.tip(b, Say.t("{hero} leads them\nThey fight a little better, and the hero learns from every fight. Only on your own land.", {hero = h["name"]}))
		add_child(b)
