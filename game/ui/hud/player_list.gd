class_name PlayerList
extends PanelContainer
## Everyone connected, with the realm they rule and their ping. Shown while Tab is held.

var _hud: Hud
var _list: VBoxContainer


func _init(hud: Hud) -> void:
	_hud = hud


func _ready() -> void:
	theme_type_variation = "TipPanel"
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	custom_minimum_size.x = 420
	_list = Ui.vbox(4)
	add_child(_list)
	visible = false
	Game.players_updated.connect(func() -> void:
		if visible:
			_fill())


func open() -> void:
	if visible:
		return
	_fill()
	visible = true


func _fill() -> void:
	for c in _list.get_children():
		_list.remove_child(c)
		c.queue_free()
	var all: Array[Dictionary] = Game.players()
	_list.add_child(Ui.label(Say.t("Players ({n})", {n = all.size()}), "Gold"))
	for p in all:
		var h := Ui.hbox(8)
		var crest := Crest.new(24)
		var realm := Say.t("Choosing a realm")
		if p.get("civ") != null:
			var c := _hud.civ(int(p["civ"]))
			if not c.is_empty():
				crest.set_civ(str(c["culture"]), int(c["color"]))
				realm = str(c["name"])
		h.add_child(crest)
		var name := Ui.label(str(p["name"]))
		name.clip_text = true
		name.custom_minimum_size.x = 130
		h.add_child(name)
		var host := Ui.img(Ui.icon("host"), 16)
		host.modulate.a = 1.0 if bool(p["host"]) else 0.0
		h.add_child(host)
		var r := Ui.label(realm, "Muted")
		r.clip_text = true
		r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		h.add_child(r)
		var ms := int(p["ping_ms"])
		h.add_child(Ui.label("%d ms" % ms, "Good" if ms < 90 else ("Amber" if ms < 180 else "Bad")))
		_list.add_child(h)
	reset_size()
