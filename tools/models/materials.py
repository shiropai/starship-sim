"""C64: the shared materials of data/models/materials.yaml for the nodes of one
model, as the JSON file that tools/blender/finish.py reads (Blender's own Python
has no YAML reader).

Usage: python -I tools/models/materials.py SPEC.yaml OUT.json
SPEC.yaml has `nodes: {node: {material, basis, note}}` (e.g. data/models/engine_exterior.yaml).
"""
import json
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]


def load(path):
    with open(path) as f:
        return yaml.safe_load(f)


def values(name):
    """Colour, metalness, roughness and labels of a shared material."""
    shared = load(ROOT / "data/models/materials.yaml")
    m = shared["materials"][name]
    colours = load(ROOT / "data/reference/materials/sources.yaml")["colours"]
    color = colours[m["color"]["from"]]["rgb"] if "from" in m["color"] else m["color"]["rgb"]
    extras = {"color_basis": m["basis"], "color_label": shared["labels"][m["basis"]], "roughness_basis": "schematic", "note": m["note"]}
    return {"color": color, "metallic": m["metallic"], "roughness": m["roughness"], "extras": extras}


def main():
    spec, out = sys.argv[1:3]
    nodes = {n: {"material": v["material"], "extras": {"basis": v["basis"], "note": v["note"]}} for n, v in load(spec)["nodes"].items()}
    used = sorted({v["material"] for v in nodes.values()})
    Path(out).write_text(json.dumps({"nodes": nodes, "materials": {n: values(n) for n in used}}, ensure_ascii=False, indent=1) + "\n")


if __name__ == "__main__":
    main()
