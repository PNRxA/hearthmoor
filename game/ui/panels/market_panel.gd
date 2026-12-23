class_name MarketPanel
extends HudWin
## The world market and this realm's trade routes.

const AMOUNTS: Array[int] = [10, 25, 50, 100]

var _rows: Dictionary = {}
var _amount := 25
var _pick: Segments
var _gold: Label
var _routes: VBoxContainer
var _route_key := ""
## Income figures by route id, and their sum.
var _gains: Dictionary = {}
var _total_line: Label
var _note: Control


func _init(owner_hud: Hud) -> void:
	super(owner_hud, Say.t("Market"), Vector2(976, 640))


func build() -> void:
	var cols := Ui.hbox(16)
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	var left := Ui.vbox(6)
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_stretch_ratio = 2.3
	cols.add_child(left)
	_pick = Segments.new()
	for a in AMOUNTS:
		_pick.add(str(a), str(a), "", "", "SmallButton")
	_pick.select(str(_amount))
	_pick.picked.connect(func(id: String) -> void:
		_amount = id.to_int()
		refresh())
	_gold = Ui.label("")
	left.add_child(Ui.hbox(8, [Ui.img(Ui.icon("resource/gold"), 16), _gold, Ui.spacer(), Ui.label(Say.t("Trade in lots of"), "Muted"), _pick]))
	_note = Ui.box("PageInsetPanel", Ui.para(Say.t("Build a Market Square to trade with the world. Prices are shown for your curiosity."), "Bad"))
	left.add_child(_note)
	var list := Ui.vbox(2)
	left.add_child(Ui.scroll(list))
	for d: Dictionary in Db.list("resources"):
		if str(d["id"]) != "gold":
			list.add_child(_row(d))
	var right := Ui.vbox(6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right.custom_minimum_size.x = 250 if Ui.screen().x >= Ui.em(1000.0) else 180
	right.add_child(Ui.para(Say.t("Trade routes"), "Head"))
	_routes = Ui.vbox(4)
	if Ui.screen().x >= Ui.em(700.0):
		cols.add_child(right)
		right.add_child(Ui.scroll(_routes))
	else:
		# With large letters on a small screen there is no room beside the prices.
		right.add_child(_routes)
		list.add_child(right)
	Game.market_updated.connect(refresh)
	Game.own_updated.connect(refresh)
	refresh()


func _row(d: Dictionary) -> Control:
	var id := str(d["id"])
	var name := Ui.label(str(d["name"]))
	name.custom_minimum_size.x = 60
	var stock := Ui.label("", "Muted")
	stock.custom_minimum_size.x = 46
	stock.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	Ui.tip(stock, Say.t("In your stores"))
	var spark := Spark.new()
	spark.custom_minimum_size.x = 30
	spark.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	Ui.tip(spark, func() -> String:
		var now := float((Game.market()["prices"] as Dictionary)[id])
		var base := float(d["base_price"])
		return "%s\n%s\n%s" % [d["name"], Say.t("{now} gold each. Usually {base}.", {now = Ui.trim(now), base = Ui.trim(base)}), Ui.colored(Say.t("Cheap right now"), Ui.GOOD) if now < base * 0.9 else (Ui.colored(Say.t("Dear right now"), Ui.BAD) if now > base * 1.1 else Say.t("A fair price"))])
	var price := Ui.label("")
	price.custom_minimum_size.x = 40
	price.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	var buy := Ui.button("", "", func() -> void: _trade(id, 1), "SmallButton")
	var sell := Ui.button("", "", func() -> void: _trade(id, -1), "SmallButton")
	for b: Button in [buy, sell]:
		b.custom_minimum_size.x = 88
		b.icon = Ui.icon("resource/gold")
		b.icon_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	Ui.tip(buy, func() -> String: return Say.t("Buy {n} {goods}\nAbout {total} gold. Buying pushes the price up.", {n = int(_amount), goods = d["inside"], total = Ui.num(_total(id, 1))}))
	Ui.tip(sell, func() -> String: return Say.t("Sell {n} {goods}\nAbout {total} gold. Selling pushes the price down.", {n = int(_amount), goods = d["inside"], total = Ui.num(_total(id, -1))}))
	var icon := Ui.img(Ui.icon("resource/" + id), 32)
	Ui.tip(icon, Tips.resource.bind(id))
	var p := PanelContainer.new()
	p.add_theme_stylebox_override("panel", ThemeBuilder.flat(Color("dcc394", 0.35 if _rows.size() % 2 == 0 else 0.0), 2))
	p.add_child(Ui.hbox(8, [icon, name, stock, spark, price, buy, sell]))
	_rows[id] = {"stock": stock, "spark": spark, "price": price, "buy": buy, "sell": sell, "base": float(d["base_price"]), "last": -1.0}
	return p


## What a deal comes to, with the merchants' cut. `dir` is 1 to buy and -1 to sell.
func _total(id: String, dir: int) -> float:
	var fee := 0.17 if Game.my_buildings("dock").is_empty() else 0.09
	return float((Game.market()["prices"] as Dictionary).get(id, 0.0)) * _amount * (1.0 + fee * dir)


func _trade(id: String, dir: int) -> void:
	Game.command("market_trade", {"resource": id, "amount": _amount * dir})
	Sound.play("coins")


func refresh() -> void:
	var m: Dictionary = Game.market()
	var own := Db.own()
	if m.is_empty() or own.is_empty():
		return
	var stock: Dictionary = own["stock"]
	var gold := float(stock["gold"])
	var open: bool = not Game.my_buildings("market").is_empty() or not Game.my_buildings("dock").is_empty()
	_note.visible = not open
	_gold.text = Say.t("{n} gold", {n = Ui.num(gold)})
	for id: String in _rows:
		var r: Dictionary = _rows[id]
		var price := float((m["prices"] as Dictionary).get(id, 0.0))
		var base := float(r["base"])
		(r["stock"] as Label).text = Ui.num(float(stock[id]))
		if price != float(r["last"]):
			r["last"] = price
			var l: Label = r["price"]
			l.text = Say.num(price, 2)
			l.theme_type_variation = "Good" if price < base * 0.9 else ("Bad" if price > base * 1.1 else "")
			(r["spark"] as Spark).set_points((m["history"] as Dictionary).get(id, PackedFloat32Array()) as PackedFloat32Array, base)
		var cost := _total(id, 1)
		var buy: Button = r["buy"]
		buy.text = Say.t("Buy {n}", {n = Ui.num(cost)})
		buy.disabled = not open or gold < cost
		var sell: Button = r["sell"]
		sell.text = Say.t("Sell {n}", {n = Ui.num(_total(id, -1))})
		sell.disabled = not open or float(stock[id]) < _amount
	_refresh_routes(own)


func _refresh_routes(own: Dictionary) -> void:
	var idle: Array[int] = []
	for kind: String in ["caravan", "trade_ship"]:
		for u: int in Game.my_units(kind):
			if str(Game.unit(u).get("activity", "")) != "trading":
				idle.append(u)
	# Incomes drift all the time; only the figures follow them, so that buttons stay under the mouse.
	var ids: Array = (own["routes"] as Array).map(func(r: Dictionary) -> Array: return [r["id"], r["label"]])
	var key := "%s%s" % [ids, idle]
	var total := 0.0
	for route: Dictionary in own["routes"]:
		var income := float(route["gold_per_minute"])
		total += income
		if key == _route_key:
			(_gains[int(route["id"])] as Tokens).set_flows({"gold": income})
	if key == _route_key:
		if _total_line != null:
			_total_line.text = Say.t("In all: {n} gold per minute", {n = Ui.signed(total)})
		return
	_route_key = key
	clear(_routes)
	_gains.clear()
	_total_line = null
	for route: Dictionary in own["routes"]:
		var id := int(route["id"])
		var name := Ui.para(str(route["label"]), "")
		var stop := Ui.button("", "cross", func() -> void: Game.command("cancel_route", {"route": id}), "SmallButton")
		Ui.tip(stop, Say.t("End this route"))
		var gain := Tokens.new(true)
		gain.set_flows({"gold": float(route["gold_per_minute"])})
		_gains[id] = gain
		var by_sea := bool(route["by_sea"])
		var how := Ui.img(Ui.icon("unit/trade_ship" if by_sea else "unit/caravan"), 32)
		Ui.tip(how, Say.t("By sea\nA trade ship sails this route from dock to dock.") if by_sea else Say.t("By land\nA caravan walks this route. Roads make it faster."))
		_routes.add_child(Ui.box("CardPanel", Ui.hbox(6, [how, name, gain, stop])))
	for u in idle:
		# translators: a button that sends a caravan or ship on its way
		var go := Ui.button(Say.t("Send"), "", func() -> void:
			close()
			hud.pick_route(u), "SmallButton")
		var kind := str(Game.unit(u).get("kind", "caravan"))
		var text := Ui.para(Say.t("A trade ship is waiting for a route") if kind == "trade_ship" else Say.t("A caravan is waiting for a route"), "")
		_routes.add_child(Ui.box("CardPanel", Ui.hbox(6, [Ui.img(Ui.icon("unit/" + kind), 32), text, go])))
	if _routes.get_child_count() == 0:
		_routes.add_child(Ui.para(Say.t("No trade routes yet. Train a caravan at a Town Hall, Market Square or Trading Post, or a Trade Ship at a Shipyard, then choose where it trades.")))
	elif total > 0.0:
		_total_line = Ui.label(Say.t("In all: {n} gold per minute", {n = Ui.signed(total)}), "Good")
		_routes.add_child(_total_line)
