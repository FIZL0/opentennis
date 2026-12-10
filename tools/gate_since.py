#!/usr/bin/env python3
"""C55: which workspace packages a merge's gate has to test: tools/gate_since.py BASE.
Prints the packages changed since BASE plus every workspace package that depends on them (cargo metadata), one per
line; prints nothing when only files no package builds from changed (docs, plan, research); prints FULL when a change
can reach every package (Cargo.lock, root manifest, toolchain, the gate's own scripts) or sits outside every package."""
import fnmatch
import json
import subprocess
import sys

# files that never change what cargo builds or tests
IGNORED = ["*.md", "plan/*", "research/*", "docs/*", "LICENSE*", ".github/*", "tools/*", "!tools/check.sh",
           "!tools/gate.sh", "!tools/gate_since.py", "!tools/webcheck.sh", "!tools/slot.sh"]
ALWAYS_FULL = ["Cargo.lock", "Cargo.toml", "rust-toolchain*", ".cargo/*", "tools/check.sh", "tools/gate.sh",
               "tools/gate_since.py", "tools/webcheck.sh", "tools/slot.sh", "runner.toml", "clippy.toml", "deny.toml"]


def ignored(f):
    hit = False
    for p in IGNORED:
        if p.startswith("!"):
            if fnmatch.fnmatch(f, p[1:]):
                return False
        elif fnmatch.fnmatch(f, p):
            hit = True
    return hit


def main(base):
    files = subprocess.run(["git", "diff", "--name-only", base, "HEAD"], capture_output=True, text=True,
                           check=True).stdout.split()
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--offline"],
                                     capture_output=True, text=True, check=True).stdout)
    root = meta["workspace_root"].rstrip("/") + "/"
    members = set(meta["workspace_members"])
    pkgs = {p["id"]: p for p in meta["packages"] if p["id"] in members}
    dirs = {i: p["manifest_path"][len(root):].rsplit("/", 1)[0] if "/" in p["manifest_path"][len(root):] else ""
            for i, p in pkgs.items()}
    changed = set()
    for f in files:
        if any(fnmatch.fnmatch(f, p) for p in ALWAYS_FULL):
            print("FULL")
            return
        owners = [i for i, d in dirs.items() if d and f.startswith(d + "/")]
        if owners:
            changed.add(max(owners, key=lambda i: len(dirs[i])))
        elif not ignored(f):
            print("FULL")
            return
    rdeps = {i: set() for i in pkgs}
    for n in meta["resolve"]["nodes"]:
        if n["id"] in pkgs:
            for d in n["deps"]:
                if d["pkg"] in pkgs:
                    rdeps[d["pkg"]].add(n["id"])
    todo, seen = list(changed), set(changed)
    while todo:
        for r in rdeps[todo.pop()]:
            if r not in seen:
                seen.add(r)
                todo.append(r)
    for name in sorted(pkgs[i]["name"] for i in seen):
        print(name)


main(sys.argv[1])
