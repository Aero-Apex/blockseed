#!/usr/bin/env python3
"""Packs dist/blockseed_pack-<version>.hpack from pack/mods.json and the built mod: python3 tools/pack.py"""
import hashlib, json, pathlib, re, zipfile
ROOT = pathlib.Path(__file__).resolve().parent.parent; DIST = ROOT / "dist"
VERSION = "1.0.3"; GAME = "26.4.1"
def ours(id):
    v = re.search(r'^version = "(.+)"', (ROOT / id / "horizon-mod.toml").read_text(), re.M)[1]
    return {"id": id, "version": v, "sha256": hashlib.sha256((DIST / f"{id}-{v}.hmod").read_bytes()).hexdigest()}
mods = [ours(i) for i in ("blockseed", "metaae2", "metapower", "metagear", "metamachines", "metaseeds", "metabees", "metamobs", "metaapotheosis")] + json.loads((ROOT / "pack/mods.json").read_text())
q = json.dumps
out = ["format = 1", 'id = "blockseed_pack"', 'name = "Blockseed: One Block Pack"', f"version = {q(VERSION)}",
       'description = "Start on a single block in an empty sky. 18 phases, 420 quests on a map, six sky islands and ten boss trials lead from grass to machines, bees that bring you diamonds, and the Crown of Creation. Needs the 2026-12-28 nightly or newer."',
       'authors = ["Aero-Apex"]', f"game = {q(GAME)}"]
for m in mods: out += ["", "[[mods]]", f"id = {q(m['id'])}", f"version = {q(m['version'])}", f"sha256 = {q(m['sha256'])}", "on = true"]
target = DIST / f"blockseed_pack-{VERSION}.hpack"
def add(z, name, text):
    i = zipfile.ZipInfo(name, (2026, 12, 27, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16; z.writestr(i, text)
with zipfile.ZipFile(target, "w") as z:
    add(z, "horizon-modpack.toml", "\n".join(out) + "\n")
    # settings the pack starts with: Jade's panel at the left in its dark look
    for f in sorted((ROOT / "pack/overrides").rglob("*")):
        if not f.is_file(): continue
        name = f.relative_to(ROOT / "pack/overrides").as_posix()
        # The launcher refuses a pack that carries anything else.
        if not re.match(r"(options|horizon-graphics|horizon-extras)\.txt$|resourcepacks/[^/]+\.zip$|horizon-mods/\.horizon-mod-data/(%s)/" % "|".join(m["id"] for m in mods), name): raise SystemExit(f"{name}: not allowed in a pack")
        add(z, "overrides/" + name, f.read_text())
print(target.name, len(mods) - 1, "mods and a shader", hashlib.sha256(target.read_bytes()).hexdigest())
