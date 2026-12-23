class_name Say
extends RefCounted
## Every text of the interface goes through here, to be said in the language of the player.
##
## The English stands in the scripts as a literal, because that is where `hm-texts` finds it for the translators: whole sentences,
## with names for whatever is put into them. A comment `# translators: ...` on the line above explains what is hard to guess.
## Tables cannot call functions. Write `# translate` above one, and say its texts with `Say.known`. See docs/TRANSLATING.md.

## Where the languages are, one file for each. A new file is a new language.
const FOLDER := "res://lang/"
## The setting that follows the system.
const SYSTEM := ""
# translate "menu of a text field"
const OF_GODOT: Array[String] = ["Cut", "Copy", "Paste", "Select All", "Clear", "Undo", "Redo", "Search", "Emoji & Symbols", "Text Writing Direction",
	"Same as Layout Direction", "Auto-Detect Direction", "Left-to-Right", "Right-to-Left", "Display Control Characters", "Insert Control Character"]

static var _read := false
static var _for_godot: Translation


## A text: `Say.t("{town} has fallen.", {town = name})`. Places that nothing is given for stay, for `Ui.keyed`.
static func t(text: String, with: Dictionary = {}) -> String:
	return Words.t(text, with)


## The same for a text that would be translated differently elsewhere: `Say.c("verb", "Market")`.
static func c(context: String, text: String, with: Dictionary = {}) -> String:
	return Words.c(context, text, with)


## One or many: `Say.n(ships, "{n} ship", "{n} ships")`.
static func n(count: int, one: String, more: String, with: Dictionary = {}) -> String:
	return Words.n(count, one, more, with)


## Both: `Say.cn("fleet", ships, "{n} ship", "{n} ships")`.
static func cn(context: String, count: int, one: String, more: String, with: Dictionary = {}) -> String:
	return Words.cn(context, count, one, more, with)


## Says a text from a table that is marked with `# translate`.
static func known(text: String, with: Dictionary = {}, context := "") -> String:
	return Words.known(text, with, context)


## "wood, stone and clay"
static func words(all: PackedStringArray) -> String:
	return Words.words(all)


## "wood, stone, clay"
static func many(all: PackedStringArray) -> String:
	return Words.many(all)


## Sentences one after the other, with a space between them where the language has one. Empty ones are left out.
static func sentences(all: PackedStringArray) -> String:
	return Words.sentences(all)


## Makes a few words a sentence of their own: "Quite far.".
static func stop(what: String) -> String:
	# translators: a list as a sentence of its own.
	return Say.t("{things}.", {things = what})


## What something is, and what there is to say about it: "Weather: rain".
static func pair(what: Variant, value: Variant) -> String:
	# translators: Any two things. Change the sign, or the space before it, if your language does.
	return Say.c("something and what it is", "{what}: {value}", {what = what, value = value})


## What somebody says, between the quotation marks of the language.
static func quote(words_of: String) -> String:
	# translators: What somebody says or writes. Only the quotation marks change.
	return Say.t("“{text}”", {text = words_of})


## A number with this many decimals.
static func num(value: float, decimals := 0) -> String:
	return Words.num(value, decimals)


## The same with its sign, plus included.
static func signed(value: float, decimals := 0) -> String:
	return Words.signed(value, decimals)


# --- Languages ------------------------------------------------------------------------

## `{code: its own name}`, English first and the others by their names.
static func languages() -> Dictionary:
	_learn()
	var all := Words.languages()
	var codes := all.keys()
	codes.erase("en")
	codes.sort_custom(func(a: String, b: String) -> bool: return str(all[a]).naturalnocasecmp_to(str(all[b])) < 0)
	var out := {"en": all["en"]}
	for code: String in codes:
		out[code] = all[code]
	return out


static func language() -> String:
	return Words.language()


## Whether somebody who grew up with the language in use has checked it, as its file says.
static func checked() -> bool:
	return Words.checked()


## Speaks what the settings say. True if that is another language than before.
static func follow_settings() -> bool:
	_learn()
	var wanted := Settings.text("language")
	if wanted == SYSTEM or not Words.languages().has(wanted) and wanted != "en-XA":
		wanted = of_system(OS.get_locale())
	# Godot breaks lines by the language.
	TranslationServer.set_locale(wanted.replace("-", "_"))
	if wanted == Words.language():
		return false
	Words.speak(wanted)
	_teach_godot()
	return true


## The few words that Godot itself puts on the screen.
static func _teach_godot() -> void:
	if _for_godot != null:
		TranslationServer.remove_translation(_for_godot)
	_for_godot = Translation.new()
	_for_godot.locale = TranslationServer.get_locale()
	for text in OF_GODOT:
		_for_godot.add_message(text, known(text, {}, "menu of a text field"))
	TranslationServer.add_translation(_for_godot)


## The language we have that is nearest to a locale such as "pt_BR" or "zh_Hans_CN": the same one, then the same without the country,
## then another country's, and English if there is none.
static func of_system(locale: String) -> String:
	var have := Words.languages().keys()
	var parts := locale.get_slice(".", 0).get_slice("@", 0).replace("_", "-").split("-")
	while not parts.is_empty():
		var code := "-".join(parts)
		for h: String in have:
			if h.to_lower() == code.to_lower():
				return h
		parts.remove_at(parts.size() - 1)
	var first := locale.replace("-", "_").get_slice("_", 0).to_lower()
	for h: String in have:
		if h.get_slice("-", 0).to_lower() == first:
			return h
	return "en"


static func _learn() -> void:
	if _read:
		return
	_read = true
	for file in DirAccess.get_files_at(FOLDER):
		if file.get_extension() == "po":
			var trouble: String = Words.learn(FileAccess.get_file_as_string(FOLDER + file))
			if not trouble.is_empty():
				push_error("%s: %s" % [file, trouble])
