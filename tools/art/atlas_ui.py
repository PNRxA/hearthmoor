"""The interface atlas: panels, icons, crests, portraits, dilemma scenes, cursors and the logo. Exported at 2x."""

import re
from pathlib import Path

import ui_agents
import ui_crests
import ui_cursors
import ui_folk
import ui_glyphs
import ui_governors
import ui_icons_belief
import ui_icons_editor
import ui_icons_folk
import ui_icons_goods
import ui_icons_heroes
import ui_icons_ideas
import ui_icons_life
import ui_icons_sea
import ui_icons_trials
import ui_icons_verbs
import ui_icons_wild
import ui_icons_works
import ui_logo
import ui_panels
import ui_portraits
import ui_scenes
import ui_scenes_belief
import ui_scenes_folk
import ui_scenes_more
import ui_scenes_trials
import ui_scenes_wild
from lib import Atlas
from ui_kit import scale2

CONTENT = Path(__file__).resolve().parents[2] / "crates" / "content" / "src"
APP_ICON = CONTENT.parents[2] / "game" / "icon.png"
# Rust enum in hm-content -> icon category.
CATEGORIES = {
    "Resource": "resource", "BuildingKind": "building", "UnitKind": "unit", "UnitClass": "class", "Tech": "tech", "TechBranch": "branch",
    "Policy": "policy", "Service": "service", "Culture": "culture", "Age": "age", "Season": "season", "Weather": "weather", "TaxRate": "tax",
    "Terrain": "terrain", "Feature": "feature", "PoiKind": "poi", "BuildCategory": "category", "Dilemma": "dilemma",
    "GovernorTrait": "trait", "Plea": "plea", "Focus": "focus", "Project": "project", "Deed": "deed",
    "Faith": "faith", "Tenet": "tenet", "FaithStance": "faith_stance", "Mission": "mission",
    "Nature": "nature", "Fame": "fame",
    "Wildness": "wildness", "Cover": "cover", "Hazard": "hazard", "Trouble": "trouble", "Beast": "beast", "Legend": "legend", "LegendFate": "legend_fate",
    "Scenario": "scenario", "Medal": "medal", "MapKind": "map", "Temperament": "temperament", "RaiderMight": "might", "Pace": "pace",
    "Craft": "craft", "Calling": "calling", "Knack": "knack", "Kit": "kit", "Slot": "slot", "Relic": "relic", "Quest": "quest",
}

# These have a vignette instead, in the atlas `scenes`.
PICTURED = ("Scene",)


def content_ids():
    """{category: [ids]} read from the `kinds!` tables, so new content without art fails the build."""
    text = "\n".join(p.read_text() for p in sorted(CONTENT.rglob("*.rs")) if p.name != "macros.rs")
    out = {}
    for name, body in re.findall(r"kinds! \{\s*(?:(?:///|#\[)[^\n]*\n\s*)*(\w+)(?: in \"[^\"]*\")? \{(.*?)\n    \}", text, re.S):
        if name in PICTURED:
            continue
        out[CATEGORIES[name]] = re.findall(r'\w+ = "(\w+)",', body)
    return out


def icons():
    """{sprite id: Icon}"""
    out = {}
    for module in (ui_icons_goods, ui_icons_works, ui_icons_ideas, ui_icons_verbs, ui_icons_sea, ui_icons_life, ui_icons_belief, ui_icons_folk, ui_icons_trials, ui_icons_wild, ui_icons_editor, ui_icons_heroes):
        for category, group in module.all_icons().items():
            for name, icon in group.items():
                out[f"icon/{category}/{name}" if category else f"icon/{name}"] = icon
    missing = [f"icon/{c}/{i}" for c, ids in content_ids().items() for i in ids if f"icon/{c}/{i}" not in out]
    assert not missing, f"content without an icon: {missing}"
    return out


def build():
    atlas = Atlas("ui")
    ui_panels.add_all(atlas)
    for name, icon in icons().items():
        atlas.add(name, scale2(icon.image()))
    for module in (ui_crests, ui_portraits, ui_governors, ui_agents, ui_folk, ui_scenes, ui_scenes_more, ui_scenes_belief, ui_scenes_folk, ui_scenes_trials, ui_scenes_wild, ui_cursors, ui_glyphs):
        module.add_all(atlas, scale2)
    atlas.add("logo", scale2(ui_logo.logo().img))
    atlas.save()
    scale2(ui_logo.app_icon().img).save(APP_ICON, optimize=True)
