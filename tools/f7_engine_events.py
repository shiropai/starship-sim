"""Flight 7 event times from the official webcast engine icons (C96; external
audit §2.3 item 1, supervisor verification #15: the Flight 7 event times
rested on Wikipedia alone).

Usage: tools/.venv/bin/python -I tools/f7_engine_events.py VIDEO_DIR OUT.json

VIDEO_DIR holds the two sections of the official Flight 7 replay used before
(outside the repository): f7_ascent_1080.mp4 (T+13 to T+233 s) and
f7_catch_1080.mp4 (T+360 to T+450 s), 1920x1080 at 30000/1001 frames/s.

Method (fixed before reading the event times):
  * Mission clock: the T+HH:MM:SS text (crop x 860-1060, y 955-995) is
    thresholded at grey 200 and every frame where more than 30 text pixels
    change is a clock tick. The fractional part of the tick times is taken
    as the median over the first 30 s; the clock shows whole seconds and is
    assumed to truncate, so the mission time of a frame is
    T = t_video + (R0 + 1) - phase, R0 being the clock reading of frame 0
    (13 s and 360 s, from data/reference/webcast/f7_ascent_overlay.json and
    data/tower.yaml). The spread of the tick phase is reported.
  * Booster engine icon (33 dots, crop x 20-200, y 900-1070): dot centres
    are the connected bright (> 200) regions of a frame with all 33 lit
    (T+63 s); a dot is lit when the mean grey of its centre 5x5 pixels is
    above 150. Ship engine icon (crop x 1720-1910, y 900-1070): the same,
    with centres from a frame with all 6 lit (T+200 s).
  * Engine counts are grouped into plateaus lasting at least 1 s; between
    two plateaus a -> b the event is the first frame whose count is nearer b
    than a (the icons fade over a few frames, reported as fade_s).
"""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

FPS = 30000 / 1001


def frames(video, x, y, w, h, ss=None, t=None):
    cmd = ["ffmpeg", "-v", "error"] + (["-ss", str(ss)] if ss is not None else []) + ["-i", str(video)]
    cmd += (["-t", str(t)] if t else []) + ["-vf", f"crop={w}:{h}:{x}:{y},format=gray", "-f", "rawvideo", "-"]
    a = np.frombuffer(subprocess.run(cmd, capture_output=True, check=True).stdout, np.uint8)
    return a.reshape(-1, h, w)


def clock_phase(video):
    c = frames(video, 860, 955, 200, 40, t=30) > 200
    d = (c[1:] != c[:-1]).sum((1, 2))
    ticks = (np.nonzero(d > 30)[0] + 1) / FPS
    ph = ticks % 1.0
    return float(np.median(ph)), float(np.percentile(ph, 90) - np.percentile(ph, 10)), len(ticks)


def centres(img, thresh=200, min_area=20):
    m = img > thresh
    lab = np.zeros(m.shape, int)
    out, n = [], 0
    for i, j in zip(*np.nonzero(m)):
        if lab[i, j]:
            continue
        n += 1
        st, pts = [(i, j)], []
        lab[i, j] = n
        while st:
            a, b = st.pop()
            pts.append((a, b))
            for da, db in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                aa, bb = a + da, b + db
                if 0 <= aa < m.shape[0] and 0 <= bb < m.shape[1] and m[aa, bb] and not lab[aa, bb]:
                    lab[aa, bb] = n
                    st.append((aa, bb))
        if len(pts) >= min_area:
            p = np.array(pts)
            out.append((float(p[:, 0].mean()), float(p[:, 1].mean())))
    return out


def lit_counts(stack, cs):
    idx = [(int(round(y)), int(round(x))) for y, x in cs]
    return np.array([sum(f[y - 2:y + 3, x - 2:x + 3].mean() > 150 for y, x in idx) for f in stack])


def transitions(counts, offset):
    """Plateaus: runs of one engine count lasting at least 1 s. Between two
    consecutive plateaus a -> b the icons fade over a few frames; the event
    is the first frame whose count is nearer b than a (time of that frame
    minus half a frame), and `fade_s` is the time from the end of plateau a
    to the start of plateau b."""
    runs, k = [], 0
    while k < len(counts):
        j = k
        while j < len(counts) and counts[j] == counts[k]:
            j += 1
        if (j - k) / FPS >= 1.0:
            runs.append((k, j, int(counts[k])))
        k = j
    ev = []
    for (k0, j0, a), (k1, j1, b) in zip(runs, runs[1:]):
        if a == b:
            continue
        m = next(i for i in range(j0, k1 + 1) if abs(counts[i] - b) < abs(counts[i] - a))
        ev.append({"from": a, "to": b, "t_plus_s": round(offset + (m - 0.5) / FPS, 2), "fade_s": round((k1 - j0) / FPS, 2)})
    return ev


def main(vdir, out):
    vdir = Path(vdir)
    res = {"note": "Flight 7 engine-icon transitions from the official webcast (tools/f7_engine_events.py). t_plus_s = mission time of the change.", "videos": {}}
    booster = ship = None
    for name, r0, ref_t in (("f7_ascent_1080.mp4", 13, 63.0 - 13.56), ("f7_catch_1080.mp4", 360, None)):
        v = vdir / name
        phase, spread, n = clock_phase(v)
        offset = r0 + 1 - phase
        b = frames(v, 20, 900, 180, 170)
        if booster is None:
            booster = centres(b[int(round(ref_t * FPS))])
        rec = {"clock_reading_frame0_s": r0, "clock_tick_phase_s": round(phase, 3), "clock_phase_spread_10_90_s": round(spread, 3), "ticks": n,
               "offset_s": round(offset, 3), "booster_dots": len(booster), "booster": transitions(lit_counts(b, booster), offset)}
        if name.startswith("f7_ascent"):
            s = frames(v, 1720, 900, 190, 170)
            ship = centres(s[int(round((200.0 - offset) * FPS))])  # Ship burning, all 6 lit
            rec["ship_dots"] = len(ship)
            rec["ship"] = transitions(lit_counts(s, ship), offset)
        res["videos"][name] = rec
    json.dump(res, open(out, "w"), indent=1)
    open(out, "a").write("\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
