class_name Creed
extends RefCounted
## Small builders shared by everything about faiths.


static func own() -> Dictionary:
	return Db.own().get("faith", {})


static func color(faith: String) -> Color:
	return Db.entry("faiths", faith).get("color" if Settings.text("palette") == "usual" else "safe_color", Ui.DIM)


## What is known about a faith that has been founded, or nothing.
static func of(faith: String) -> Dictionary:
	for c: Dictionary in own().get("creeds", []):
		if str(c["faith"]) == faith:
			return c
	return {}


## Nothing but a click is in the way of founding a faith.
static func can_found() -> bool:
	var f := own()
	return not f.is_empty() and str(f["refusal"]).is_empty() and Game.can_afford({"gold": float(f["fee"])})


## What a tenet does, as coloured lines.
static func does(tenet: Dictionary, light := true) -> String:
	var lines := Life.effects(tenet["effects"] as Array, light)
	var rule := str(tenet["rule"])
	if rule.is_empty():
		return lines
	return rule if lines.is_empty() else lines + "\n" + rule


static func tenet_tip(tenet: Dictionary) -> String:
	return "%s\n%s\n---\n%s" % [tenet["name"], Ui.colored(str(tenet["desc"]), Ui.MUTED), does(tenet, false)]


## Everything about a faith: what they say, what they ask, and how far it has come.
static func tip(hud: Hud, faith: String) -> String:
	var f := Db.entry("faiths", faith)
	var t := "%s\n%s\n%s" % [f["name"], Ui.colored(str(f["desc"]), Ui.MUTED), Say.quote(str(f["saying"]))]
	var c := of(faith)
	if c.is_empty():
		return t
	for id: String in c["tenets"]:
		var tenet := Db.entry("tenets", id)
		t += "\n---\n[i tenet/%s] %s\n%s" % [id, tenet["name"], does(tenet, false)]
	t += "\n---\n" + (Say.t("Founded by: {realm}", {realm = Ui.plain(who(hud, c["founder"]))}) if str(c["cradle"]).is_empty() else Say.t("Founded by: {realm} ({town})", {realm = Ui.plain(who(hud, c["founder"])), town = Ui.plain(str(c["cradle"]))}))
	if c["keeper"] != null and int(c["keeper"]) != int(c["founder"]):
		t += "\n" + Say.t("Holds that place now, and gets the letters: {realm}", {realm = Ui.plain(who(hud, c["keeper"]))})
	return t


static func who(hud: Hud, civ: Variant) -> String:
	return str(hud.civ(int(civ)).get("name", "somebody")) if civ != null else "nobody"
