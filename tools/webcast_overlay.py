"""Read the Ship SPEED (km/h), ALTITUDE (km) and mission clock (T+HH:MM:SS)
from an official SpaceX webcast at 1 frame per second (C76, entry interface).

Usage: tools/.venv/bin/python -I tools/webcast_overlay.py VIDEO.mp4 LAYOUT OUT.json

LAYOUT is the overlay geometry of the broadcast:
  720p  - 1280x720 replay, Flight 10 layout (speed x 57-157, altitude
          x 182-252, clock x 582-752, all y 643-675)
  720p_ascent - same broadcast during booster ascent, vehicle numbers on the
          right (speed x 1030-1110, altitude x 1148-1218, y 645-675)

Each crop is upscaled 3x, converted to grey, inverted and read by
tesseract as one line (digits; altitude also '.', clock also ':'). The
mission time is the clock reading, so the result does not depend on where
the downloaded section starts. Readings that do not parse are stored as
null. Resolution: speed 1 km/h; altitude 1 km above 100 km and 0.1 km
below; clock 1 s (frames are sampled once per second, so each reading is
taken somewhere within that second). The video stays outside the
repository.
"""
import json
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

LAYOUTS = {
    "720p": {"speed": (100, 32, 57, 643), "altitude": (70, 32, 182, 643), "clock": (170, 32, 582, 643)},
    "720p_ascent": {"speed": (80, 30, 1030, 645), "altitude": (70, 30, 1148, 645), "clock": (170, 32, 582, 643)},
}
WHITELIST = {"speed": "0123456789", "altitude": "0123456789.", "clock": "0123456789:"}


def crops(video, layout, tmp):
    for name, (w, h, x, y) in LAYOUTS[layout].items():
        d = Path(tmp) / name
        d.mkdir()
        subprocess.run(["ffmpeg", "-v", "error", "-i", video, "-vf",
                        f"fps=1,crop={w}:{h}:{x}:{y},scale={3 * w}:{3 * h},format=gray,negate",
                        str(d / "%05d.png")], check=True)
    return sorted((Path(tmp) / "speed").glob("*.png"))


def ocr(path, name):
    return subprocess.run(["tesseract", str(path), "-", "--psm", "7", "-c",
                           f"tessedit_char_whitelist={WHITELIST[name]}"],
                          capture_output=True, text=True).stdout.strip()


def parse(name, s):
    if name == "speed":
        return int(s) if re.fullmatch(r"\d{3,5}", s) else None
    if name == "altitude":
        return float(s) if re.fullmatch(r"\d{1,3}(\.\d)?", s) else None
    m = re.fullmatch(r"(\d\d):(\d\d):(\d\d)", s)
    return int(m[1]) * 3600 + int(m[2]) * 60 + int(m[3]) if m else None


def main(video, layout, out):
    with tempfile.TemporaryDirectory() as tmp:
        frames = crops(video, layout, tmp)

        def row(f):
            r = {"frame": int(f.stem)}
            for name in LAYOUTS[layout]:
                r[name] = parse(name, ocr(Path(tmp) / name / f.name, name))
            return r

        with ThreadPoolExecutor(8) as ex:
            rows = list(ex.map(row, frames))
    json.dump({"video": Path(video).name, "layout": layout,
               "columns": {"frame": "1 per second", "speed": "km/h", "altitude": "km", "clock": "T+ seconds"},
               "rows": rows}, open(out, "w"), indent=0)


if __name__ == "__main__":
    main(*sys.argv[1:])
