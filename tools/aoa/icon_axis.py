"""Ruling 16: vehicle-icon axis in the attitude widget, per frame.

Usage: python -I tools/aoa/icon_axis.py FRAMES_DIR CX CY R OUT.json
FRAMES_DIR holds grey PGM crops at 1 frame/s. Inside the sphere (centre
CX, CY, radius R in crop pixels, from widget_geometry.py) the brightest 7 %
of pixels are taken as the icon; their principal axis gives the image
angle phi (deg, from +x, y up) and the length L (2nd to 98th percentile
along the axis). The nose end is the end farther along +y (upper end);
frames where the icon is not elongated (ratio of principal spreads < 2:
icon hidden or background too bright) are stored as null.
"""
import glob
import json
import sys

import numpy as np


def read(p):
    b = open(p, "rb").read()
    parts = b.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    return np.frombuffer(parts[3], dtype=np.uint8).reshape(h, w).astype(float)


d, cx, cy, R, out = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
rows = []
for i, f in enumerate(sorted(glob.glob(f"{d}/*.pgm"))):
    a = read(f)
    yy, xx = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    inside = (xx - cx) ** 2 + (yy - cy) ** 2 < (0.9 * R) ** 2
    thr = np.percentile(a[inside], 93)
    ys, xs = np.nonzero((a >= thr) & inside)
    x, y = xs - xs.mean(), -(ys - ys.mean())
    w, v = np.linalg.eigh(np.cov(np.vstack([x, y])))
    ratio = float(np.sqrt(w[1] / max(w[0], 1e-9)))
    dvec = v[:, 1] if v[1, 1] >= 0 else -v[:, 1]  # nose toward +y
    proj = x * dvec[0] + y * dvec[1]
    L = float(np.percentile(proj, 98) - np.percentile(proj, 2))
    ok = ratio >= 2
    rows.append({"frame": i + 1, "phi_deg": round(float(np.degrees(np.arctan2(dvec[1], dvec[0]))), 2) if ok else None,
                 "length_px": round(L, 2) if ok else None, "elongation": round(ratio, 2)})
json.dump({"crop_centre": [cx, cy], "radius": R, "rows": rows}, open(out, "w"), indent=0)
