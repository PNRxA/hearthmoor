extends Node
## Music and sound effects from res://assets/audio/manifest.json. Autoload `Sound`. Missing files are silent.
## What res://assets/audio_studio has takes the place of the synthesised sound of the same id. It may be missing.

const FOLDER := "res://assets/audio/"
const STUDIO := "res://assets/audio_studio/"
const FADE := 3.0
const VOICES := 12

var _sfx: Dictionary = {}
var _music: Dictionary = {}
var _voices: Array[AudioStreamPlayer] = []
var _decks: Array[AudioStreamPlayer] = []
var _deck := 0
var _track := ""
var _wanted: Array[String] = []
var _last: Dictionary = {}
var _tween: Tween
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
		def["file"] = STUDIO + str(def.get("file", ""))
		if ResourceLoader.exists(str(def["file"])):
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


## Plays a sound effect. Repeats within a few frames are dropped so that batches do not roar.
func play(id: String, volume_db := 0.0) -> void:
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


## Picks a track whose mood matches the first of `moods` that has any. Keeps playing if the current one still fits.
func set_mood(moods: Array[String]) -> void:
	if moods == _wanted:
		return
	_wanted = moods
	_choose(false)


func _choose(force_new: bool) -> void:
	for mood in _wanted:
		var fits: Array[String] = []
		for id: String in _music:
			var m: Variant = (_music[id] as Dictionary).get("mood", "")
			var list: Array = m if m is Array else str(m).split(",")
			if id == mood or mood in list:
				fits.append(id)
		if fits.is_empty():
			continue
		if _track in fits and not force_new:
			return
		if fits.size() > 1:
			fits.erase(_track)
		_start(fits.pick_random() as String)
		return
	if _wanted.is_empty():
		_start("")


func _start(id: String) -> void:
	var old := _decks[_deck]
	var same := old.playing and not id.is_empty() and _file(id) == _file(_track)
	_track = id
	if same:  # Two ids share this recording, so it simply plays on.
		return
	_deck = 1 - _deck
	var new := _decks[_deck]
	if _tween != null:
		_tween.kill()
	_tween = create_tween().set_parallel()
	_tween.tween_property(old, "volume_db", -60.0, FADE)
	_tween.chain().tween_callback(old.stop)
	if id.is_empty():
		return
	var def: Dictionary = _music[id]
	var stream := _music_stream(id)
	if stream == null:
		return
	new.stream = stream
	new.volume_db = -40.0
	new.play()
	_tween.parallel().tween_property(new, "volume_db", float(def.get("volume_db", 0.0)), FADE)


func _file(id: String) -> String:
	return str((_music.get(id, {}) as Dictionary).get("file", ""))


## A short piece of music on top of the current track, which steps back for it.
func sting(id: String) -> void:
	if not _music.has(id):
		return
	var def: Dictionary = _music[id]
	_stinger.stream = _music_stream(id)
	if _stinger.stream == null:
		return
	_stinger.volume_db = float(def.get("volume_db", 0.0))
	_stinger.play()
	if not _music.has(_track):
		return
	var deck := _decks[_deck]
	var usual := float((_music[_track] as Dictionary).get("volume_db", 0.0))
	var t := create_tween()
	t.tween_property(deck, "volume_db", usual - 18.0, 0.4)
	t.tween_interval(maxf(0.1, _stinger.stream.get_length() - 1.0))
	t.tween_property(deck, "volume_db", usual, 2.0)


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
	var stream := _load(str(def.get("file", "")), "music")
	if stream is AudioStreamOggVorbis:
		(stream as AudioStreamOggVorbis).loop = bool(def.get("loop", false))
		# Past an opening that is heard only once.
		(stream as AudioStreamOggVorbis).loop_offset = float(def.get("loop_from", 0.0))
	return stream


func _on_track_finished(deck: int) -> void:
	if deck != _deck or _track.is_empty():
		return
	await get_tree().create_timer(randf_range(4.0, 14.0)).timeout
	if not _decks[_deck].playing:
		_choose(true)
