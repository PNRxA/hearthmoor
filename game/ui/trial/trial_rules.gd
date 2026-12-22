class_name TrialRules
extends Win
## The rules of the scenario being played, for those who skipped them.

var _t: Dictionary


func _init(t: Dictionary) -> void:
	_t = t
	super(str(Trials.def(str(t["scenario"]))["name"]), Vector2(560, 440))


func build() -> void:
	var d := Trials.def(str(_t["scenario"]))
	var v := Ui.vbox(8)
	v.add_child(Trials.picture(str(_t["scenario"])))
	for p: Array in [["objectives", "goal"], ["star", "twist"], ["info", "hint"]]:
		v.add_child(ScenarioWin._point(str(p[0]), str(d[p[1]])))
	v.add_child(ScenarioWin.medals(d, Trials.MEDALS.find(str(_t["medal"]))))
	body.add_child(Ui.scroll(v))
