"""Flight 7 event times from the official webcast engine icons (C96; external
audit §2.3 item 1, supervisor verification #15: the Flight 7 event times
rested on Wikipedia alone).

Usage: tools/.venv/bin/python -I tools/f7_engine_events.py VIDEO_DIR OUT.json

VIDEO_DIR holds the two sections of the official Flight 7 replay used before
(outside the repository): f7_ascent_1080.mp4 (T+13 to T+233 s) and
f7_catch_1080.mp4 (T+360 to T+450 s), 1920x1080 at 30000/1001 frames/s.

Method (fixed before reading the event times):
  * Mission clock: see clock_fit (debounced ticks over the whole section,
    least-squares T = alpha + beta t_video; R0 = clock reading of frame 0,
    13 s and 360 s from data/reference/webcast/f7_ascent_overlay.json and
    data/tower.yaml; truncating clock assumed). Tick count against the
    expected one and the fit residuals are reported.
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


def clock_ticks(video):
    """The frames of the clock text and the video times of its ticks (see clock_fit)."""
    m = frames(video, 860, 955, 200, 40) > 200
    d = np.r_[0, (m[1:] != m[:-1]).sum((1, 2))]
    w = int(0.35 * FPS)
    ticks = np.array([k for k in range(len(d)) if d[k] >= 100 and d[k] == d[max(0, k - w):k + w + 1].max()]) / FPS
    return m, ticks


def clock_fit(video, r0):
    """Mission-time map T = alpha + beta * t_video from the clock ticks.

    The T+ text (crop x 860-1060, y 955-995) is thresholded at grey 200; d(k)
    is the number of text pixels that change between frames k-1 and k. A tick
    is a frame with d >= 100 that is the largest d within +/-0.35 s (re-audit
    #28: the old rule d > 30 also counted background flicker, 52 ticks in
    30 s). The n-th tick (n = 0, 1, ...) is the clock changing to r0 + 1 + n,
    assuming a truncating clock, and T is fitted by least squares over the
    whole section (the video time base runs 1000/1001 slower than the clock,
    so a single phase would drift 0.2 s over 220 s)."""
    m, ticks = clock_ticks(video)
    gaps = np.diff(ticks)
    n = np.r_[0, np.cumsum(np.rint(gaps))]
    # Review 17 R17-2: drop second jumps whose residual exceeds 3 sigma
    # (broadcast frames that show the new second late), refit until stable.
    keep = np.ones(len(ticks), bool)
    for _ in range(10):
        beta, alpha0 = np.polyfit(ticks[keep], n[keep], 1)
        resid = n - (alpha0 + beta * ticks)
        new = np.abs(resid) <= 3 * resid[keep].std()
        if (new == keep).all():
            break
        keep = new
    rejected = int((~keep).sum())
    resid = resid[keep]
    expected = (len(m) / FPS) - 1
    return {"alpha": float(r0 + 1 + alpha0), "beta": float(beta), "ticks": int(len(ticks)), "expected_ticks": round(expected, 1),
            "missing_or_extra": int(round(expected)) - len(ticks), "gap_min_s": round(float(gaps.min()), 3), "gap_max_s": round(float(gaps.max()), 3),
            "rejected_3sigma": rejected, "resid_rms_s": round(float(np.sqrt(np.mean(resid ** 2))), 3), "resid_max_s": round(float(np.abs(resid).max()), 3)}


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


def transitions(counts, tmap):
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
        ev.append({"from": a, "to": b, "t_plus_s": round(tmap((m - 0.5) / FPS), 2), "fade_s": round((k1 - j0) / FPS, 2)})
    return ev


# Plausibility (re-audit #29, review 17 R17-2). Two criteria:
#  * generic: a switch completes within 2 s (icons that fade for longer, as
#    after the catch, are not an engine event);
#  * Flight 7 only (ALLOWED_F7, bound to this tool, which reads only the
#    Flight 7 webcast): the engine counts that flight used, from the S6a
#    narrative and the vehicle: booster 33 ascent, 3 centre, 12 boostback
#    (S6a: 12 of 13), 13 landing burn, 0; Ship 0, 3 sea-level, 6 all. Another
#    flight needs its own list (e.g. a different boostback engine count).
# Rejected transitions stay in the report, never used.
ALLOWED_F7 = {"booster": {0, 3, 12, 13, 33}, "ship": {0, 3, 6}}


def judge(kind, evs):
    for e in evs:
        bad = [r for r, c in (("engine count not used on Flight 7", e["from"] not in ALLOWED_F7[kind] or e["to"] not in ALLOWED_F7[kind]),
                              ("fade longer than 2 s", e["fade_s"] > 2.0)) if c]
        e["accepted"] = not bad
        if bad:
            e["rejected_because"] = "; ".join(bad)
    return evs


def main(vdir, out):
    vdir = Path(vdir)
    res = {"note": "Flight 7 engine-icon transitions from the official webcast (tools/f7_engine_events.py). t_plus_s = mission time of the change; only accepted transitions may be used.", "videos": {}}
    booster = None
    for name, r0 in (("f7_ascent_1080.mp4", 13), ("f7_catch_1080.mp4", 360)):
        v = vdir / name
        fit = clock_fit(v, r0)
        tmap = lambda t, f=fit: f["alpha"] + f["beta"] * t
        b = frames(v, 20, 900, 180, 170)
        if booster is None:
            booster = centres(b[int(round((63.0 - fit["alpha"]) / fit["beta"] * FPS))])
        rec = {"clock_reading_frame0_s": r0, "clock": fit, "offset_s": round(fit["alpha"], 3),
               "booster_dots": len(booster), "booster": judge("booster", transitions(lit_counts(b, booster), tmap))}
        if name.startswith("f7_ascent"):
            s = frames(v, 1720, 900, 190, 170)
            ship = centres(s[int(round((200.0 - fit["alpha"]) / fit["beta"] * FPS))])  # Ship burning, all 6 lit
            rec["ship_dots"] = len(ship)
            rec["ship"] = judge("ship", transitions(lit_counts(s, ship), tmap))
        res["videos"][name] = rec
    json.dump(res, open(out, "w"), indent=1)
    open(out, "a").write("\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
