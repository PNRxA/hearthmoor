class_name Heroes
extends RefCounted
## What everything about heroes, relics and expeditions has in common.

# translate "what a hero is doing"
const POSTS := {"home": "At home", "leading": "Leading a squad", "away": "On an expedition"}
## Where somebody is who has been hurt.
# translate "what a hero is doing"
const HURT := {"home": "Hurt, and resting", "leading": "Leading a squad, although hurt", "away": "On an expedition, and hurt"}
# translate "stage of an expedition"
const STAGES := {"gathering": "Packing. Friends may still join", "walking": "On the way there", "deciding": "They need a decision", "resting": "Moving on",
	"returning": "On the way home"}
# translate "how far an old place is"
const DEPTHS: Array[String] = ["Close to home", "A long way out", "Far from anywhere"]

## Shown instead of the real state, by the tests.
static var pretend: Dictionary = {}
static var _rules: Dictionary = {}


static func own() -> Dictionary:
	return Game.heroes() if pretend.is_empty() else pretend


## Whether this world has heroes, and we have heard about them.
static func on() -> bool:
	return bool(own().get("on", false))


## The numbers of the rules that texts mention.
static func rules() -> Dictionary:
	if _rules.is_empty():
		_rules = (Game.catalog() as Dictionary)["road"]
	return _rules


static func now() -> int:
	return int((Game.world() as Dictionary).get("tick", 0))


## How long until a tick of the world, as a clock.
static func left(until: Variant) -> String:
	return Ui.ticks(maxf(0.0, float(until) - now()))


static func find(list: String, field: String, value: Variant) -> Dictionary:
	for e: Dictionary in own().get(list, []):
		if str(e[field]) == str(value):
			return e
	return {}


static func hero(id: int) -> Dictionary:
	return find("heroes", "id", id)


static func hurt(h: Dictionary) -> bool:
	return int(h["hurt_until"]) > now()


## Heroes who could leave or change places right now.
static func at_home() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for h: Dictionary in own().get("heroes", []):
		if str(h["post"]) == "home":
			out.append(h)
	return out


## Whether anybody of ours is away on an expedition, their own or that of friends.
static func travelling() -> bool:
	if not on():
		return false
	var me: int = Game.my_civ()
	return (own().get("trips", []) as Array).any(func(t: Dictionary) -> bool:
		return str(t["stage"]) != "gathering" and (t["party"] as Array).any(func(p: Dictionary) -> bool: return int(p["civ"]) == me))


## Who leads this squad, or nothing.
static func leader_of(unit: int) -> Dictionary:
	for h: Dictionary in own().get("heroes", []):
		if str(h["post"]) == "leading" and int(h["with"]) == unit:
			return h
	return {}


static func state(h: Dictionary) -> String:
	return Say.known(str((HURT if hurt(h) else POSTS)[str(h["post"])]), {}, "what a hero is doing")


static func stage(id: String) -> String:
	return Say.known(str(STAGES[id]), {}, "stage of an expedition")


## How far out a place is, from 1 to 3.
static func depth(n: int) -> String:
	return Say.known(DEPTHS[clampi(n, 1, 3) - 1], {}, "how far an old place is")


## "Scout, level 3".
static func rank(m: Dictionary) -> String:
	return Say.t("{calling}, level {n}", {calling = Db.label("callings", str(m["calling"])), n = int(m["level"])})


static func names(party: Array) -> String:
	return Say.many(party.map(func(m: Dictionary) -> String: return str(m["name"])))


## Whether this trip of ours waits for us to say something. Friends who came along have an opinion, no more.
static func must_decide(t: Dictionary) -> bool:
	return str(t["stage"]) == "deciding" and int(t["civ"]) == Game.my_civ()


static func deciding() -> Dictionary:
	for t: Dictionary in own().get("trips", []):
		if must_decide(t):
			return t
	return {}


## Whether anything here waits for the ruler.
static func waiting() -> bool:
	var o := own()
	return o.get("asking") != null or not deciding().is_empty() or not (o.get("invites", []) as Array).is_empty() \
		or (o.get("heroes", []) as Array).any(func(h: Dictionary) -> bool: return not (h["offer"] as Array).is_empty())


static func has_allies() -> bool:
	return (Game.civs() as Array).any(func(c: Dictionary) -> bool: return str(c["relation"]) == "allied" and str(c["ruler"]) != "fallen")


## A face in a round of faces, only to look at.
static func face(m: Dictionary, px := 32.0) -> Control:
	var pic := Ui.img(Folk.head(int(m["face"])), px)
	Ui.tip(pic, "%s\n%s" % [m["name"], rank(m)])
	return pic


static func faces(party: Array, px := 32.0) -> Control:
	var row := Ui.hbox(2)
	for m: Dictionary in party:
		row.add_child(face(m, px))
	return row


## What somebody is good at: an icon and a number for each craft. Those in `matter` stand out.
static func crafts(of: Dictionary, matter: Array = []) -> Control:
	var row := HFlowContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("h_separation", 8)
	row.add_theme_constant_override("v_separation", 0)
	for c: Dictionary in Db.list("crafts"):
		var id := str(c["id"])
		var n := Ui.label(str(int(of[id])), "" if matter.is_empty() or id in matter else "Muted")
		var one := Ui.hbox(3, [Ui.img(Ui.icon("craft/" + id), 16), n])
		if not matter.is_empty() and not id in matter:
			one.modulate.a = 0.6
		Ui.tip(one, "%s\n%s" % [c["name"], c["desc"]])
		row.add_child(one)
	return row


## A card with whatever is in `inside`, as high as that needs.
static func card(inside: Control, press := Callable()) -> Button:
	var b := Ui.button("", "", press, "CardButton")
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inside.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 8)
	b.add_child(inside)
	TownsPage._grow(b, inside)
	return b


static func knack_tip(id: String) -> String:
	var k := Db.entry("knacks", id)
	return "%s\n%s\n---\n%s" % [k["name"], Ui.colored(str(k["desc"]), Ui.MUTED), Ui.colored(str(k["gain"]), Ui.GOOD)]


static func relic_tip(id: String) -> String:
	var r := Db.entry("relics", id)
	return "%s\n%s\n---\n%s\n%s" % [r["name"], Ui.colored(str(r["desc"]), Ui.MUTED), Say.t("Carried by a hero: {effect}", {effect = Ui.colored(str(r["gain"]), Ui.GOOD)}),
		Say.t("On display: {effects}", {effects = Ui.colored(Say.many(PackedStringArray(r["shown"] as Array)), Ui.GOOD)})]


## The picture of a scene, framed.
static func vignette(scene: String, px := 192.0) -> Control:
	var pic := TextureRect.new()
	pic.texture = Ui.sprite("scenes", "scene/" + scene)
	pic.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode = TextureRect.STRETCH_SCALE
	pic.custom_minimum_size = Vector2(px, roundf(px * 2.0 / 3.0))
	pic.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var frame := Ui.box("PageInsetPanel", pic)
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return frame


## Pages of an expedition: a picture, what was tried and what came of it.
static func story(pages: Array) -> Control:
	var all := Ui.vbox(8)
	for p: Dictionary in pages:
		var s := Db.entry("scenes", str(p["scene"]))
		var choice: Dictionary = (s["choices"] as Array)[int(p["choice"])]
		var v := Ui.vbox(2, [Ui.para(str(s["name"]), "Head"), Ui.para(str(choice["label"]), "Amber"), Ui.para(str(p["text"]), "")])
		if not str(p["finds"]).is_empty():
			v.add_child(Ui.para(str(p["finds"])))
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		all.add_child(Ui.hbox(10, [vignette(str(p["scene"]), 144.0 if Ui.screen().x >= 900.0 else 96.0), v]))
	return all


static func odds_color(chance: int) -> Color:
	return Ui.INK_GOOD if chance >= 60 else (Color("8c4a24") if chance >= 40 else Ui.INK_BAD)
