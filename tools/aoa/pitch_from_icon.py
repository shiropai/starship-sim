"""Ruling 16 steps 2-4: pitch angle from the attitude-widget icon.

Orthographic camera at elevation e (widget_geometry.py). For an icon of true
image length L0, a body axis with pitch theta projects to an image segment
with angle phi (from +x, y up) and length L = rho L0, where
    sin(theta) = rho sin(phi) cos(e) + s sqrt(1 - rho^2) sin(e),
s = +1 when the nose points toward the camera side, -1 away. L0 comes from
frames where the vehicle stands vertical (phi within 3 deg of 90, clean
icon): L_vertical = L0 cos(e). The branch s is chosen by continuity from
the vertical (s = +1 gives theta = 90 deg there) and is switched only when
rho reaches 1 (axis in the image plane); frames with rho > 0.995 have an
ill-conditioned depth term and are flagged. Uncertainty: pixel errors of
L (+-1 px), L0 (spread of the vertical frames) and e (+-0.5 deg) are
propagated with a numerical Jacobian.

Usage: python -I tools/aoa/pitch_from_icon.py ICON.json TELEMETRY.json E_DEG OUT.json [T_VERTICAL_MAX]
TELEMETRY.json is a webcast_overlay.py reading; its clock gives the time of
each frame (frames without a clock reading take the median offset).
"""
import json
import math
import sys

import numpy as np

icon = json.load(open(sys.argv[1]))["rows"]
tel = json.load(open(sys.argv[2]))["rows"]
e = math.radians(float(sys.argv[3]))
tvmax = float(sys.argv[5]) if len(sys.argv) > 5 else 15.0

offs = sorted(r["clock"] - r["frame"] for r in tel if r["clock"] is not None)
off = offs[len(offs) // 2]
T = {r["frame"]: r["frame"] + off for r in tel}

vert = [r["length_px"] for r in icon if r["phi_deg"] is not None and abs(r["phi_deg"] - 90) < 3 and r["elongation"] >= 8 and T[r["frame"]] <= tvmax]
Lv = float(np.median(vert))
sLv = float(np.std(vert)) if len(vert) > 1 else 1.0
L0 = Lv / math.cos(e)


def pitch(phi, L, L0_, e_, s):
    rho = min(L / L0_, 1.0)
    v = rho * math.sin(math.radians(phi)) * math.cos(e_) + s * math.sqrt(max(0.0, 1 - rho * rho)) * math.sin(e_)
    return math.degrees(math.asin(max(-1.0, min(1.0, v)))), rho


out = []
s = 1
for r in icon:
    if r["phi_deg"] is None or r["elongation"] < 4:
        continue
    th, rho = pitch(r["phi_deg"], r["length_px"], L0, e, s)
    if rho >= 0.999:
        s = -s  # axis passed through the image plane
    def f(L, L0_, e_):
        return pitch(r["phi_deg"], L, L0_, e_, s)[0]
    dL = (f(r["length_px"] + 1, L0, e) - f(r["length_px"] - 1, L0, e)) / 2
    dL0 = (f(r["length_px"], L0 + sLv / math.cos(e), e) - f(r["length_px"], L0 - sLv / math.cos(e), e)) / 2
    de = (f(r["length_px"], L0, e + math.radians(0.5)) - f(r["length_px"], L0, e - math.radians(0.5))) / 2
    out.append({"T": T[r["frame"]], "phi_deg": r["phi_deg"], "rho": round(rho, 4), "branch": s, "pitch_deg": round(th, 2),
                "sigma_deg": round(math.sqrt(dL * dL + dL0 * dL0 + de * de), 2), "ill_conditioned": rho > 0.995})
json.dump({"e_deg": math.degrees(e), "L_vertical_px": Lv, "L0_px": L0, "vertical_frames": len(vert), "rows": out}, open(sys.argv[4], "w"), indent=0)
print(f"L_vertical {Lv:.2f} px (n {len(vert)}, sd {sLv:.2f}), L0 {L0:.2f} px")
