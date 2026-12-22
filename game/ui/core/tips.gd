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
	for e: Variant in list:
		var s := str(e)
		# Upkeep is the one modifier where less is better.
		var good := s.begins_with("+") != s.ends_with("upkeep")
		parts.append(Ui.colored(s, Ui.GOOD if good else Ui.BAD))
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
			facts.append("Uses %s per minute" % amounts(ins, per))
		facts.append("Makes %s per minute" % amounts(r["outputs"] as Dictionary, per))
	if float(b.get("knowledge", 0.0)) > 0.0:
		facts.append("[i knowledge] +%s knowledge per minute" % Ui.trim(float(b["knowledge"])))
	if float(b.get("culture", 0.0)) > 0.0:
		facts.append("[i culture] +%s culture per minute" % Ui.trim(float(b["culture"])))
	if float(b.get("storage", 0.0)) > 0.0:
		facts.append("[i storage] +%s storage for everything" % Ui.num(float(b["storage"])))
	var services: Array = b.get("services", [])
	if not services.is_empty():
		var names: Array[String] = []
		for s: String in services:
			names.append("[i service/%s] %s" % [s, Db.label("services", s)])
		var radius := float(b.get("radius", 0.0))
		facts.append("Offers %s%s" % ["  ".join(names), "" if radius > 500.0 else " within %d tiles" % int(radius)])
	var trains: Array = b.get("trains", [])
	if not trains.is_empty():
		var units: Array[String] = []
		for u: String in trains:
			units.append("[i unit/%s] %s" % [u, Db.label("units", u)])
		facts.append("Trains " + "  ".join(units))
	if not str(b.get("site", "")).is_empty():
		facts.append(Ui.colored(str(b["site"]), Ui.INFO))
	var needs: Array[String] = []
	if int(b.get("workers", 0)) > 0:
		needs.append("[i workers] %d workers" % int(b["workers"]))
	if float(b.get("upkeep", 0.0)) > 0.0:
		needs.append("[i resource/gold] %s upkeep per minute" % Ui.trim(float(b["upkeep"])))
	if int(b.get("limit", 0)) > 0:
		needs.append("One in the whole world" if str(b["category"]) == "wonder" else "At most %d" % int(b["limit"]))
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
		t += "\nStrong against " + "  ".join(names)
	if int(u.get("hold", 0)) > 0:
		t += "\n[i embark] Room for %d squads" % int(u["hold"])
	if with_cost:
		t += "\n---\n%s   [i population] %d   [i time] %s" % [cost_line(u["cost"] as Dictionary), int(u["pop"]), Ui.clock(float(u["train_secs"]))]
		if float(u["upkeep"]) > 0.0:
			t += "\n[i resource/gold] %s upkeep per minute" % Ui.trim(float(u["upkeep"]))
		var tech := str(u.get("tech"))
		if not Db.tech(tech).is_empty() and not (Db.own().get("known", []) as Array).has(tech):
			t += "\n" + Ui.colored("Requires " + Db.label("techs", tech), Ui.BAD)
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
		t += "\n---\nUnlocks " + "  ".join(parts)
	if not known.has(id):
		var missing: Array[String] = []
		for r: String in d["requires"]:
			if not known.has(r):
				missing.append(Db.label("techs", r))
		if not missing.is_empty():
			t += "\n---\n" + Ui.colored("Requires " + ", ".join(missing), Ui.BAD)
		if not TechPanel._age_reached(id):
			t += "\n---\n" + Ui.colored("Waits for the %s" % Db.label("ages", str(d["age"])), Ui.AMBER)
		var rate := float(own.get("knowledge_rate", 0.0))
		t += "\n---\n[i knowledge] %d knowledge" % int(d["cost"])
		if rate > 0.0 and float(d["cost"]) / rate < 60.0 and TechPanel._age_reached(id):
			t += "   [i time] about %s" % Ui.about(float(d["cost"]) / rate * 60.0)
	else:
		t += "\n---\n" + Ui.colored("Known", Ui.GOOD)
	return t


static func resource(id: String) -> String:
	var d := Db.entry("resources", id)
	var own := Db.own()
	var stock := float((own.get("stock", {}) as Dictionary).get(id, 0.0))
	var rate := float((own.get("rates", {}) as Dictionary).get(id, 0.0))
	var cap := float(own.get("storage", 0.0))
	var t := "%s\n%s\n---\n" % [d.get("name", id), Ui.colored(str(d.get("desc", "")), Ui.MUTED)]
	t += "%s%s in store   %s per minute" % [Ui.num(stock), "" if id == "gold" else " / " + Ui.num(cap), Ui.delta(rate)]
	if id != "gold" and stock >= cap - 0.5:
		t += "\n" + Ui.colored("Stores are full. Build a Storehouse or sell some.", Ui.AMBER)
	elif rate < -0.04 and stock > 0.0:
		t += "\n" + Ui.colored("Runs out in %s" % Ui.clock(stock / -rate * 60.0), Ui.BAD)
	elif rate > 0.04 and id != "gold":
		t += "\nFull in %s" % Ui.clock((cap - stock) / rate * 60.0)
	if id == "gold":
		t += "\nUpkeep costs %s per minute" % Ui.trim(float(own.get("upkeep", 0.0)))
	var parts: Array[String] = []
	var makers := Db.workshops(id, "outputs")
	var users := Db.workshops(id, "inputs")
	if id == "gold":
		makers.push_front("Taxes")
	if not makers.is_empty():
		parts.append("From " + Ui.colored(", ".join(makers), Ui.GOOD))
	if id == "food":
		users.push_front("Citizens")
	if not users.is_empty():
		parts.append("Used by " + Ui.colored(", ".join(users), Ui.INFO))
	if not parts.is_empty():
		t += "\n---\n" + "\n".join(parts)
	return t


static func house_needs(tier: int) -> String:
	var next := Db.house_tier(tier + 1)
	var needs: Array[String] = []
	for s: String in next.get("needs", []):
		needs.append("[i service/%s] %s" % [s, Db.label("services", s)])
	return "%s\nHolds %d people and pays %s gold each per minute.\n---\nNeeds %s\n%s" % [
		next["name"], int(next["capacity"]), Ui.trim(float(next["tax"])), "  ".join(needs), cost_line(next["upgrade_cost"] as Dictionary)]
