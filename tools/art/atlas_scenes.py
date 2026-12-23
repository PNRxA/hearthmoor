"""Atlas `scenes`: the vignettes of expeditions, `scene/<id>`. Exported at 2x, and apart from `ui`, which has little room left."""

import ui_scenes_heroes
from lib import Atlas
from ui_kit import scale2


def build():
    atlas = Atlas("scenes")
    ui_scenes_heroes.add_all(atlas, scale2)
    missing = [s for s in ui_scenes_heroes.ids() if f"scene/{s}" not in atlas.sprites]
    assert not missing, f"scenes without a vignette: {missing}"
    atlas.save()
