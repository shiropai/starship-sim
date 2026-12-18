"""D-95 (Duet, C101): read the aerodynamic curves of DWW2008 Figs. 17-21.

H. Du, B. Wie, M. Whorton, Dynamical Modeling and Control Simulation of a
Large Flexible Launch Vehicle (NTRS 20080048218). The figures are vector
polylines (one blue path per figure, 18 vertices each); this script reads the
vertices from the PDF drawing, not from a raster.

Usage: python3 -I dww2008_extract.py <pdf> <out.yaml>
Needs pdftocairo and pdftotext (poppler) and numpy.

Calibration, per figure and per axis: the frame edges and the dashed
gridlines are the tick positions; each numeric tick label (pdftotext -bbox)
is paired with the nearest line, and value = a * coord + b is fitted by least
squares in the drawing's own coordinates (the path coordinates before the
page transform, which is a uniform scale and a flip). The calibration
residual is the largest |fit - label| over the ticks.

Uncertainty of a vertex, per axis: calibration max |residual| + half the
stroke width of the curve mapped to data units. A bound, not a standard
deviation.
"""
import hashlib
import re
import subprocess
import sys
import tempfile

import numpy as np

FIGS = [  # (figure, page, quantity, y label in the drawing)
    (17, 14, "CA", "CA"),
    (18, 15, "CN_alpha", "CNa"),
    (19, 15, "CY_beta", "CYb"),
    (20, 15, "CMp_alpha", "CMpa"),
    (21, 15, "CMy_beta", "CMyb"),
]
NUM = re.compile(r"^-?\d+(\.\d+)?$")
PATH = re.compile(r'<path ([^>]*?)d="([^"]+)"([^>]*)/>')
MAT = re.compile(r'transform="matrix\(([^)]+)\)"')


def svg_paths(pdf, page):
    with tempfile.TemporaryDirectory() as d:
        out = f"{d}/p.svg"
        subprocess.run(["pdftocairo", "-svg", "-f", str(page), "-l", str(page), pdf, out], check=True)
        text = open(out, encoding="utf-8").read()
    paths = []
    for m in PATH.finditer(text):
        attrs = m.group(1) + m.group(3)
        stroke = re.search(r'stroke="([^"]+)"', attrs)
        width = re.search(r'stroke-width="([^"]+)"', attrs)
        mat = MAT.search(attrs)
        nums = [float(v) for v in re.findall(r"-?\d+\.?\d*", m.group(2))]
        pts = np.array(nums).reshape(-1, 2) if len(nums) % 2 == 0 else None
        paths.append({
            "stroke": stroke.group(1) if stroke else None,
            "width": float(width.group(1)) if width else None,
            "dashed": "stroke-dasharray" in attrs,
            "matrix": [float(v) for v in mat.group(1).split(",")] if mat else None,
            "pts": pts,
        })
    return paths


def words(pdf, page):
    out = subprocess.run(["pdftotext", "-bbox", "-f", str(page), "-l", str(page), pdf, "-"], check=True, capture_output=True, text=True).stdout
    w = []
    for m in re.finditer(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">([^<]*)</word>', out):
        x0, y0, x1, y1 = (float(m.group(i)) for i in range(1, 5))
        w.append((m.group(5), (x0 + x1) / 2, (y0 + y1) / 2, x0, x1, y0, y1))
    return w


def to_raw(mat, X, Y):
    a, b, c, d, e, f = mat
    assert b == 0 and c == 0
    return (X - e) / a, (Y - f) / d


def fit(coords, vals):
    A = np.vstack([coords, np.ones_like(coords)]).T
    (a, b), *_ = np.linalg.lstsq(A, vals, rcond=None)
    res = vals - (a * coords + b)
    return float(a), float(b), float(np.max(np.abs(res)))


def figure(pdf, fig, page, quantity, ylabel):
    paths = svg_paths(pdf, page)
    curves = [p for p in paths if p["stroke"] == "rgb(0%, 0%, 100%)"]
    w = words(pdf, page)
    lab = [t for t in w if t[0] == ylabel]
    assert len(lab) == 1, (fig, ylabel, lab)
    _, lx, ly = lab[0][:3]
    mat = curves[0]["matrix"]
    # The figure's curve is the blue path nearest to its y-axis label.
    def dist(c):
        X = c["pts"][:, 0] * mat[0] + mat[4]
        Y = c["pts"][:, 1] * mat[3] + mat[5]
        return abs(np.mean(Y) - ly) + abs(np.min(X) - lx)
    curve = min(curves, key=dist)
    assert curve["matrix"] == mat
    pts = curve["pts"]
    # Frame: solid black lines that enclose the curve.
    black = [p for p in paths if p["stroke"] == "rgb(0%, 0%, 0%)" and p["pts"] is not None and len(p["pts"]) == 2 and p["matrix"] == mat]
    def encl_v(p):  # vertical line spanning the curve's y range
        (x0, y0), (x1, y1) = p["pts"]
        return abs(x0 - x1) < 1e-6 and min(y0, y1) <= pts[:, 1].min() + 2.0 and max(y0, y1) >= pts[:, 1].max() - 2.0
    def encl_h(p):
        (x0, y0), (x1, y1) = p["pts"]
        return abs(y0 - y1) < 1e-6 and min(x0, x1) <= pts[:, 0].min() + 2.0 and max(x0, x1) >= pts[:, 0].max() - 2.0
    vx = sorted({round(p["pts"][0, 0], 6) for p in black if encl_v(p)})
    hy = sorted({round(p["pts"][0, 1], 6) for p in black if encl_h(p)})
    # The frame is the pair of solid (not dashed) verticals nearest the curve on each side.
    solid_v = sorted({round(p["pts"][0, 0], 6) for p in black if encl_v(p) and not p["dashed"]})
    solid_h = sorted({round(p["pts"][0, 1], 6) for p in black if encl_h(p) and not p["dashed"]})
    # The end vertices of a curve can lie up to TOL drawing units outside the
    # frame (Figs. 17-21 end about 0.5 units past the right edge).
    TOL = 2.0
    left = max(x for x in solid_v if x <= pts[:, 0].min() + TOL)
    right = min(x for x in solid_v if x >= pts[:, 0].max() - TOL)
    bottom = max(y for y in solid_h if y <= pts[:, 1].min() + TOL)
    top = min(y for y in solid_h if y >= pts[:, 1].max() - TOL)
    xs = [x for x in vx if left - 1e-6 <= x <= right + 1e-6]
    ys = [y for y in hy if bottom - 1e-6 <= y <= top + 1e-6]
    # Tick labels: numbers just below the frame (x) and just left of it (y), in raw coordinates.
    xl, yl = [], []
    for t, cx, cy, x0, x1, y0, y1 in w:
        if not NUM.match(t):
            continue
        rx, ry = to_raw(mat, cx, cy)
        rx1, _ = to_raw(mat, x1, cy)
        # A y label at the bottom-left corner ends left of the frame; it is not an x label.
        if left - 8 <= rx <= right + 8 and rx1 >= left and bottom - 16 <= ry < bottom:
            xl.append((float(t), rx))
        if left - 12 <= rx1 < left and bottom - 6 <= ry <= top + 6:
            yl.append((float(t), ry))
    def pair(labels, lines):
        out = []
        for v, c in labels:
            j = int(np.argmin([abs(c - l) for l in lines]))
            out.append((v, lines[j], abs(c - lines[j])))
        return out
    px, py = pair(xl, xs), pair(yl, ys)
    assert len({p[1] for p in px}) == len(px) and len({p[1] for p in py}) == len(py), (fig, px, py)
    ax, bx, rxm = fit(np.array([p[1] for p in px]), np.array([p[0] for p in px]))
    ay, by, rym = fit(np.array([p[1] for p in py]), np.array([p[0] for p in py]))
    half = curve["width"] / 2
    ux = rxm + abs(ax) * half
    uy = rym + abs(ay) * half
    rows = []
    for x, y in pts:
        rows.append([round(ax * x + bx, 4), round(ux, 4), round(ay * y + by, 5), round(uy, 5), [round(float(x), 6), round(float(y), 6)]])
    return {
        "figure": fig, "page": page, "quantity": quantity, "axis_label": ylabel,
        "axes": {"mach": [min(v for v, _, _ in px), max(v for v, _, _ in px)], "value": [min(v for v, _, _ in py), max(v for v, _, _ in py)]},
        "calibration": {"mach": [ax, bx], "value": [ay, by], "ticks_mach": len(px), "ticks_value": len(py),
                        "max_label_to_line": round(max(p[2] for p in px + py), 3)},
        "calibration_max_abs_residual": {"mach": float(f"{rxm:.3g}") if rxm else 0.0, "value": float(f"{rym:.3g}") if rym else 0.0},
        "stroke_half_width_raw": half,
        "frame_raw": [left, bottom, right, top],
        "points": rows,
    }


HEADER = """# H. Du, B. Wie, M. Whorton, Dynamical Modeling and Control Simulation of a
# Large Flexible Launch Vehicle, 2008 AIAA Guidance, Navigation and Control
# Conference (NTRS 20080048218; source id DWW2008 in data/aero_analogs.yaml).
# Figs. 17-21 (pp. 14-15): the Ares I aerodynamic curves of the SAVANT
# simulation model against Mach number: axial force coefficient C_A, normal
# force slope C_N_alpha, side force slope C_Y_beta, pitching moment slope
# C_Mp_alpha, yawing moment slope C_My_beta. Section III (pp. 5-6) gives the
# force and moment equations; it does not say where the curves come from
# (G-05 row 10), nor the unit of alpha and beta, the reference area or length,
# or whether C_A includes the base (D = C_A Q S - F_base). The moment slopes
# act about the aerodynamic reference point ARP, 275.6 ft from the pin point
# (nomenclature, p. 2).
# GENERATED by data/reference/aero_analogs/ntrs_2011_2020_2008/tools/
# dww2008_extract.py (Duet D-95, C101); do not edit by hand. Values are read
# from the vector drawing of each figure; the paper gives no table.
"""
SIMILARITY = ("Ares I is a single-stick launch vehicle flown through the Mach 0.5-5 ascent range that Starship V3 also crosses; "
              "both are long slender bodies of revolution. Starship V3 has a larger diameter, a different nose and fins, so the "
              "absolute coefficients do not transfer; the shape of each curve against Mach (transonic C_A peak, slopes rising above "
              "Mach 2) is what the analog carries, and only as a report-only cross-check, because the paper does not give the origin "
              "of its curves.")
APPLICABILITY = ("Report-only cross-check of the Mach dependence of ascent C_A and of the static stability slopes in C107 and C61. "
                 "Not a Starship coefficient. The slopes carry no usable unit (alpha and beta units are not stated) [找不到].")
UNCERTAINTY_RULE = ("per axis: calibration max |residual| (least-squares fit of the labelled ticks to the frame edges and dashed "
                    "gridlines) + half the stroke width of the curve (0.03 drawing units) mapped to data units. A bound, not a "
                    "standard deviation.")


def main(pdf, out):
    blob = open(pdf, "rb").read()
    sha = hashlib.sha256(blob).hexdigest()
    me = hashlib.sha256(open(__file__, "rb").read()).hexdigest()
    figs = [figure(pdf, *f) for f in FIGS]
    import json
    q = json.dumps
    lines = [HEADER.rstrip("\n"), "status: analog", f"similarity: {q(SIMILARITY, ensure_ascii=False)}",
             f"applicability: {q(APPLICABILITY, ensure_ascii=False)}",
             "source: https://ntrs.nasa.gov/api/citations/20080048218/downloads/20080048218.pdf", "capture:",
             f"  pdf_sha256: {sha}", f"  pdf_bytes: {len(blob)}",
             "  script: data/reference/aero_analogs/ntrs_2011_2020_2008/tools/dww2008_extract.py", f"  script_sha256: {me}",
             "  command: \"python3 -I data/reference/aero_analogs/ntrs_2011_2020_2008/tools/dww2008_extract.py 20080048218.pdf data/reference/aero_analogs/ntrs_2011_2020_2008/dww2008_figs17_21.yaml\"",
             "  render: \"pdftocairo -svg -f N -l N (N = 14, 15): each figure is one blue vector polyline of 18 vertices; tick labels from pdftotext -bbox\"",
             f"  uncertainty_rule: {q(UNCERTAINTY_RULE)}",
             "  end_vertex: \"The 18th vertex of every curve lies about 0.016 Mach past the right frame edge (Mach 5) and repeats the value of the 17th; it is kept as drawn and is not a data point inside the plotted range.\"",
             "  mach_nominal: \"none: the paper lists no breakpoints; the read Mach of each vertex is given as is\"",
             "point_columns: [mach, u_mach, value, u_value, vertex_raw]",
             "figures:"]
    for g in figs:
        lines.append(f"  - figure: {g['figure']}")
        for k in ("page", "quantity", "axis_label"):
            lines.append(f"    {k}: {q(g[k])}")
        for k in ("axes", "calibration", "calibration_max_abs_residual", "frame_raw"):
            lines.append(f"    {k}: {q(g[k])}")
        lines.append(f"    stroke_half_width_raw: {g['stroke_half_width_raw']}")
        lines.append("    points:")
        for r in g["points"]:
            lines.append(f"      - {q(r)}")
    open(out, "w", encoding="utf-8").write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
