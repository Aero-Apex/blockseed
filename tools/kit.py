#!/usr/bin/env python3
"""Copies what all Meta mods share from metakit/ into each of them: python3 tools/kit.py"""
import pathlib, shutil
ROOT = pathlib.Path(__file__).resolve().parent.parent
MODS = ["metamachines", "metabees", "metamobs", "metaapotheosis"]
if __name__ == "__main__":
    for m in MODS:
        if (ROOT / m / "src").is_dir():
            for f in ("kit.rs", "base.rs", "screen.rs"): shutil.copy(ROOT / "metakit" / f, ROOT / m / "src" / f)
    print("kit copied into", [m for m in MODS if (ROOT / m / "src").is_dir()])
