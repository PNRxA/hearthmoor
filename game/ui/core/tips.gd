class_name Tips
## Tooltip texts. First line is the heading; see `Rich` for the markup.


static func cost_line(cost: Dictionary) -> String:
	var parts: Array[String] = []
	for r: String in cost:
		var need := float(cost[r])
		var text := Ui.num(need)
		if not Game.can_afford({r: need}):
			text = Ui.colored(text, Ui.BAD)
		parts.append("[i resource/%s] %s" % [r, text])
	return "   ".join(parts)


static func amounts(a: Dictionary, per_minute := 0.0) -> String:
	var parts: Array[String] = []
	for r: String in a:
		parts.append("[i resource/%s] %s %s" % [r, Ui.trim(float(a[r]) * (per_minute if per_minute > 0.0 else 1.0)), Db.label("resources", r)])
	return "  ".join(parts)


static func effects(list: Array) -> String:
	var parts: Array[String] = []
	for e: Dictionary in list:
		parts.append(Ui.colored(str(e["text"]), Ui.GOOD if bool(e["good"]) else Ui.BAD))
	return "\n".join(parts)


static func factors(list: Array) -> String:
	var parts: Array[String] = []
	for f: Array in list:
		parts.append("%s  %s" % [Ui.delta(float(f[1])), Ui.plain(str(f[0]))])
	return "\n".join(parts)


static func building(id: String, with_state := true) -> String:
	var b := Db.building(id)
	if b.is_empty():
		return id.capitalize()
	var t := "%s\n%s" % [b["name"], Ui.colored(str(b["desc"]), Ui.MUTED)]
	var facts: Array[String] = []
	var recipe: Variant = b.get("recipe")
	if recipe is Dictionary:
		var r: Dictionary = recipe
		var per := 60.0 / maxf(1.0, float(r["secs"]))
		var ins: Dictionary = r["inputs"]
		if not ins.is_empty():
			facts.append(Say.t("Uses per minute: {goods}", {goods = amounts(ins, per)}))
		facts.append(Say.t("Makes per minute: {goods}", {goods = amounts(r["outputs"] as Dictionary, per)}))
	if float(b.get("knowledge", 0.0)) > 0.0:
		facts.append("[i knowledge] " + Say.t("{n} knowledge per minute", {n = "+" + Ui.trim(float(b["knowledge"]))}))
	if float(b.get("culture", 0.0)) > 0.0:
		facts.append("[i culture] " + Say.t("{n} culture per minute", {n = "+" + Ui.trim(float(b["culture"]))}))
	if float(b.get("storage", 0.0)) > 0.0:
		facts.append("[i storage] " + Say.t("{n} storage for everything", {n = "+" + Ui.num(float(b["storage"]))}))
	var services: Array = b.get("services", [])
	if not services.is_empty():
		var names: Array[String] = []
		for s: String in services:
			names.append("[i service/%s] %s" % [s, Db.label("services", s)])
		var radius := float(b.get("radius", 0.0))
		facts.append(Say.t("Offers: {services}", {services = "  ".join(names)}) + ("" if radius > 500.0 else "  (%s)" % Say.n(int(radius), "within {n} tile", "within {n} tiles")))
	var trains: Array = b.get("trains", [])
	if not trains.is_empty():
		var units: Array[String] = []
		for u: String in trains:
			units.append("[i unit/%s] %s" % [u, Db.label("units", u)])
		facts.append(Say.t("Trains: {units}", {units = "  ".join(units)}))
	if not str(b.get("site", "")).is_empty():
		facts.append(Ui.colored(str(b["site"]), Ui.INFO))
	var needs: Array[String] = []
	if int(b.get("workers", 0)) > 0:
		needs.append("[i workers] " + Say.n(int(b["workers"]), "{n} worker", "{n} workers"))
	if float(b.get("upkeep", 0.0)) > 0.0:
		needs.append("[i resource/gold] " + Say.t("{n} upkeep per minute", {n = Ui.trim(float(b["upkeep"]))}))
	if int(b.get("limit", 0)) > 0:
		needs.append(Say.t("One in the whole world") if str(b["category"]) == "wonder" else Say.t("At most {limit}", {limit = int(b["limit"])}))
	if not facts.is_empty():
		t += "\n---\n" + "\n".join(facts)
	if not needs.is_empty():
		t += "\n---\n" + "   ".join(needs)
	if with_state:
		if not (b["cost"] as Dictionary).is_empty():
			t += "\n---\n" + cost_line(b["cost"] as Dictionary)
		var why: String = Game.building_locked_reason(id)
		if not why.is_empty():
			t += "\n" + Ui.colored(why, Ui.BAD)
	return t


static func unit(id: String, with_cost := true) -> String:
	var u := Db.unit(id)
	if u.is_empty():
		return id.capitalize()
	var t := "%s\n%s\n---\n" % [u["name"], Ui.colored(str(u["desc"]), Ui.MUTED)]
	t += "[i health] %d   [i attack] %d   [i armor] %d   [i speed] %s" % [
		int(u["hp"]), int(u["attack"]), int(u["armor"]), Ui.trim(float(u["speed"]))]
	if float(u.get("range", 0.0)) > 2.0:
		t += "   [i range] %s" % Ui.trim(float(u["range"]))
	var strong: Array = u.get("strong_against", [])
	if not strong.is_empty():
		var names: Array[String] = []
		for c: String in strong:
			names.append("[i class/%s] %s" % [c, Db.label("unit_classes", c)])
		t += "\n" + Say.t("Strong against: {classes}", {classes = "  ".join(names)})
	if int(u.get("hold", 0)) > 0:
		t += "\n[i embark] " + Say.n(int(u["hold"]), "Room for {n} squad", "Room for {n} squads")
	if with_cost:
		t += "\n---\n%s   [i population] %d   [i time] %s" % [cost_line(u["cost"] as Dictionary), int(u["pop"]), Ui.clock(float(u["train_secs"]))]
		if float(u["upkeep"]) > 0.0:
			t += "\n[i resource/gold] " + Say.t("{n} upkeep per minute", {n = Ui.trim(float(u["upkeep"]))})
		var tech := str(u.get("tech"))
		if not Db.tech(tech).is_empty() and not (Db.own().get("known", []) as Array).has(tech):
			t += "\n" + Ui.colored(Say.t("Needs: {what}", {what = Db.label("techs", tech)}), Ui.BAD)
	return t


static func tech(id: String) -> String:
	var d := Db.tech(id)
	if d.is_empty():
		return id.capitalize()
	var own := Db.own()
	var known: Array = own.get("known", [])
	var t := "%s\n%s" % [d["name"], Ui.colored(str(d["desc"]), Ui.MUTED)]
	var eff: Array = d["effects"]
	if not eff.is_empty():
		t += "\n---\n" + effects(eff)
	var unlocks := Db.unlocked_by(id)
	if not unlocks.is_empty():
		var parts: Array[String] = []
		for u in unlocks:
			parts.append("[i %s] %s" % [u[0], u[1]])
		t += "\n---\n" + Say.t("Unlocks: {things}", {things = "  ".join(parts)})
	if not known.has(id):
		var missing: Array[String] = []
		for r: String in d["requires"]:
			if not known.has(r):
				missing.append(Db.label("techs", r))
		if not missing.is_empty():
			t += "\n---\n" + Ui.colored(Say.t("Needs: {what}", {what = Say.many(PackedStringArray(missing))}), Ui.BAD)
		if not TechPanel._age_reached(id):
			t += "\n---\n" + Ui.colored(Say.t("Waits for this age: {age}", {age = Db.label("ages", str(d["age"]))}), Ui.AMBER)
		var rate := float(own.get("knowledge_rate", 0.0))
		t += "\n---\n[i knowledge] " + Say.t("{n} knowledge", {n = int(d["cost"])})
		if rate > 0.0 and float(d["cost"]) / rate < 60.0 and TechPanel._age_reached(id):
			# translators: how long research takes
			t += "   [i time] " + Say.t("about {time}", {time = Ui.about(float(d["cost"]) / rate * 60.0)})
	else:
		# translators: a technology that has been discovered
		t += "\n---\n" + Ui.colored(Say.t("Known"), Ui.GOOD)
	return t


static func resource(id: String) -> String:
	var d := Db.entry("resources", id)
	var own := Db.own()
	var stock := float((own.get("stock", {}) as Dictionary).get(id, 0.0))
	var rate := float((own.get("rates", {}) as Dictionary).get(id, 0.0))
	var cap := float(own.get("storage", 0.0))
	var t := "%s\n%s\n---\n" % [d.get("name", id), Ui.colored(str(d.get("desc", "")), Ui.MUTED)]
	t += Say.t("In store: {n}", {n = Ui.num(stock) + ("" if id == "gold" else " / " + Ui.num(cap))}) + "   " + Say.t("{n} per minute", {n = Ui.delta(rate)})
	if id != "gold" and stock >= cap - 0.5:
		t += "\n" + Ui.colored(Say.t("Stores are full. Build a Storehouse or sell some."), Ui.AMBER)
	elif rate < -0.04 and stock > 0.0:
		t += "\n" + Ui.colored(Say.t("Runs out in {time}", {time = Ui.clock(stock / -rate * 60.0)}), Ui.BAD)
	elif rate > 0.04 and id != "gold":
		t += "\n" + Say.t("Full in {time}", {time = Ui.clock((cap - stock) / rate * 60.0)})
	if id == "gold":
		t += "\n" + Say.t("Upkeep costs {n} per minute", {n = Ui.trim(float(own.get("upkeep", 0.0)))})
	var parts: Array[String] = []
	var makers := Db.workshops(id, "outputs")
	var users := Db.workshops(id, "inputs")
	if id == "gold":
		makers.push_front(Say.t("Taxes"))
	if not makers.is_empty():
		parts.append(Say.t("Comes from: {buildings}", {buildings = Ui.colored(Say.many(PackedStringArray(makers)), Ui.GOOD)}))
	if id == "food":
		users.push_front(Say.t("Citizens"))
	if not users.is_empty():
		parts.append(Say.t("Used by: {buildings}", {buildings = Ui.colored(Say.many(PackedStringArray(users)), Ui.INFO)}))
	if not parts.is_empty():
		t += "\n---\n" + "\n".join(parts)
	return t


static func house_needs(tier: int) -> String:
	var next := Db.house_tier(tier + 1)
	var needs: Array[String] = []
	for s: String in next.get("needs", []):
		needs.append("[i service/%s] %s" % [s, Db.label("services", s)])
	return "%s\n%s\n---\n%s\n%s" % [next["name"], Say.t("Beds: {beds}. Everybody pays {tax} gold per minute.", {beds = int(next["capacity"]), tax = Ui.trim(float(next["tax"]))}),
		Say.t("Needs: {what}", {what = "  ".join(needs)}), cost_line(next["upgrade_cost"] as Dictionary)]
