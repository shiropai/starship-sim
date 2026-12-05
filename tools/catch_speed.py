"""Booster speed profile through the tower catch from a webcast overlay
reading (C77). Usage: python3 -I tools/catch_speed.py READING.json

READING.json: data/reference/webcast/f7_catch_speed_overlay.json (speed in
km/h at 30 frames/s, T = t_video + offset given in the file).
Each segment is fitted with a straight line by least squares with iterative
3-sigma clipping (OCR misreads such as 5 read as 9 are removed); the slope is
the mean deceleration. The catch time is the first reading of 0 km/h after
which every reading stays <= 1 km/h for 1 s.
"""
import json
import sys

SEGMENTS = [(399.0, 409.0), (411.0, 413.3)]


def fit(pts):
    while True:
        n = len(pts)
        mt = sum(t for t, _ in pts) / n
        ms = sum(s for _, s in pts) / n
        sxx = sum((t - mt) ** 2 for t, _ in pts)
        b = sum((t - mt) * (s - ms) for t, s in pts) / sxx
        a = ms - b * mt
        rms = (sum((s - a - b * t) ** 2 for t, s in pts) / (n - 2)) ** 0.5
        keep = [(t, s) for t, s in pts if abs(s - a - b * t) <= 3 * rms]
        if len(keep) == n:
            return b, rms / sxx ** 0.5, rms, n
        pts = keep


def main(path):
    d = json.load(open(path))
    off = d["offset_s"]
    pts = [(r["t_video"] + off, r["speed_kmh"]) for r in d["rows"] if r["speed_kmh"] is not None]
    out = {"segments": []}
    for lo, hi in SEGMENTS:
        b, sb, rms, n = fit([p for p in pts if lo <= p[0] <= hi])
        out["segments"].append({"from_T": lo, "to_T": hi, "n": n, "decel_mps2": round(-b / 3.6, 3),
                                "sigma_mps2": round(sb / 3.6, 3), "rms_kmh": round(rms, 2)})
    for i, (t, s) in enumerate(pts):
        if s == 0 and all(x <= 1 for tt, x in pts if t <= tt <= t + 1.0):
            out["zero_T"] = round(t, 2)
            break
    last = [s for t, s in pts if out["zero_T"] - 1.5 <= t < out["zero_T"]]
    out["mean_kmh_last_1p5s"] = round(sum(last) / len(last), 2)
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(sys.argv[1])
