# Interface art

Everything here is generated. Colours come only from `tools/art/palette.py`; nothing is painted by hand outside the scripts.

```
python3 tools/art/build.py ui title   # both interface atlases and game/icon.png
python3 tools/art/ui_fonts.py         # re-download and refit the fonts (needs `pip install fonttools`)
```

| file | holds |
|---|---|
| `atlas_ui.py` | builds the `ui` atlas and `game/icon.png`; fails if an id in `crates/content` has no icon |
| `atlas_title.py` | builds the `title` atlas |
| `ui_kit.py` | `Pix` (exact colours) and `Icon` (draw in materials; light, shade and ink outline are added) |
| `ui_panels.py` | nine-patches |
| `ui_icons_*.py`, `ui_parts.py` | icons by theme, and the swords, houses and flames they share |
| `ui_glyphs.py`, `ui_crests.py`, `ui_portraits.py`, `ui_governors.py`, `ui_agents.py`, `ui_scenes*.py`, `ui_logo.py`, `ui_cursors.py` | the larger pieces |

The `ui` atlas is drawn at 1x and exported at 2x nearest, so **one art pixel is two screen pixels**. Draw it at scale 1
on a 1280x720 canvas and at whole multiples elsewhere. All sizes and margins below are in exported pixels, as in `ui.json`.

## Fonts

In `game/assets/fonts`, all under the SIL Open Font License (`<font>-OFL.txt` beside each). Import settings turn off
antialiasing, hinting and subpixel positioning; sizes other than these multiples will look uneven.

| file | from | crisp sizes | use |
|---|---|---|---|
| `HearthmoorBody.ttf` | Jersey 10 | **16**, 32, 48 | body text, tooltips, every number |
| `HearthmoorHeading.ttf` | Jersey 15 | **24**, 48 | window titles, buttons, HUD values that need weight |
| `HearthmoorDisplay.ttf` | Jacquard 24 | **40**, 80 | blackletter for big moments: age banners, dilemma titles, menu |
| `HearthmoorSC.ttf` | Fusion Pixel 12px, Simplified Chinese | **16**, 32 | Chinese signs, behind Body |
| `HearthmoorJP.ttf` | Fusion Pixel 12px, Japanese | **16**, 32 | Japanese signs, behind Body |
| `PixelifySans.ttf` | Pixelify Sans, untouched | 11, 22, 33 | alternative heading; its B reads as G and its 5 as S, so avoid it for numbers |

The first three are the originals with only units-per-em changed (and renamed), which moves their crisp sizes to whole numbers.
Body and Heading also got Cyrillic letters, which `tools/art/ui_cyrillic.py` draws in the manner of their Latin ones. Display has none: great titles
use Heading in languages it lacks letters for (`ThemeBuilder`). In headings the Chinese and Japanese fonts are scaled to two screen pixels
for each of their own, which `ThemeBuilder.for_headings` does. `cargo test -p hm-texts` checks that the letters of all languages are there.
Use 16 and 32, never 20. Text colours: ink `1f1b2e` or wood `3a2430` on parchment and cards; ivory `fcf8e8` on wood, dark panels,
ribbons and buttons; gold `fbdf6b` for tooltip titles.

## Nine-patches: `panel/<name>`

Frames carry `l,t,r,b`. Sprites with `"tile": true` have a textured centre: set both axes to *tile*. All others are flat along
their edges and look the same stretched or tiled. Margins of 0 mean a fixed-size sprite.

| ids | notes |
|---|---|
| `wood` | outer window frame with brass corners. Keep content 32 px in, or lay `parchment` 28 px in |
| `parchment`, `parchment_inset` | page inside a wood frame; sunken area on a page |
| `dark`, `tooltip`, `inset` | HUD strip; tooltip; sunken area on wood |
| `title_ribbon` | red ribbon, 44 px tall; let it overlap the top of a `wood` frame. Text centre is 19 px from the top |
| `card`, `card_hover`, `card_selected`, `card_locked` | choices on parchment |
| `button`, `_hover`, `_pressed`, `_disabled`, `_toggled` | the face drops 4 px when pressed or toggled: add 4 px to the content's top margin |
| `button_primary`, `_hover`, `_pressed`, `_disabled` | the one main action of a window |
| `tab`, `tab_active` | overlap the page below by 4 px |
| `slot`, `slot_hover` | icon slots; a 32 px icon fits a 48 px slot |
| `bar_bg`, `bar_fill_green/gold/red/blue/violet` | same height (16 px); draw the fill over the background at `max(10, value * width)` |
| `scroll_track`, `scroll_grab`, `scroll_grab_hover`, `slider_track`, `slider_grab`* | *fixed size |
| `input`, `input_focus`, `checkbox_on`*, `checkbox_off`* | *fixed size |
| `minimap_frame` | transparent centre |
| `focus` | frame around whatever has the focus of a gamepad, transparent centre |
| `highlight` | golden corners around something that wants attention, transparent centre |
| `notice_info/good/warning/danger/epic` | dark strip with a coloured band on the left |
| `divider` | horizontal rule, stretches between its ornaments |
| `flourish`*, `seal`* | ornaments, fixed size |

## Icons

32x32 exported (16x16 art), with an ink outline, for parchment and wood alike.

`icon/<category>/<id>` for content, one per id in `crates/content`:
`resource, building, unit, class, tech, branch, policy, service, culture, age, season, weather, tax, terrain, feature, poi, category, dilemma, trait, plea, focus, project, deed, faith, tenet, faith_stance, mission, nature, fame,
scenario, medal, map, temperament, might, pace, wildness, hazard, legend, legend_fate, beast, trouble, cover,
calling, craft, knack, kit, slot, quest, relic`,
plus `relation` (`war, neutral, non_aggression, allied`) and `effect` (the `Effect` variants in snake case: `food_output`, `gold_income`, ...).

`icon/<id>` for verbs and status:

- realm: `population housing workers builders happiness happy neutral unhappy angry health knowledge culture score land wealth might wonders upkeep storage protected fertility growth`
- the wild: `wild aid tracks`
- the road: `heroes expedition`
- people: `folk family friends feud heart tomb statue gazette pin`
- rulers: `crown human steward ai fallen host co_rule players governor prestige laurel faith agent captive`
- diplomacy: `war peace alliance pact trade gift offer opinion`
- windows: `chat settings menu research diplomacy policy build market objectives festival dilemma town save trash copy search star info warning danger good epic help exit sound music mute`
- time: `pause play slow fast faster time`
- `pad/<brand>/<button>`: buttons of controllers, for `xbox playstation nintendo deck`, named by place: `south east west north l1 r1 l2 r2 l3 r3 up down
  left right dpad lstick rstick back start guide misc p1 p2 p3 p4 touch`
- building tools: `road bridge demolish wall repair priority grid overlay rotate`
- orders: `move attack stop defend aggressive hold explore found_town disband rally train route embark disembark ship`
- stats: `armor range speed vision`
- the workshop, `icon/workshop/<id>`: what players make (`bench map scenario mod`), tools (`ground fill raise lower river clear start undo redo take_in give_away`) and
  ways to mirror (`none left_right top_bottom both turned quarters`)
- small controls: `close check cross lock unlock arrow_up arrow_down arrow_left arrow_right plus minus edit home here zoom_in zoom_out eye ping unknown`

Aliases for stances match `Stance`: `aggressive`, `defend`, `hold`.

## Larger pieces

| id | size | notes |
|---|---|---|
| `crest/<culture>` | 64x64 | banner shield in TEAM key colours; draw with the banner shader |
| `portrait/<culture>` | 96x96 | leader, opaque background |
| `portrait/governor_<n>` | 96x96 | 24 governors, `GOVERNOR_FACES` in `crates/content/src/governor.rs` |
| `portrait/folk_<n>` | 96x96 | ordinary people: three for each of `LOOKS` in `crates/content/src/folk.rs`, as a child, grown up and old, from `ui_folk.py` |
| `portrait/agent_<n>` | 96x96 | 8 agents, `AGENT_FACES` in `crates/content/src/agent.rs` |
| `portrait/adviser` | 96x96 | Mistress Quill of the guided first game |
| `dilemma/<id>`, `scenario/<id>` | 192x128 | vignette, opaque; frame it with `inset` |
| `scene/<id>` in the atlas `scenes` | 192x128 | vignette of an expedition, from `ui_scenes_heroes.py`; `Heroes.vignette(id)` frames it |
| `cursor/<name>` | 32x32 | `default pointer grab build demolish attack move target forbidden`; `ox, oy` is the hotspot |
| `logo` | 476x148 | transparent; flame, ivy and sparks included |

`game/icon.png` is the 128x128 application icon.

## Title backdrop: atlas `title`

Drawn and exported at **1x**, 480x270; show at 3x (1440x810 covers 1280x720, centre it and anchor the bottom).
Back to front: `title/sky`, `title/mountains`, `title/hills`, `title/town`, `title/foreground`. Every layer tiles horizontally, so draw it
twice and scroll by parallax, slower the further back. The bottom of each layer is filled, so nearer ones may also shift up or down a little. `title/campfire` is a flame animation whose `at: [x, y]` is its top-left corner in the foreground layer.
