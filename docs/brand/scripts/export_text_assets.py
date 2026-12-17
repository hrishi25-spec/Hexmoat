#!/usr/bin/env python3
"""Outline live text in logo and banner sources, then export PNGs. Requires Inkscape and Fontconfig."""
from pathlib import Path
import shutil, subprocess, sys, tempfile
from xml.etree import ElementTree as ET
ROOT = Path(__file__).resolve().parents[1]
FAMILIES = {"Space Grotesk": ("Regular", "SemiBold", "Bold"), "Plus Jakarta Sans": ("Regular", "Medium"), "JetBrains Mono": ("Regular", "Medium")}
for tool in ("inkscape", "fc-match"):
    if not shutil.which(tool):
        sys.exit(f"Missing required tool: {tool}")
for family, styles in FAMILIES.items():
    for style in styles:
        result = subprocess.check_output(["fc-match", "-f", "%{family}", f"{family}:style={style}"], text=True)
        if family.casefold() not in [s.strip().casefold() for s in result.split(",")]:
            sys.exit(f"Missing font family: {family} (requested {style}; matched {result}). No exports created.")
print("Font families found. Verify exact installed weights/versions before release.")
files = [p for p in sorted((ROOT/"logos").glob("*.svg")) if not p.name.startswith("symbol-")] + sorted((ROOT/"banners").glob("*.svg"))
with tempfile.TemporaryDirectory() as d:
    tmp = Path(d)
    for source in files:
        target = tmp/source.parent.name/source.name
        target.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["inkscape", str(source), "--export-text-to-path", "--export-plain-svg", f"--export-filename={target}"], check=True)
        if not target.exists() or any(n.tag.rsplit("}",1)[-1] == "text" for n in ET.parse(target).iter()):
            sys.exit(f"Text outlining failed: {source.name}")
        png = target.with_suffix(".png")
        cmd=["inkscape",str(target),f"--export-filename={png}"]
        if source.parent.name == "logos": cmd.append("--export-width=1600")
        subprocess.run(cmd,check=True)
        if not png.exists(): sys.exit(f"PNG export failed: {source.name}")
    for source in files:
        target = tmp/source.parent.name/source.name
        dest = ROOT/"production"/source.parent.name
        dest.mkdir(parents=True, exist_ok=True)
        shutil.copy2(target,dest/target.name)
        shutil.copy2(target.with_suffix(".png"),dest/target.with_suffix(".png").name)
print("Exported to production/logos and production/banners. Inspect visually before release.")
