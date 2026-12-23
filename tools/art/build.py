"""Regenerates every atlas: python3 tools/art/build.py [name ...]"""

import importlib
import json
import sys
from concurrent.futures import ProcessPoolExecutor

import lib
import palette as P

ATLASES = ["terrain", "features", "buildings", "units", "fx", "nature", "ui", "title", "scenes"]


def run(name):
    importlib.import_module(f"atlas_{name}").build()


def main():
    names = sys.argv[1:] or ATLASES
    lib.OUT.mkdir(parents=True, exist_ok=True)
    data = {
        "team": ["%02x%02x%02x" % c[:3] for c in P.TEAM],
        "banners": [{"id": k, "ramp": ["%02x%02x%02x" % c[:3] for c in v]} for k, v in P.BANNERS.items()],
        "banners_safe": [{"id": k, "ramp": ["%02x%02x%02x" % c[:3] for c in v]} for k, v in P.SAFE_BANNERS.items()],
    }
    (lib.OUT / "palette.json").write_text(json.dumps(data, indent=1) + "\n")
    with ProcessPoolExecutor() as pool:
        list(pool.map(run, names))


if __name__ == "__main__":
    main()
