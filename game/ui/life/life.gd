class_name Life
extends RefCounted
## Small builders shared by everything about governors, towns and deeds.


static func own() -> Dictionary:
	return Db.own().get("life", {})


static func town(id: int) -> Dictionary:
	for t: Dictionary in own().get("towns", []):
		if int(t["town"]) == id:
			return t
	return {}


static func town_name(id: int) -> String:
	var n: Variant = Game.building(id).get("name")
	# translators: stands where the name of a town would
	return str(n) if n != null else Say.t("a town")


static func governor_of(town_id: int) -> Dictionary:
	for g: Dictionary in own().get("governors", []):
		if g["town"] != null and int(g["town"]) == town_id:
			return g
	return {}


static func portrait(face: int, px := 96.0) -> Control:
	var pic := TextureRect.new()
	# From 100 on it is one of our own people.
	pic.texture = Ui.sprite("ui", "portrait/folk_%d" % (face - 100) if face >= 100 else "portrait/governor_%d" % face)
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_SCALE
	pic.custom_minimum_size = Vector2(px, px)
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var frame := Ui.box("PageInsetPanel", pic)
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return frame


## Effects as coloured lines, what anyone would want first and in green. `light` is for parchment and cards.
static func effects(list: Array, light := true) -> String:
	var good: Array[String] = []
	var bad: Array[String] = []
	for e: Dictionary in list:
		var s := str(e["text"])
		if bool(e["good"]):
			good.append(Ui.colored(s, Ui.INK_GOOD if light else Ui.GOOD))
		else:
			bad.append(Ui.colored(s, Ui.INK_BAD if light else Ui.BAD))
	return "\n".join(good + bad)


## What something does, told apart by where it is felt.
static func reach(of: Dictionary, light := true) -> String:
	var both: Array = (of["local"] as Array) + (of["realm"] as Array)
	return effects(both, light)


static func reach_tip(of: Dictionary) -> String:
	var t := ""
	if not (of["local"] as Array).is_empty():
		t += "\n---\n" + Say.t("In this town") + "\n" + effects(of["local"] as Array, false)
	if not (of["realm"] as Array).is_empty():
		t += "\n---\n" + Say.t("For the people who live there") + "\n" + effects(of["realm"] as Array, false)
	return t


## Filled and empty studs, such as ranks and levels.
static func studs(have: int, all: int) -> Control:
	var c := Control.new()
	c.custom_minimum_size = Vector2(all * 12 - 2, 10)
	c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	c.draw.connect(func() -> void:
		for i in all:
			c.draw_rect(Rect2(i * 12, 0, 10, 10), Ui.INK)
			c.draw_rect(Rect2(i * 12 + 2, 2, 6, 6), Ui.AMBER if i < have else Color("c2ad98"))
			if i < have:
				c.draw_rect(Rect2(i * 12 + 2, 2, 6, 2), Ui.GOLD))
	return c


static func hall(level: int) -> Dictionary:
	var halls := Db.list("halls")
	return halls[level - 1] if level >= 1 and level <= halls.size() else {}


static func work_name(id: String, town_id: int) -> String:
	if id == "hall":
		return str(hall(int(town(town_id).get("hall", 1)) + 1).get("name", Say.t("A better hall")))
	return Db.label("projects", id)


## Shown to the player in place of an order that cannot be given yet. Empty if there is nothing against it.
static func hall_refusal(next: Dictionary) -> String:
	if next.is_empty():
		return Say.t("As grand as halls get")
	var age := Db.age_index(str(next["age"]))
	if (Db.own()["policies"] as Array).size() <= age:
		return Say.t("Needs: {what}", {what = Db.label("ages", str(next["age"]))})
	return ""


## Something at court or in a hall that waits for its ruler.
static func waiting() -> bool:
	var l := own()
	var all: Array = l.get("governors", [])
	if not (l.get("candidates", []) as Array).is_empty() and all.size() < int(l["seats"]):
		return true
	return all.any(func(g: Dictionary) -> bool: return g["plea"] != null)
