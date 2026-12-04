"""Read the propellant gauges and mission clock from an official SpaceX webcast (C87, review R7-1).

Usage: tools/.venv/bin/python -I tools/webcast_gauges.py VIDEO.mp4 START_S END_S STEP_S OUT.json

For each sampled frame (1920x1080 broadcast overlay):
  * mission clock "T+hh:mm:ss" is read by tesseract from the centre box;
  * each gauge bar (booster LOX / CH4 on the left, Ship LOX / CH4 on the
    right) is located as the run of track pixels (gray > 40) on its centre
    row; the filled part is the gradient run starting at the track's left
    end, ending where brightness drops by more than 25 levels in one pixel;
    fill fraction = filled length / track length, read to one pixel
    (about 1/240 = 0.4 % of full scale).
The video itself stays outside the repository; record its URL and the
section times with the output.
"""
import json
import subprocess
import sys

import numpy as np

W, H = 1920, 1080
ROWS = {"booster_lox": (1006, 260, 540), "booster_ch4": (1041, 260, 540), "ship_lox": (1006, 1440, 1720), "ship_ch4": (1037, 1440, 1720)}


def frame(path, t):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-ss", f"{t:.3f}", "-i", path, "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "gray", "-"], capture_output=True).stdout
    return np.frombuffer(raw, np.uint8).reshape(H, W)


def fill(f, y, x0, x1):
    row = f[y - 1:y + 2, x0:x1].astype(int).mean(axis=0)
    track = np.where(row > 40)[0]
    if len(track) < 50:
        return None
    a, b = track[0], track[-1]
    seg = row[a:b + 1]
    level = np.median(seg[-max(5, len(seg) // 12):])  # unfilled track grey
    filled = np.where(seg > level + 20)[0]
    if len(filled) == 0:
        return 0.0
    return (filled[-1] + 1) / len(seg)


def clock(path, t):
    png = subprocess.run(["ffmpeg", "-v", "error", "-ss", f"{t:.3f}", "-i", path, "-frames:v", "1", "-vf", "crop=240:52:840:940,scale=720:-1,format=gray,negate", "-f", "image2", "-vcodec", "png", "-"], capture_output=True).stdout
    txt = subprocess.run(["tesseract", "stdin", "stdout", "--psm", "7", "-c", "tessedit_char_whitelist=T+-:0123456789"], input=png, capture_output=True).stdout.decode().strip()
    try:
        sign = -1 if "-" in txt[:3] else 1
        hh, mm, ss = txt.replace("T", "").replace("+", "").replace("-", "").split(":")
        return sign * (int(hh) * 3600 + int(mm) * 60 + int(ss)), txt
    except ValueError:
        return None, txt


path, t0, t1, dt, out = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
rows = []
t = t0
while t <= t1 + 1e-9:
    f = frame(path, t)
    c, txt = clock(path, t)
    rows.append({"video_s": round(t, 3), "clock_s": c, "clock_text": txt, **{k: fill(f, *v) for k, v in ROWS.items()}})
    t += dt
json.dump({"video": path, "samples": rows}, open(out, "w"), indent=1)
print(f"{len(rows)} samples")
