#!/usr/bin/env python3
"""Packs dist/blockseed_pack-<version>.hpack from pack/mods.json and the built mod: python3 tools/pack.py"""
import hashlib, json, pathlib, re, zipfile
ROOT = pathlib.Path(__file__).resolve().parent.parent; DIST = ROOT / "dist"
VERSION = "1.0.0"; GAME = "26.4.1"
mod = re.search(r'^version = "(.+)"', (ROOT / "blockseed/horizon-mod.toml").read_text(), re.M)[1]
own = DIST / f"blockseed-{mod}.hmod"
mods = [{"id": "blockseed", "version": mod, "sha256": hashlib.sha256(own.read_bytes()).hexdigest()}] + json.loads((ROOT / "pack/mods.json").read_text())
q = json.dumps
out = ["format = 1", 'id = "blockseed_pack"', 'name = "Blockseed: One Block Pack"', f"version = {q(VERSION)}",
       'description = "Start on a single block in an empty sky and grow it into powered machines, storage networks and giant crafting tables."',
       'authors = ["Aero-Apex"]', f"game = {q(GAME)}"]
for m in mods: out += ["", "[[mods]]", f"id = {q(m['id'])}", f"version = {q(m['version'])}", f"sha256 = {q(m['sha256'])}", "on = true"]
target = DIST / f"blockseed_pack-{VERSION}.hpack"
def add(z, name, text):
    i = zipfile.ZipInfo(name, (2026, 12, 27, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16; z.writestr(i, text)
with zipfile.ZipFile(target, "w") as z:
    add(z, "horizon-modpack.toml", "\n".join(out) + "\n")
    # settings the pack starts with: the block info panel sits below the phase bar
    for f in sorted((ROOT / "pack/overrides").rglob("*")):
        if f.is_file(): add(z, "overrides/" + f.relative_to(ROOT / "pack/overrides").as_posix(), f.read_text())
print(target.name, len(mods), "mods", hashlib.sha256(target.read_bytes()).hexdigest())
