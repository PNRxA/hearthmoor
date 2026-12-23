class_name Folk
extends RefCounted
## Small builders shared by everything about the people of a town.

static var _heads: Dictionary = {}

# translate "what somebody is to another"
const TIES := {"partner": "Married to: {name}", "parent": "Child of: {name}", "child": "Parent of: {name}", "sibling": "Grew up with: {name}", "housemate": "Shares a roof with: {name}"}

# translate "a relative, before their age"
const KIN := {"partner": "Partner", "parent": "Parent", "child": "Child", "sibling": "Sibling", "housemate": "Housemate"}


static func own() -> Dictionary:
	return Game.folk()


## A framed face. `n` is the `face` of anybody in `Game.folk()` and its siblings.
static func portrait(n: int, px := 96.0) -> Control:
	return Life.portrait(100 + n, px)


## Only the head, for small pictures: one art pixel is one pixel.
static func head(n: int) -> Texture2D:
	var all := Ui.sprite("ui", "portrait/folk_%d" % n) as AtlasTexture
	if all == null:
		return null
	if not _heads.has(n):
		var t := AtlasTexture.new()
		t.atlas = all.atlas
		t.region = Rect2(all.region.position + Vector2(16, 10), Vector2(64, 64))
		_heads[n] = t
	return _heads[n]


## A face to click on. `person` needs `id`, `name`, `face` and `age`.
static func face(hud: Hud, person: Dictionary, tip: String) -> Button:
	var b := Ui.button("", "", func() -> void: show(hud, int(person["id"])), "SlotButton")
	b.icon = head(int(person["face"]))
	b.expand_icon = true
	b.custom_minimum_size = Vector2(38, 38)
	for state: String in ["normal", "hover", "pressed"]:
		b.add_theme_stylebox_override(state, ThemeBuilder._pad(Ui.panel("slot" if state == "normal" else "slot_hover"), 3, 3, 3, 3))
	b.accessibility_name = Say.many([person["name"], int(person["age"])])
	b.set_meta("nav_id", "person %d" % int(person["id"]))
	Ui.tip(b, tip)
	return b


## Brings up the card of somebody, and closes whatever window was in front of it.
static func show(hud: Hud, id: int) -> void:
	hud.close_panels()
	hud.view.select_person(id)


static func fame_line(list: Array) -> String:
	var parts: Array[String] = []
	for f: String in list:
		parts.append("[i fame/%s] %s" % [f, Ui.colored(Db.label("fame", f), Ui.GOLD)])
	return "\n".join(parts)


## What the titles of somebody are about, and what they do for the realm. Only the first few in a realm do anything.
static func fame_tips(who: Dictionary) -> String:
	var helps: Array = who.get("helps", who["fame"])
	return "\n---\n".join((who["fame"] as Array).map(func(f: String) -> String: return fame_tip(f, f in helps)))


static func fame_tip(id: String, helps := true) -> String:
	var f := Db.entry("fame", id)
	var t := "%s\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED)]
	for e: String in f["effects"]:
		t += "\n" + Ui.colored(e, Ui.GOOD if helps else Ui.MUTED)
	if not helps:
		t += "\n" + Ui.colored(Say.t("Not at the moment. The six who became known first help the realm, and the others wait their turn."), Ui.MUTED)
	return t


## Flies to somebody from the list of a realm: where they walk, march or live right now.
static func fly_to(hud: Hud, n: Dictionary) -> void:
	var at: Vector2 = hud.view.person_spot(int(n["id"]))
	var unit: Dictionary = {} if n.get("unit") == null else Game.unit(int(n["unit"]))
	if at.x >= 0.0:
		hud.view.focus_tile(Vector2i(at))
	elif not unit.is_empty():
		hud.view.focus_tile(Vector2i(unit["pos"] as Vector2))
	elif (n["at"] as Vector2i).x >= 0:
		hud.view.focus_tile(n["at"] as Vector2i)


static func bond_line(b: Dictionary) -> String:
	var both: Array = b["families"]
	var who := {one = both[0], other = both[1], cause = b["cause"]}
	return "[i feud] " + Say.t("The families {one} and {other} are not speaking. The reason: {cause}", who) if bool(b["feud"]) else "[i friends] " + Say.t("The families {one} and {other} are close. The reason: {cause}", who)


## "43 years old".
static func aged(years: int) -> String:
	return Say.n(years, "{n} year old", "{n} years old") if years > 0 else Say.t("Not a year old")
