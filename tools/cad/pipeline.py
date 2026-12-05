"""C63 toolchain pipeline: CAD (build123d) -> Blender (headless, optional) ->
binary glTF, with a manifest of the route taken. When Blender is not found
(env BLENDER, `blender` on PATH, or the macOS app bundle; C63_NO_BLENDER=1
forces this, as in CI) the CAD export is
used directly (pure-CAD route).

Usage: python -I tools/cad/pipeline.py OUT_DIR
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
cad = out / "sample_part_cad.glb"
subprocess.run([sys.executable, "-I", str(here / "sample_part.py"), str(cad)], check=True)

blender = None if os.environ.get("C63_NO_BLENDER") else (os.environ.get("BLENDER") or shutil.which("blender"))
mac = Path("/Applications/Blender.app/Contents/MacOS/Blender")
if not blender and mac.exists() and not os.environ.get("C63_NO_BLENDER"):
    blender = str(mac)
final = out / "sample_part.glb"
route = "cad+blender" if blender else "cad-only"
if blender:
    subprocess.run([blender, "-b", "--factory-startup", "--python", str(here.parent / "blender" / "finish.py"), "--", str(cad), str(final)],
                   check=True, stdout=subprocess.DEVNULL)
    version = subprocess.run([blender, "--version"], capture_output=True, text=True).stdout.splitlines()[0]
else:
    shutil.copyfile(cad, final)
    version = None
import build123d  # noqa: E402

json.dump({"route": route, "build123d": build123d.__version__, "blender": version,
           "files": {"cad": cad.name, "final": final.name}}, open(out / "sample_part.manifest.json", "w"), indent=1)
print(route, final)
