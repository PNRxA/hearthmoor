#!/usr/bin/env python3
"""Collects the licence notices of the crates inside the released programs: python3 tools/licences/build.py [--check]

Writes client.txt and server.txt beside this file, to be shipped with the game and the server. They are committed, so that
exports and the Docker build need neither Python nor the sources of the crates. With --check nothing is written, and it
fails if they are out of date. Run it after any change to Cargo.lock. What the game takes from Godot is added by
scripts/export.sh.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PROGRAMS = {"client": ("hm-client", "game"), "server": ("hm-server", "server")}
# Everything releases and the Docker image are built for.
TARGETS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
]
NOTICE = re.compile(r"(licen[cs]e|copying|copyright|notice)", re.I)
RULE = "=" * 80

# Part of every Rust program, but not a crate that Cargo knows about.
STD = """The Rust standard library
Licence: MIT OR Apache-2.0
Source: https://github.com/rust-lang/rust
It contains code from other projects under the same and similar licences, listed in COPYRIGHT-library.html of every
Rust distribution.

Copyright (c) The Rust Project Contributors
"""
# The MPL asks for the place of the source, not for its own text. The crates come without a licence file.
MPL = """These libraries are used unchanged, under the Mozilla Public License 2.0. You can get their source code from the addresses
above, and the licence from https://mozilla.org/MPL/2.0/."""
# Crates under the MIT licence that forgot to bring it, with the first line that it has where they are developed.
FORGOTTEN = {
    **dict.fromkeys(["iroh", "iroh-base", "iroh-dns", "iroh-relay"], "Copyright 2025 N0, INC."),
    **dict.fromkeys(["netwatch", "portmapper"], "Copyright 2023 N0, INC."),
    **dict.fromkeys(
        ["block2", "dispatch2", "objc2", "objc2-core-foundation", "objc2-encode", "objc2-system-configuration"],
        "Copyright 2026 Mads Marquart",
    ),
}


def cargo(*args):
    return subprocess.run(["cargo", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def linked(package):
    """(name, version) of all crates that end up in the binary, on any platform. Macros and build scripts do not."""
    crates = set()
    for target in TARGETS:
        tree = cargo(
            "tree", "--locked", "-p", package, "--target", target, "-e", "normal,no-proc-macro", "--prefix", "none", "-f", "{p}"
        )
        crates |= {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    return sorted((name, version.removeprefix("v")) for name, version in crates)


def notices(crate):
    """The texts that must go along with a crate."""
    folder = Path(crate["manifest_path"]).parent
    top = sorted(p for p in folder.iterdir() if p.is_file() and NOTICE.search(p.name))
    if "OR" in crate["license"] and "AND" not in crate["license"]:
        # A choice of licences. We take MIT, which is the shortest.
        mit = [p for p in top if re.search(r"mit|copyright|notice", p.name, re.I)]
        if any("mit" in p.name.lower() for p in mit):
            return [text(p) for p in mit]
    # Code taken over from other projects has its own files further down.
    return [text(p) for p in sorted(folder.rglob("*")) if p.is_file() and re.match(NOTICE, p.name) and p.suffix != ".rs"]


def source(crate):
    where = crate["source"]
    if where.startswith("git+"):
        # git+https://host/project?tag=v1#commit
        return where.removeprefix("git+").split("?")[0] + "/tree/" + where.split("#")[1]
    return f"https://crates.io/crates/{crate['name']}/{crate['version']}"


def text(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(line.rstrip() for line in lines).strip("\n")


def render(package, what, crates):
    mit = next(t for c in crates.values() if c["name"] == "tokio" for t in notices(c))
    grant = mit[mit.index("Permission is hereby granted") :]
    # Crates of one project mostly share their texts, which are then printed once.
    groups = {}
    for key in linked(package):
        crate = crates[key]
        if crate["source"] is None:
            continue  # our own
        texts = [MPL] if crate["license"] == "MPL-2.0" else notices(crate)
        if crate["name"] in FORGOTTEN:
            texts.insert(0, f"{FORGOTTEN[crate['name']]}\n\n{grant}")
        # Some bring only the licence of what they have taken over from others.
        elif "MIT" in crate["license"] and not re.search("permission is hereby granted|apache license", " ".join(texts), re.I):
            texts = []
        if not texts:
            sys.exit(f"{crate['name']} {crate['version']} ({crate['license']}) has no licence file, handle it in {__file__}")
        groups.setdefault(tuple(texts), []).append(crate)

    parts = [
        f"The Hearthmoor {what} contains the following software by others. Each part is under its own licence, given below it.\n",
        STD + "\n" + grant,
    ]
    for texts, group in groups.items():
        head = [
            f"{c['name']} {c['version']}\nLicence: {c['license']}\nSource: {source(c)}"
            for c in group
        ]
        parts.append("\n\n".join([*head, *texts]))
    return f"\n\n{RULE}\n\n".join(p.strip("\n") for p in parts) + "\n"


def main():
    cargo("fetch", "--locked")
    metadata = json.loads(cargo("metadata", "--locked", "--format-version", "1"))
    crates = {(p["name"], p["version"]): p for p in metadata["packages"]}
    stale = []
    for name, (package, what) in PROGRAMS.items():
        path = HERE / f"{name}.txt"
        new = render(package, what, crates).encode()
        if "--check" not in sys.argv:
            path.write_bytes(new)
        elif not path.exists() or path.read_bytes() != new:
            stale.append(path.name)
    if stale:
        sys.exit(f"out of date: {', '.join(stale)}. Run python3 tools/licences/build.py and commit the result.")


if __name__ == "__main__":
    main()
