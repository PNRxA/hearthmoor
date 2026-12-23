class_name EditorHelp
extends Win
## How to draw a map, for the mouse or for the gamepad.

# translate lines
const MOUSE := "Hold the left button and move to paint. Right click takes up whatever lies there, to put down more of it.\n{slot_1} to {slot_10} pick a tool, {speed_up} and {speed_down} change the size of the brush.\nCtrl + Z undoes, Ctrl + Y does it again, Ctrl + S saves.\n{home} flies from one starting place to the next. The wheel looks closer or further away."
# translate lines
const PAD := "{cam} moves the brackets. Hold {pad_select} to paint. {pad_order} takes up whatever lies there, to put down more of it.\n{pad_build} goes to the tools, {focus_hud} moves by single tiles, and so do the others beside it.\nHold {pad_wheel} for a wheel of tools, {pad_box} for the size of the brush, {pad_windows} for everything else.\n{pad_prev_town} undoes, {pad_next_town} does it again. {home} flies from one starting place to the next."
# translate lines
const REST := "---\n[i workshop/start] Every realm needs a starting place: three by three tiles of open ground, not too near to the next one. The first is where you begin.\n[i workshop/river] Rivers run from where you press to where you let go. Nobody can walk through water, but roads cross the shallows as bridges.\n[i workshop/left_right] With a mirror, everything you do happens on the other side as well, which makes a map fair.\n[i poi/raider_camp] Camps and sites can be left out. A world without any is a quiet one.\n---\n[i check] The list on the right says what still stands in the way, and what could be better. <<Click|Press>> a line to fly there.\n[i play] Try it out starts a world at once. Nothing of it is kept, and you come back to your map."


var _text := Ui.vbox(9)


func _init() -> void:
	super(Say.t("How to draw a map"), Vector2(720, 460))


func build() -> void:
	body.add_child(Ui.scroll(_text))
	_fill()
	Pad.changed.connect(_fill)


func _fill() -> void:
	Rich.fill_blocks(_text, Ui.keyed(Ui.known_lines((PAD if Pad.on else MOUSE) + "\n" + REST)))
