class_name CardFlow
extends Container
## Cards side by side, as many as fit without getting narrower than `card`, all equally wide. Each row is as high as its
## highest card. Unlike a grid it never asks for more width than one card, so it cannot push its window off the screen.

const GAP := 6.0

## How wide a card wants to be, and how many may stand in a row.
var card := 200.0
var most := 3
## Of the last layout.
var columns := 1
var _tall := 0.0


func _init(card_width := 200.0, most_columns := 3) -> void:
	card = card_width
	most = most_columns
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	size_flags_horizontal = Control.SIZE_EXPAND_FILL


func _notification(what: int) -> void:
	if what == NOTIFICATION_SORT_CHILDREN:
		var tall := _place(true)
		if not is_equal_approx(tall, _tall):
			_tall = tall
			update_minimum_size.call_deferred()


func _cards() -> Array[Control]:
	var out: Array[Control] = []
	for n in get_children():
		if n is Control and (n as Control).visible and not n.is_queued_for_deletion():
			out.append(n as Control)
	return out


## Lays the cards out, or only finds out how high they would be.
func _place(really: bool) -> float:
	var all := _cards()
	if all.is_empty():
		return 0.0
	columns = clampi(int((size.x + GAP) / (card + GAP)), 1, most)
	var w := floorf((size.x - GAP * (columns - 1)) / columns)
	var y := 0.0
	for i in range(0, all.size(), columns):
		var row := all.slice(i, i + columns)
		var h := 0.0
		for c in row:
			h = maxf(h, c.get_combined_minimum_size().y)
		if really:
			for k in row.size():
				fit_child_in_rect(row[k], Rect2(k * (w + GAP), y, w, h))
		y += h + GAP
	return y - GAP


func _get_minimum_size() -> Vector2:
	var wide := 0.0
	for c in _cards():
		wide = maxf(wide, minf(card, c.get_combined_minimum_size().x))
	return Vector2(wide, _place(false) if size.x > 0.0 else 0.0)
