"""Every building sprite: `b/<building>` with night overlays, smoke points, scaffolds and rubble."""

import buildings_civic
import buildings_houses
import buildings_military
import buildings_sea
import buildings_sites
import buildings_wild
import buildings_wonders
import buildings_work
import lib


def build():
    a = lib.Atlas("buildings")
    for m in (buildings_houses, buildings_civic, buildings_work, buildings_military, buildings_sea, buildings_wonders, buildings_sites, buildings_wild):
        m.add(a)
    a.save()
