extends Node
## Music and sound effects from res://assets/audio/manifest.json. Autoload `Sound`. Missing files are silent.
## What res://assets/audio_studio has takes the place of the synthesised sound of the same id. It may be missing.

## A sound effect or a short piece of music begins, for captions. `at` is in tiles, or infinite for sounds from nowhere.
signal heard(id: String, at: Vector2)

const FOLDER := "res://assets/audio/"
const STUDIO := "res://assets/audio_studio/"
const FADE := 3.0
const VOICES := 12

## A day lasts 90 seconds, so music must not follow every dusk and dawn. A calm piece plays to its end, then come these
## seconds of nothing but the surroundings, and only then is the next one chosen, by what the world is like by that time.
const REST := Vector2(20.0, 60.0)
## Moods that do not wait for the piece that is playing.
const URGENT: Array[String] = ["title", "naval", "war", "disaster"]
## How many pieces of one mood may follow each other before the next mood in line gets a turn. One, if not listed.
const IN_A_ROW := {"naval": 2, "war": 2}
## Pieces without an end of their own are led out after about this many seconds. The title goes on for as long as it is up.
const PLAY_FOR := 150.0

var _sfx: Dictionary = {}
var _music: Dictionary = {}
var _voices: Array[AudioStreamPlayer] = []
var _decks: Array[AudioStreamPlayer] = []
var _deck := 0
var _track := ""  # The id the current piece was chosen for, or the last one during a rest.
var _file := ""  # That piece.
var _turn := ""  # The id that a mood in line was last given. Asides do not count.
var _in_a_row := 0
var _asides: Dictionary = {}
var _aside_at: Dictionary = {}  # id -> which calm piece it was last
var _calm := 0  # Calm pieces so far.
var _heard: Dictionary = {}  # file -> when it was last chosen, counted in pieces
var _pieces := 0
var _urgent := ""
var _wanted: Array[String] = []
var _clock: Timer  # Runs out when a piece should be led out, or a rest is over.
var _last: Dictionary = {}
var _tween: Tween
var _duck: Tween
var _layers: Dictionary = {}
var _stinger: AudioStreamPlayer


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	var base := _manifest(FOLDER)
	_sfx = base.get("sfx", {})
	_music = base.get("music", {})
	_add_studio()
	for i in VOICES:
		_voices.append(_player("Sfx"))
	for i in 2:
		_decks.append(_player("Music"))
		_decks[i].finished.connect(_on_track_finished.bind(i))
	_stinger = _player("Music")
	_clock = Timer.new()
	_clock.one_shot = true
	_clock.timeout.connect(_on_clock)
	add_child(_clock)


func _manifest(folder: String) -> Dictionary:
	var path := folder + "manifest.json"
	if not FileAccess.file_exists(path):
		return {}
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return data if data is Dictionary else {}


## Lays the studio recordings over the synthesised set. An entry whose files are gone leaves the old one in place.
func _add_studio() -> void:
	var studio := _manifest(STUDIO)
	var music: Dictionary = studio.get("music", {})
	for id: String in music:
		var def: Dictionary = music[id]
		var tracks: Array[Dictionary] = []
		for track: Dictionary in def.get("tracks", [def]):
			var file := STUDIO + str(track.get("file", ""))
			if ResourceLoader.exists(file):
				var copy := track.duplicate()
				copy["file"] = file
				tracks.append(copy)
		if not tracks.is_empty():
			def["file"] = tracks[0]["file"]
			def["tracks"] = tracks
			_music[id] = def
	var sfx: Dictionary = studio.get("sfx", {})
	for id: String in sfx:
		var def: Dictionary = sfx[id]
		var files: Array = (def.get("files", []) as Array).map(func(f: String) -> String: return STUDIO + f)
		def["files"] = files.filter(func(f: String) -> bool: return ResourceLoader.exists(f))
		if not (def["files"] as Array).is_empty():
			_sfx[id] = def


func _player(bus: String) -> AudioStreamPlayer:
	var p := AudioStreamPlayer.new()
	p.bus = bus
	add_child(p)
	return p


func has(id: String) -> bool:
	return _sfx.has(id)


## Whether there is music or background sound for this. Some of it exists only as a recording.
func has_music(id: String) -> bool:
	return _music.has(id)


## Plays a sound effect. Repeats within a few frames are dropped so that batches do not roar.
func play(id: String, volume_db := 0.0, at := Vector2.INF) -> void:
	heard.emit(id, at)
	if not _sfx.has(id):
		return
	var now := Time.get_ticks_msec()
	if now - int(_last.get(id, -1000)) < 45:
		return
	_last[id] = now
	var def: Dictionary = _sfx[id]
	var files: Array = def.get("files", [])
	if files.is_empty():
		return
	var stream := _load(str(files.pick_random()), "sfx")
	if stream == null:
		return
	for p in _voices:
		if not p.playing:
			p.stream = stream
			p.volume_db = float(def.get("volume_db", 0.0)) + volume_db
			p.pitch_scale = randf_range(0.97, 1.03)
			p.play()
			return


func _load(file: String, folder: String) -> AudioStream:
	for path: String in [file, "res://assets/audio/" + file, "res://assets/audio/%s/%s" % [folder, file]]:
		if path.begins_with("res://") and ResourceLoader.exists(path):
			return load(path) as AudioStream
	return null


## What the music should fit, most important first. Urgent moods change it at once, the others when the piece is over.
## `asides` are calm pieces for now and then, `{mood: every how many calm pieces}`, those that go first in front. They never follow each other
## and never change whose turn it is among the moods.
func set_mood(moods: Array[String], asides: Dictionary = {}) -> void:
	_asides = asides
	if moods == _wanted:
		return
	_wanted = moods
	if moods.is_empty():
		_urgent = ""
		_track = ""
		_turn = ""
		_clock.stop()
		_fade_out(FADE)
		return
	var urgent := ""
	for mood in moods:
		if mood in URGENT and not _ids(mood).is_empty():
			urgent = mood
			break
	var before := _urgent
	_urgent = urgent
	if urgent == "title":
		_aside_at.clear()  # Another realm may be next, and it introduces itself.
	var worse := not urgent.is_empty() and (before.is_empty() or URGENT.find(urgent) < URGENT.find(before))
	if _track.is_empty() or before == "title" and urgent != before or worse:
		_in_a_row = 0
		_next()
	elif urgent != before and _decks[_deck].playing and _track in _ids(before):
		_lead_out()  # The danger is over: let quiet settle before anything else.


## The ids that suit a mood.
func _ids(mood: String) -> Array[String]:
	var fits: Array[String] = []
	for id: String in _music:
		var m: Variant = (_music[id] as Dictionary).get("mood", "")
		var list: Array = m if m is Array else str(m).split(",")
		if id == mood or mood in list:
			fits.append(id)
	return fits


## Starts the next piece: an aside if one is due, or else whatever is next in line.
func _next() -> void:
	if _stinger.playing:
		_clock.start(2.0)
		return
	var aside := _due()
	var choice := aside if not aside.is_empty() else _in_line()
	if choice.is_empty():
		return
	var track := _pick(choice)
	if track.is_empty():
		return
	if _urgent.is_empty():
		_calm += 1
	if aside.is_empty():
		_in_a_row = _in_a_row + 1 if choice == _turn else 1
		_turn = choice
	else:
		_aside_at[aside] = _calm
	_track = choice
	_begin(track)


## The first mood that has not just had its turn, or the first of all if every one has.
func _in_line() -> String:
	var choice := ""
	for mood in _wanted:
		var fits := _ids(mood)
		if fits.is_empty():
			continue
		var id: String = fits.pick_random()
		if choice.is_empty():
			choice = id
		if _turn not in fits or _in_a_row < int(IN_A_ROW.get(mood, 1)):
			return id
	return choice


## The aside whose time has come, or "".
func _due() -> String:
	if not _urgent.is_empty() or _calm in _aside_at.values():
		return ""
	for id: String in _asides:
		if _music.has(id) and _calm + 1 - int(_aside_at.get(id, -1000)) >= int(_asides[id]):
			return id
	return ""


## One of the longest unheard half of an id's recordings, so that they take fair turns in no fixed order.
func _pick(id: String) -> Dictionary:
	var def: Dictionary = _music[id]
	var tracks: Array = def.get("tracks", [def])
	var age := _age() if tracks.any(func(t: Dictionary) -> bool: return t.has("ages")) else 0
	tracks = tracks.filter(func(t: Dictionary) -> bool:
		var ages: Array = t.get("ages", [0, 99])
		return age >= int(ages[0]) and age <= int(ages[1]))
	if tracks.is_empty():
		return {}
	tracks.shuffle()
	tracks.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(_heard.get(a["file"], -1)) < int(_heard.get(b["file"], -1)))
	return tracks[randi() % ceili(tracks.size() / 2.0)]


## How far our realm has come, counted from 0.
func _age() -> int:
	return 0 if Db.list("ages").is_empty() else Db.age_index(str(ResearchWidget.age_progress()["age"]))


func _begin(track: Dictionary) -> void:
	_file = str(track["file"])
	_pieces += 1
	_heard[_file] = _pieces
	var def: Dictionary = _music[_track]
	var looped := bool(track.get("loop", def.get("loop", false)))
	var stream := _stream(_file, looped, float(track.get("loop_from", 0.0)))
	_clock.stop()
	_decks[1 - _deck].stop()  # Only still sounding when pieces change in quick succession.
	_fade_out(FADE)
	if stream == null:
		_rest()
		return
	_deck = 1 - _deck
	var deck := _decks[_deck]
	deck.stream = stream
	deck.volume_db = -40.0
	deck.play()
	_tween.parallel().tween_property(deck, "volume_db", _usual(), FADE if looped else 0.5)
	if looped and _track != "title":
		_clock.start(maxf(PLAY_FOR, stream.get_length()))


## How loud the current piece should be.
func _usual() -> float:
	return float((_music.get(_track, {}) as Dictionary).get("volume_db", 0.0))


func _fade_out(time: float) -> void:
	for tween: Tween in [_tween, _duck]:
		if tween != null:
			tween.kill()
	_tween = create_tween().set_parallel()
	for deck in _decks:
		if deck.playing:
			_tween.tween_property(deck, "volume_db", -60.0, time)
			_tween.tween_callback(deck.stop).set_delay(time)
	_tween.tween_interval(0.01)


func _lead_out() -> void:
	_fade_out(FADE * 2.0)
	_rest()


func _rest() -> void:
	_clock.start(randf_range(REST.x, REST.y))


func _on_clock() -> void:
	if _decks[_deck].playing and not _stinger.playing and _tween != null and not _tween.is_running():
		_lead_out()
	else:
		_next()


## A short piece of music on top of the current track, which steps back for it, or falls silent for a long one.
func sting(id: String) -> void:
	heard.emit(id, Vector2.INF)
	if not _music.has(id):
		return
	var stream := _music_stream(id)
	if stream == null:
		return
	_stinger.stream = stream
	_stinger.volume_db = float((_music[id] as Dictionary).get("volume_db", 0.0))
	_stinger.play()
	if _decks[_deck].playing:
		var length := stream.get_length()
		_step_back(_usual() - 18.0 if length < 20.0 else -60.0, maxf(0.1, length - 1.0))


## Ends what `sting` started, for when its reason has gone off the screen.
func hush_sting() -> void:
	if not _stinger.playing:
		return
	var t := create_tween()
	t.tween_property(_stinger, "volume_db", -60.0, 1.5)
	t.tween_callback(_stinger.stop)
	if _decks[_deck].playing:
		_step_back(-60.0, 1.5)


func _step_back(volume: float, time: float) -> void:
	if _duck != null:
		_duck.kill()
	var deck := _decks[_deck]
	_duck = create_tween()
	_duck.tween_property(deck, "volume_db", volume, 0.4)
	_duck.tween_interval(time)
	_duck.tween_property(deck, "volume_db", _usual(), 2.0)


## Layers of background sound under the music, `{id: volume offset in dB}`. Anything not listed fades out.
func set_ambience(layers: Dictionary) -> void:
	for id: String in _layers:
		if not layers.has(id):
			_fade_layer(id, -60.0)
	for id: String in layers:
		if _music.has(id):
			_fade_layer(id, float((_music[id] as Dictionary).get("volume_db", 0.0)) + float(layers[id]))


func _fade_layer(id: String, volume: float) -> void:
	if not _layers.has(id):
		var stream := _music_stream(id)
		if stream == null or volume <= -60.0:
			return
		var fresh := _player("Ambience")
		fresh.stream = stream
		fresh.volume_db = -60.0
		_layers[id] = fresh
	var p: AudioStreamPlayer = _layers[id]
	if is_equal_approx(float(p.get_meta("goal", -60.0)), volume):
		return
	p.set_meta("goal", volume)
	if p.has_meta("fade"):
		(p.get_meta("fade") as Tween).kill()
	if not p.playing:
		p.play()
	var t := p.create_tween()
	t.tween_property(p, "volume_db", volume, FADE)
	if volume <= -60.0:
		t.tween_callback(p.stop)
	p.set_meta("fade", t)


func _music_stream(id: String) -> AudioStream:
	var def: Dictionary = _music[id]
	return _stream(str(def.get("file", "")), bool(def.get("loop", false)), float(def.get("loop_from", 0.0)))


## `from` is where a loop goes back to, past an opening that is heard only once.
func _stream(file: String, looped: bool, from: float) -> AudioStream:
	var stream := _load(file, "music")
	if stream is AudioStreamOggVorbis:
		(stream as AudioStreamOggVorbis).loop = looped
		(stream as AudioStreamOggVorbis).loop_offset = from
	return stream


func _on_track_finished(deck: int) -> void:
	if deck == _deck and not _track.is_empty() and _clock.is_stopped():
		_rest()
