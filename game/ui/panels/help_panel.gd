class_name HelpPanel
extends HudWin
## A short manual.

const PAGES := {
	"First steps": ["home", "Your Town Hall claims the land around it. Everything is built inside your borders.\n---\n[i building/house] Houses bring people. They are the hands for every other building.\n[i building/lumber_camp] Lumber Camps want trees in reach, [i building/forager] Foragers want bushes and woods.\n[i building/farm] Farms feed a town. Meadows are best, and winter is lean, so keep some food in store.\n[i building/well] Wells and [i building/shrine] Shrines let huts grow into cottages, which hold more people and pay more tax.\n---\nThe goals on the left always suggest something useful to do next."],
	"Controls": ["settings", "{cam_up} {cam_left} {cam_down} {cam_right}, screen edges or a middle drag move the camera. The wheel, a trackpad or Page Up and Page Down zoom.\nLeft click selects, dragging selects many squads. Right click gives orders.\n---\n1 to 6 open the build categories, then 1 to 0 pick a building.\n{tool_road} lays roads, {tool_demolish} tears down, hold Shift to keep placing.\n---\n{panel_tech} technologies, {panel_realm} realm, {panel_market} market, {panel_diplomacy} diplomacy, {panel_chronicle} chronicle.\n{home} flies home, {next_idle} finds an idle squad, {overlay} shows map overlays.\nSpace pauses a solo game, + and - change its speed.\nEnter opens chat, hold Tab to see who is playing, Esc closes or opens the menu."],
	"Homes": ["housing", "Houses improve by themselves when the services they want are in reach and the goods are in store.\n---\nCottage: [i service/water] clean water and [i service/faith] faith.\nTownhouse: also [i service/trade] market access and [i service/leisure] entertainment, plus some cloth.\nManor: also [i service/learning] schooling and [i service/health] healthcare, plus cloth and ale.\n---\nSelect a house to see what it is missing, or colour the map by a service with {overlay}."],
	"Work and goods": ["workers", "Raw goods become better ones.\n---\n[i resource/wood] Wood to [i resource/planks] planks at the Sawmill\n[i resource/clay] Clay to [i resource/bricks] bricks at the Brickworks\n[i resource/ore] Ore to [i resource/metal] metal at the Smelter, then [i resource/tools] tools and [i resource/weapons] weapons\n[i resource/fiber] Fiber to [i resource/cloth] cloth at the Weaver\n[i resource/food] Food to [i resource/ale] ale at the Brewery\n---\nEvery kind of good shares one storage limit. Storehouses raise it. A stock of tools speeds up every workplace.\nWorkplaces staff themselves. Set a priority or a fixed number of workers when you know better."],
	"Happiness": ["happy", "Happy, healthy people work harder and more of them arrive.\n---\n[i service/leisure] Entertainment, [i service/beauty] beauty and festivals lift spirits. High taxes, hunger and crowding sink them.\n[i service/water] Clean water and [i service/health] healers keep sickness away.\n---\nHover the faces in the top bar to see every reason."],
	"Knowledge and ages": ["research", "Your Town Hall teaches a little. Libraries and Universities teach far more.\nEach technology you learn brings the next age closer. Each age opens another slot for a law in the Realm window.\n---\nClick a technology to study it, even a distant one: whatever it needs is planned for you. Shift + click adds to the end of the plan."],
	"War": ["might", "Every squad is drawn from your people. Lost squads are lost citizens.\n---\n[i class/spear] Spears beat [i class/cavalry] cavalry\n[i class/cavalry] Cavalry beats [i class/ranged] archers and [i class/siege] siege\n[i class/ranged] Archers beat [i class/infantry] infantry on foot\n[i class/infantry] Infantry beats [i class/spear] spears\n[i class/siege] Siege engines break walls, and little else\n---\nTowers and walls buy time. Gates open for you and your allies. Raiders camp in the wilds: clear their camps for loot and quiet nights."],
	"Trade and diplomacy": ["diplomacy", "Buy and sell at the Market. Every trade moves the price.\nCaravans carry goods between towns. Longer routes earn more, and routes to other realms earn most with a trade pact.\n---\nMeet neighbours by exploring. Gifts and trade win friends. Allies share what they see and defend each other."],
	"The sea": ["ship", "Research Sailing and build a [i building/shipyard] Shipyard on the open coast. Islands offshore hold rich deposits that nobody can walk to.\n---\n[i unit/fishing_boat] Fishing Boats work the nearest shoal by themselves and need a Fishery, Dock or Shipyard to unload at. Right-click a shoal to send one there.\n[i unit/transport_cog] Transport Cogs carry six squads. Right-click the ship to go aboard, then right-click any shore to land.\n[i unit/trade_ship] Trade Ships sail between docks. Long sea routes pay far better than caravans.\n[i unit/galley] Galleys and [i unit/frigate] Frigates guard your waters. Frigates also bombard towns, but only troops can take one.\n---\nShips are mended beside a Dock or Shipyard. Swords cannot reach them: use archers, engines and towers on the shore.\nBridges let ships pass, slowly. Pirates sail from [i poi/pirate_cove] coves and rob whoever has a harbour. Burn a cove out with warships or a landing for a reward."],
	"Towns and governors": ["governor", "Select a town hall, or open Towns in the Realm window ({panel_realm}).\n---\n[i star] Choose what a town is known for. The more buildings fit, the faster it rises, up to rank 5. A sign beside the hall shows it to the world.\n[i builders] The hall can work on one project at a time, or on a better hall, which opens finer projects. Good use for spare wood and gold.\n---\n[i governor] Once a village is worth ruling, people offer to govern it. Each has a good side and another side. They learn on the job, ask for things, and leave if nobody listens."],
	"Faith and pilgrims": ["faith", "With a [i building/shrine] Shrine and enough culture you can found a faith, in the Realm window ({panel_realm}). Pick a name and two things it asks of people. There are six in the world, and each can be founded once.\n---\nTowns hear a faith from their own shrines and temples, from neighbours, from [i unit/caravan] caravans and ships, and from pilgrims. People drift towards what they hear most, and nobody is ever made to join. Towns that keep a faith live by both its tenets, the pleasant side and the other.\nRealms that share a faith like each other better. Followers abroad write home to whoever holds the place where it began, with a little gold and culture.\n---\n[i faith_stance/tolerance] Tolerance makes many songs a pleasure. [i faith_stance/fervour] Fervour keeps foreign faiths out, and friends of friends away.\n---\n[i unit/pilgrim] Pilgrims are trained at a [i building/temple] Temple and need no orders. They walk to a town in another realm, sing, bring back gold and culture, and leave a little faith behind.\nThe overlay ({overlay}) shows who believes what."],
	"Agents": ["agent", "From the Bronze Age on, a [i building/tavern] Tavern can introduce you to discreet people. They live under Agents in the Diplomacy window ({panel_diplomacy}).\n---\nPick an agent, a town and an errand. The chance that it works is on the card, and hovering it shows why.\n[i mission/watch] Keep Watch shows you the town. [i mission/borrow] Borrow an Idea copies knowledge. [i mission/purse] The others do a little harm, and are resented.\n---\nWhoever is caught waits in a cell until you pay, or until the cook gives up. Whoever is recognised costs you goodwill.\n[i mission/guard] An agent standing guard at home makes life harder for everyone else's.\n---\nAllies, realms under protection and realms whose ruler is away are off limits. After any harm the victim is left in peace for eight minutes, and always hears that something happened."],
	"Saga and deeds": ["laurel", "Open Legacy in the Chronicle ({panel_chronicle}).\n---\nYour saga has a chapter for every step of a realm's life. Each brings [i prestige] prestige, which counts towards your score.\nThe great deeds are a race: only the first realm to do one is remembered for it.\n---\nWhoever brings [i building/world_tree] the Hearth Tree to bloom gives the era its name. Then the chronicle is read out, and a new era begins in the same world, with greater deeds to do.\nOnce a year your people ask about a festival. You may say no. They will ask again."],
	"Playing together": ["players", "Anyone can drop in at any time. Newcomers get a good site, fair supplies and a truce to settle in.\nWhen you leave, a steward runs your realm. It feeds people, repairs and defends, and never starts a war.\nFriends can also rule one realm together: they ask from the lobby, you accept.\n---\nTo invite friends into a solo world, tick Open to friends when you create it and share the address from the menu."],
}

var _text: VBoxContainer
var _title: Label
var _tabs: Dictionary = {}


func _init() -> void:
	super(null, "How to play", Vector2(900, 480))


func build() -> void:
	var list := Ui.vbox(4)
	for id: String in PAGES:
		var b := Ui.button(id, str((PAGES[id] as Array)[0]), _open.bind(id), "CardButton")
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.toggle_mode = true
		b.add_theme_constant_override("icon_max_width", 16)
		list.add_child(b)
		_tabs[id] = b
	var left := Ui.scroll(list)
	left.size_flags_horizontal = Control.SIZE_FILL
	left.custom_minimum_size.x = 200
	_title = Ui.label("", "Head")
	_text = Ui.vbox(9)
	var page := Ui.vbox(6, [_title, _text])
	var cols := Ui.hbox(16, [left, Ui.scroll(page)])
	cols.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_child(cols)
	_open("First steps")


func _open(id: String) -> void:
	for k: String in _tabs:
		(_tabs[k] as Button).set_pressed_no_signal(k == id)
	_title.text = id
	Rich.fill_blocks(_text, Ui.keyed(str((PAGES[id] as Array)[1])))
