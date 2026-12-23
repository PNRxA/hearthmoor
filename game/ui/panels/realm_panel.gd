class_name RealmPanel
extends HudWin
## People, economy, laws, towns, governors and beliefs of this realm.

var _tabs: Segments
var _page: VBoxContainer
var _update := Callable()
var _tick := 0
var _first := "people"


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Realm"), Vector2(976, 640))


func build() -> void:
	var me := hud.civ(Game.my_civ())
	if not me.is_empty():
		set_title(str(me["name"]))
	var entries: Array[PackedStringArray] = [PackedStringArray(["people", Say.t("People"), "population"]), PackedStringArray(["economy", Say.t("Economy"), "wealth"]),
		PackedStringArray(["folk", Say.t("Townsfolk"), "folk"]), PackedStringArray(["laws", Say.t("Laws"), "policy"]), PackedStringArray(["towns", Say.t("Towns"), "town"]),
		PackedStringArray(["court", Say.t("Court"), "governor"]), PackedStringArray(["faith", Say.t("Faith"), "faith"])]
	if Wild.awake():
		entries.append(PackedStringArray(["wild", Say.t("Wild"), "wild"]))
	_tabs = tabs(entries, show_tab)
	body.add_child(_tabs)
	# Large letters on a small screen leave room for the pictures only.
	if _tabs.get_combined_minimum_size().x > area().size.x - 80.0:
		for e in entries:
			var b := _tabs.button(e[0])
			b.text = ""
			b.accessibility_name = e[1]
			Ui.tip(b, e[1])
	_page = Ui.vbox(8)
	_page.size_flags_vertical = Control.SIZE_EXPAND_FILL
	# Lists scroll by themselves. All of it does where large letters leave no room even for what stands above them.
	body.add_child(Ui.scroll(_page))
	Game.own_updated.connect(refresh)
	show_tab(_first)


## Opens at one of the tabs, or turns to it when already open.
func show_tab(id: String) -> void:
	_first = id
	if _tabs == null:
		return
	_tabs.select(id)
	_open(id)


func _open(id: String) -> void:
	clear(_page)
	match id:
		"people":
			_people()
		"economy":
			_economy()
		"laws":
			_laws()
		"folk":
			var folk := FolkPage.new(hud)
			_page.add_child(folk)
			_update = folk.refresh
		"wild":
			var wild := WildPage.new(hud)
			_page.add_child(wild)
			_update = wild.refresh
		"towns", "court", "faith":
			var page: Control = TownsPage.new(hud) if id == "towns" else (CourtPage.new(hud) if id == "court" else FaithPage.new(hud))
			_page.add_child(page)
			_update = page.refresh
	refresh()


func refresh() -> void:
	if not Db.own().is_empty() and _update.is_valid():
		_update.call()


# --- People ---------------------------------------------------------------------

func _people() -> void:
	var cols := Ui.hbox(12)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var mood := _gauge(Say.t("Happiness"), Say.t("Happy people work harder and draw newcomers."))
	var health := _gauge(Say.t("Health"), Say.t("Healthy towns grow faster and shrug off sickness."))
	cols.add_child(mood["box"] as Control)
	cols.add_child(health["box"] as Control)
	var folk := Rich.new().wrap()
	var party := Ui.button(Say.t("Hold a festival"), "festival", func() -> void: Game.command("hold_festival", {}))
	party.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	Ui.tip(party, Say.t("Hold a festival\nCosts gold and ale, or food if the cellars are dry. Lifts happiness for a day."))
	var party_note := Ui.para("")
	var effects := Rich.new().wrap()
	# The facts scroll where there is no room for all of them, so that the festival stays within reach.
	var facts := Ui.scroll(Ui.vbox(6, [folk, effects]))
	var side := Ui.vbox(6, [Ui.para(Say.t("People"), "Head"), facts, party, party_note])
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var side_box := Ui.box("PageInsetPanel", side)
	side_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cols.add_child(side_box)
	_page.add_child(cols)
	_update = func() -> void:
		var own := Db.own()
		_set_gauge(mood, float(own["happiness"]), TopBar.mood_icon(float(own["happiness"])), own["happiness_factors"] as Array)
		_set_gauge(health, float(own["health"]), "health", own["health_factors"] as Array)
		var idle := maxi(0, int(own["population"]) - int(own["employed"]) - int(own["builders"]))
		folk.set_rich("\n".join([
			"[i population] " + Say.n(int(own["population"]), "{n} citizen", "{n} citizens"), "[i housing] " + Say.n(int(own["housing"]), "Homes for {n}", "Homes for {n}"),
			"[i growth] " + Say.t("{n} per minute", {n = Ui.delta(float(own["growth"]), true)}),
			"[i workers] " + Say.t("Jobs filled: {n} of {jobs}", {n = int(own["employed"]), jobs = int(own["jobs"])}),
			"[i builders] " + Say.n(int(own["builders"]), "{n} builder", "{n} builders"), "[i unknown] " + Say.t("Free hands: {n}", {n = idle}),
		]))
		var lines: Array[String] = []
		for m: Array in own["modifiers"]:
			lines.append("[i time] %s  %s" % [Ui.plain(str(m[0])), Ui.ticks(float(m[1]))])
		if int(own["protected_ticks"]) > 0:
			lines.append("[i protected] %s  %s" % [Say.t("Protected from war"), Ui.ticks(float(own["protected_ticks"]))])
		effects.visible = not lines.is_empty()
		effects.set_rich("\n".join(lines))
		var on := int(own["festival_ticks"])
		var wait := int(own["festival_cooldown"])
		party.disabled = on > 0 or wait > 0
		party_note.visible = party.disabled
		party_note.text = Say.t("The dancing goes on for {time}.", {time = Ui.ticks(on)}) if on > 0 else Say.t("People need {time} to recover.", {time = Ui.ticks(wait)})


func _gauge(title: String, sub: String) -> Dictionary:
	var icon := Ui.img(null, 32)
	var value := Ui.label("", "Big")
	var bar := Meter.new(16, "green")
	var list := Ui.vbox(2)
	var name := Ui.para(title, "Head")
	name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var v := Ui.vbox(6, [Ui.hbox(8, [icon, name, value]), bar, Ui.para(sub), Ui.scroll(list)])
	var box := Ui.box("PageInsetPanel", v)
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return {"box": box, "icon": icon, "value": value, "bar": bar, "list": list}


func _set_gauge(g: Dictionary, v: float, icon_id: String, factors: Array) -> void:
	(g["icon"] as TextureRect).texture = Ui.icon(icon_id)
	(g["value"] as Label).text = "%d%%" % roundi(v)
	var bar: Meter = g["bar"]
	bar.set_value(v / 100.0)
	bar.fill = "green" if v >= 60.0 else ("gold" if v >= 40.0 else "red")
	var list: VBoxContainer = g["list"]
	while list.get_child_count() < factors.size():
		var amount := Ui.label("")
		amount.custom_minimum_size.x = 34
		amount.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		list.add_child(Ui.hbox(8, [amount, Ui.para("", "")]))
	for i in list.get_child_count():
		var row := list.get_child(i) as Control
		row.visible = i < factors.size()
		if row.visible:
			var f: Array = factors[i]
			var n := float(f[1])
			(row.get_child(0) as Label).text = Ui.signed(n)
			(row.get_child(0) as Label).theme_type_variation = "Good" if n >= 0.0 else "Bad"
			(row.get_child(1) as Label).text = str(f[0])


# --- Economy --------------------------------------------------------------------

func _economy() -> void:
	_page.add_child(_tax_row())
	var grid := GridContainer.new()
	grid.columns = 7
	grid.add_theme_constant_override("h_separation", 14)
	grid.add_theme_constant_override("v_separation", 0)
	var heads: Array[String] = ["", Say.t("Goods"), Say.t("In store"), "", Say.t("Made"), Say.t("Used"), Say.c("made less used", "Net")]
	for i in heads.size():
		var l := Ui.label(heads[i], "Muted")
		if i > 3:
			l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
			l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		grid.add_child(l)
	var rows: Dictionary = {}
	for d: Dictionary in Db.list("resources"):
		var id := str(d["id"])
		var icon := Ui.img(Ui.icon("resource/" + id), 32 if Ui.screen().y > 620.0 else 16)
		Ui.tip(icon, Tips.resource.bind(id))
		var stock := Ui.label("")
		stock.custom_minimum_size.x = 90
		var bar := Meter.new(8, "gold")
		bar.custom_minimum_size.x = 110
		bar.modulate.a = 0.0 if id == "gold" else 1.0
		var cells: Array[Label] = []
		for i in 3:
			var c := Ui.label("", ["Good", "Bad", ""][i] as String)
			c.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
			cells.append(c)
		for c: Control in [icon, Ui.label(str(d["name"])), stock, bar, cells[0], cells[1], cells[2]]:
			c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			grid.add_child(c)
		rows[id] = {"stock": stock, "bar": bar, "made": cells[0], "used": cells[1], "net": cells[2]}
	_page.add_child(Ui.scroll(grid))
	_tick = 0
	_update = func() -> void:
		var own := Db.own()
		var cap := float(own["storage"])
		_tick += 1
		# Read together, so that what is made and used always adds up to the net.
		var full := _tick % 5 == 1
		var flows := _flows(own) if full else {}
		for id: String in rows:
			var r: Dictionary = rows[id]
			var stock := float((own["stock"] as Dictionary)[id])
			(r["stock"] as Label).text = Ui.num(stock) if id == "gold" else "%s / %s" % [Ui.num(stock), Ui.num(cap)]
			(r["bar"] as Meter).set_value(stock / maxf(1.0, cap))
			if full:
				var f: Vector2 = flows[id]
				(r["made"] as Label).text = Ui.signed(f.x) if f.x > 0.04 else ""
				(r["used"] as Label).text = Ui.signed(-f.y) if f.y > 0.04 else ""
			if not full:
				continue
			var net := float((own["rates"] as Dictionary)[id])
			var l: Label = r["net"]
			l.text = Ui.signed(net)
			l.theme_type_variation = "Good" if net > 0.04 else ("Bad" if net < -0.04 else "Dim")


## Made and used per minute for each resource. What workplaces do not explain is people, taxes and upkeep.
func _flows(own: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for id: String in own["rates"]:
		out[id] = Vector2.ZERO
	for b: int in Game.my_buildings(""):
		var d: Variant = Game.building(b).get("detail")
		if not d is Dictionary:
			continue
		var flows: Dictionary = (d as Dictionary)["flows"]
		for id: String in flows:
			var v := float(flows[id])
			out[id] = (out[id] as Vector2) + (Vector2(v, 0) if v > 0.0 else Vector2(0, -v))
	for id: String in out:
		var f: Vector2 = out[id]
		var rest := float((own["rates"] as Dictionary)[id]) - f.x + f.y
		out[id] = f + (Vector2(rest, 0) if rest > 0.0 else Vector2(0, -rest))
	return out


# translate "level of taxes": short, for buttons beside the word Taxes
const TAXES := {"none": "None", "low": "Low", "normal": "Fair", "high": "High", "harsh": "Harsh"}


func _tax_row() -> Control:
	var seg := Segments.new()
	for t: Dictionary in Db.list("taxes"):
		seg.add(str(t["id"]), Say.known(str(TAXES[str(t["id"])]), {}, "level of taxes"), "tax/" + str(t["id"]), "%s\n%s" % [t["name"], t["desc"]], "SmallButton")
	seg.select(str(Db.own().get("taxes")))
	seg.picked.connect(func(id: String) -> void: Game.command("set_taxes", {"rate": id}))
	return Ui.hbox(10, [Ui.label(Say.t("Taxes"), "Head"), seg])


# --- Laws -----------------------------------------------------------------------

func _laws() -> void:
	var slots := HFlowContainer.new()
	slots.add_theme_constant_override("h_separation", 8)
	slots.add_theme_constant_override("v_separation", 4)
	_page.add_child(slots)
	_page.add_child(Ui.para(Say.t("One law for every age your people have reached. Choose one below to pass it, or choose a passed law again to repeal it. A law for a free slot costs nothing, but repealing one costs gold.")))
	var grid := CardFlow.new(Ui.em(230.0), 3)
	var cards: Dictionary = {}
	for p: Dictionary in Db.list("policies"):
		var c := _law_card(p)
		cards[str(p["id"])] = c
		grid.add_child(c)
	_page.add_child(Ui.scroll(grid))
	var state := [""]
	_update = func() -> void:
		var passed: Array = Db.own()["policies"]
		for id: String in cards:
			(cards[id] as Button).set_pressed_no_signal(passed.has(id))
		var key := str(passed)
		if key == state[0]:
			return
		state[0] = key
		clear(slots)
		for i in passed.size():
			slots.add_child(_slot(i, passed[i]))
		var next := Db.list("ages")
		if passed.size() < next.size():
			var l := Ui.label(Say.t("Next: {age}", {age = (next[passed.size()] as Dictionary)["name"]}), "Dim")
			l.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			slots.add_child(l)
		var age := Db.age_index(str(ResearchWidget.age_progress()["age"]))
		for id: String in cards:
			var b: Button = cards[id]
			b.disabled = Db.age_index(str(Db.entry("policies", id)["age"])) > age


func _slot(i: int, law: Variant) -> Control:
	var empty := law == null
	var b := Ui.button(Say.t("Free slot") if empty else Db.label("policies", str(law)), "plus" if empty else "policy/" + str(law), func() -> void:
		if not empty:
			Game.command("set_policy", {"slot": i, "policy": null}), "CardButton")
	b.custom_minimum_size = Vector2(170, Ui.em(48.0))
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	if not empty:
		Ui.tip(b, "%s\n%s\n%s" % [Db.label("policies", str(law)), Tips.effects(Db.entry("policies", str(law))["effects"] as Array),
			Ui.colored(Say.t("<<Click|Press>> to repeal, for a fee in gold"), Ui.MUTED)])
	return b


func _law_card(p: Dictionary) -> Button:
	var id := str(p["id"])
	var b := Ui.button("", "", func() -> void:
		_pass_law(id)
		# The card shows what is law, not what was clicked. The server may refuse.
		refresh.call_deferred(), "CardButton")
	b.toggle_mode = true
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var fx := Rich.new().wrap()
	var parts: Array[String] = []
	for e: Dictionary in p["effects"]:
		parts.append(Ui.colored(str(e["text"]), Ui.INK_GOOD if bool(e["good"]) else Ui.INK_BAD))
	fx.set_rich("\n".join(parts))
	var name := Ui.para(str(p["name"]), "")
	var age := Ui.img(Ui.icon("age/" + str(p["age"])), 16)
	var v := Ui.vbox(0, [Ui.hbox(4, [name, age]), fx])
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var icon := Ui.img(Ui.icon("policy/" + id), 32)
	icon.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	var h := Ui.hbox(8, [icon, v])
	h.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 10)
	b.add_child(h)
	TownsPage._grow(b, h)
	b.accessibility_name = str(p["name"])
	Ui.tip(b, "%s\n%s\n%s" % [p["name"], Ui.colored(str(p["desc"]), Ui.MUTED), Say.t("Since: {age}", {age = Db.label("ages", str(p["age"]))})])
	return b


func _pass_law(id: String) -> void:
	var laws: Array = Db.own()["policies"]
	var at := laws.find(id)
	if at >= 0:
		Game.command("set_policy", {"slot": at, "policy": null})
		return
	at = laws.find(null)
	if at < 0:
		hud.toast(Say.t("Every slot is taken. Repeal a law first."))
		return
	Game.command("set_policy", {"slot": at, "policy": id})
