#!/usr/bin/env python3
"""C101 (Duet D-29): digitize Figs. 19-24 of ARES_A106_UQ2010.

H. P. Houlden, A. L. Favaregh, M. J. Hemsch, "Quantification of the
Uncertainties for the Ares I A106 Ascent Aerodynamic Database", 2010,
NTRS 20100036626. Figs. 19-24 (pp. 17-19) plot the total database
uncertainty and its four components (Eq. (14), p. 6) against Mach number.

The figures are vector drawings (an Excel chart printed to PDF), so nothing
is read from pixels: pdftocairo turns each page into SVG and this script
reads the drawn coordinates. It is the D-12 method (BLM1994 Fig. 11) moved
from a raster scan to vector paths:
  * axes: each gridline and each labelled major tick gives two equations
    (its two end points) for an affine map Mach = a x + b y + c and
    U = d x + e y + f, fitted by least squares; b and d carry any rotation.
    The tick values come from the tick-label words of `pdftotext -bbox`
    (nearest label within 4 pt);
  * two centre estimates per component point: (A) the vertex of the series
    line (stroke width 24 device units), (B) the centre of the bounding box
    of the marker fill. The value is (A);
  * Total (black dashed line, no markers) at each Mach of the components:
    the centreline of the dash that covers that Mach, or, when that Mach
    falls in a gap between dashes, the mean of the two neighbouring dash
    lines extended to it (their half-difference is added to the
    uncertainty; it is zero when the line bends once inside the gap);
  * uncertainty per axis = calibration max |residual| + max(resolution,
    |A - B|), where resolution is half a device unit of the drawing (the
    path transform scale) mapped to data units. A bound, not a standard
    deviation.
Paths that lie inside a legend box are left out.

Usage: python3 -I tools/c101_ares_a106_extract.py <a106.pdf> [out.yaml]
Needs poppler-utils (pdftocairo, pdftotext) and the Python standard library.
The PDF is checked against the pinned SHA-256 before anything is read.
"""
import hashlib
import math
import os
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

PDF_URL = "https://ntrs.nasa.gov/api/citations/20100036626/downloads/20100036626.pdf"
PDF_SHA256 = "470169ac11b05bbb8735c1ed668dfd52db2a8c34e50724890c6b03959f8e7447"
PDF_BYTES = 914873
PAGES = (17, 18, 19)

# Figure number -> coefficient and total angle of attack, from the captions
# (pp. 17-19) and the chart titles ("Uncertainty at AT = 0 deg for CNF and CYF").
FIGURES = {
    19: ("CNF_CYF", 0), 20: ("CNF_CYF", 4),
    21: ("CLMF_CLNF", 0), 22: ("CLMF_CLNF", 4),
    23: ("CAF", None), 24: ("CLLF", None),
}
# Series: name in the legend, line stroke colour, marker fill colour.
SERIES = [
    ("UDBMnet", "rgb(100%, 0%, 0%)", "rgb(100%, 0%, 0%)"),
    ("UDBI", "rgb(100%, 100%, 0%)", "rgb(100%, 100%, 0%)"),
    ("UEXP", "rgb(0%, 39.99939%, 80.000305%)", "rgb(0%, 39.99939%, 80.000305%)"),
    ("UDBM_Re_CFD", "rgb(19.999695%, 60.00061%, 39.99939%)", "rgb(0%, 50.196838%, 50.196838%)"),
]
GRID = "rgb(75.686646%, 75.686646%, 75.686646%)"
TICK = "rgb(50.588989%, 50.588989%, 50.588989%)"
BLACK = "rgb(0%, 0%, 0%)"
LINE_W = 24.0
LEGEND_W = 8.0


# ---------------------------------------------------------------- SVG paths
def _mat(s):
    out = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
    for name, args in re.findall(r"(\w+)\(([^)]*)\)", s):
        v = [float(t) for t in re.split(r"[ ,]+", args.strip())]
        if name == "matrix":
            m = v
        elif name == "translate":
            m = [1, 0, 0, 1, v[0], v[1] if len(v) > 1 else 0.0]
        elif name == "scale":
            m = [v[0], 0, 0, v[-1], 0, 0]
        else:
            raise ValueError(s)
        out = _mul(out, m)
    return out


def _mul(A, B):
    a, b, c, d, e, f = A
    g, h, i, j, k, l = B
    return [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f]


def _subpaths(d, M):
    toks = re.findall(r"[MLCZ]|-?\d*\.?\d+(?:e-?\d+)?", d)
    out, cur, i, cmd = [], [], 0, None
    while i < len(toks):
        t = toks[i]
        if t in "MLCZ":
            cmd = t
            i += 1
            if t == "Z":
                if cur:
                    out.append(cur)
                cur = []
                continue
            if t == "M" and cur:
                out.append(cur)
                cur = []
            continue
        n = {"M": 2, "L": 2, "C": 6}[cmd]
        v = [float(x) for x in toks[i:i + n]]
        i += n
        x, y = v[-2], v[-1]
        cur.append((M[0] * x + M[2] * y + M[4], M[1] * x + M[3] * y + M[5]))
    if cur:
        out.append(cur)
    return [s for s in out if len(s) > 1]


def svg_paths(path):
    """Every drawn path: stroke, fill, stroke width, device scale (sx, sy), sub-paths in page pt."""
    res = []

    def walk(e, M):
        tag = e.tag.split("}")[-1]
        if tag in ("defs", "clipPath", "symbol"):
            return
        if e.get("transform"):
            M = _mul(M, _mat(e.get("transform")))
        if tag == "path":
            subs = _subpaths(e.get("d"), M)
            if subs:
                res.append(dict(stroke=e.get("stroke"), fill=e.get("fill"), sw=float(e.get("stroke-width") or 0),
                                scale=(abs(M[0]), abs(M[3])), subs=subs))
        for c in e:
            walk(c, M)

    walk(ET.parse(path).getroot(), [1.0, 0, 0, 1.0, 0, 0])
    return res


def words(pdf, page):
    xml = subprocess.run(["pdftotext", "-bbox", "-f", str(page), "-l", str(page), pdf, "-"],
                         check=True, capture_output=True, text=True).stdout
    out = []
    for m in re.finditer(r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">([^<]*)</word>', xml):
        x0, y0, x1, y1 = map(float, m.groups()[:4])
        out.append(dict(x=(x0 + x1) / 2, y=(y0 + y1) / 2, y0=y0, y1=y1, x0=x0, x1=x1, t=m.group(5)))
    return out


# ------------------------------------------------------------- least squares
def lstsq3(rows):
    """Solve min sum (a x + b y + c - v)^2 by the normal equations (3x3, Gauss-Jordan)."""
    A = [[0.0] * 4 for _ in range(3)]
    for x, y, v in rows:
        r = (x, y, 1.0)
        for i in range(3):
            for j in range(3):
                A[i][j] += r[i] * r[j]
            A[i][3] += r[i] * v
    for i in range(3):
        p = max(range(i, 3), key=lambda k: abs(A[k][i]))
        A[i], A[p] = A[p], A[i]
        for k in range(3):
            if k != i:
                f = A[k][i] / A[i][i]
                A[k] = [A[k][j] - f * A[i][j] for j in range(4)]
    coef = [A[i][3] / A[i][i] for i in range(3)]
    res = max(abs(coef[0] * x + coef[1] * y + coef[2] - v) for x, y, v in rows)
    return coef, res


def bbox(pts):
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    return min(xs), min(ys), max(xs), max(ys)


def inside(pts, box, pad=0.5):
    return all(box[0] - pad <= x <= box[2] + pad and box[1] - pad <= y <= box[3] + pad for x, y in pts)


# ------------------------------------------------------------------ figures
def figure_regions(ws):
    caps = []
    for i, w in enumerate(ws):
        if w["t"] == "Figure" and i + 1 < len(ws) and re.fullmatch(r"\d+\.", ws[i + 1]["t"]):
            caps.append((w["y0"], int(ws[i + 1]["t"][:-1])))
    caps.sort()
    regions, top = [], 0.0
    for y, n in caps:
        regions.append((n, top, y))
        top = y
    return regions


def digitize_figure(paths, ws, fig, y_lo, y_hi):
    def in_fig(p):
        return all(y_lo <= y <= y_hi for s in p["subs"] for _, y in s)

    ps = [p for p in paths if in_fig(p)]
    legends = [bbox([q for s in p["subs"] for q in s]) for p in ps if p["stroke"] == GRID and abs(p["sw"] - LEGEND_W) < 1e-6]
    assert len(legends) == 1, (fig, len(legends))
    leg = legends[0]
    ps = [p for p in ps if not inside([q for s in p["subs"] for q in s], leg)]
    nums = [w for w in ws if y_lo <= w["y"] <= y_hi and re.fullmatch(r"\d+\.\d+", w["t"])]

    # Plot frame from the gridlines: the x labels sit below it, the y labels left of it.
    grid = [s for p in ps if p["stroke"] == GRID and p["sw"] < 2 for s in p["subs"] if len(s) == 2]
    gx0 = min(min(x for x, _ in s) for s in grid)
    gy1 = max(max(y for _, y in s) for s in grid)
    xlab = [w for w in nums if w["y0"] > gy1 - 1]
    ylab = [w for w in nums if w["x1"] < gx0 + 1]

    def label(v, labs, key):
        best = min(labs, key=lambda w: abs(w[key] - v))
        return float(best["t"]) if abs(best[key] - v) < 4.0 else None

    eq_m, eq_u = [], []
    feats = grid + [s for p in ps if p["stroke"] == TICK for s in p["subs"]
                    if len(s) == 2 and math.dist(s[0], s[1]) < 10]
    for s in feats:
        (x0, y0), (x1, y1) = s
        if abs(x1 - x0) < abs(y1 - y0):  # vertical: a Mach line
            v = label((x0 + x1) / 2, xlab, "x")
            if v is not None:
                eq_m += [(x0, y0, v), (x1, y1, v)]
        else:  # horizontal: an uncertainty line
            v = label((y0 + y1) / 2, ylab, "y")
            if v is not None:
                eq_u += [(x0, y0, v), (x1, y1, v)]
    cm, rm = lstsq3(eq_m)
    cu, ru = lstsq3(eq_u)

    def tr(p):
        x, y = p
        return cm[0] * x + cm[1] * y + cm[2], cu[0] * x + cu[1] * y + cu[2]

    scales = {p["scale"] for p in ps if p["sw"] == LINE_W}
    assert len(scales) == 1, scales
    sx, sy = scales.pop()
    res_m = 0.5 * (sx * abs(cm[0]) + sy * abs(cm[1]))
    res_u = 0.5 * (sx * abs(cu[0]) + sy * abs(cu[1]))
    ymax = max(float(w["t"]) for w in ylab)

    series = {}
    for name, line_c, fill_c in SERIES:
        verts = []
        for p in ps:
            if p["stroke"] == line_c and p["sw"] == LINE_W:
                for s in p["subs"]:
                    for q in (s[0], s[-1]):
                        if not any(math.dist(q, v) < 0.05 for v in verts):
                            verts.append(q)
        marks = [bbox(s) for p in ps if p["fill"] == fill_c and p["stroke"] is None for s in p["subs"]]
        marks = [((b[0] + b[2]) / 2, (b[1] + b[3]) / 2) for b in marks]
        verts.sort()
        marks.sort()
        assert len(verts) == len(marks) == 16, (fig, name, len(verts), len(marks))
        rows = []
        for v, mk in zip(verts, marks):
            assert math.dist(v, mk) < 1.0, (fig, name, v, mk)
            (ma, ua), (mb, ub) = tr(v), tr(mk)
            rows.append(dict(mach=ma, u=ua, um=rm + max(res_m, abs(ma - mb)), uu=ru + max(res_u, abs(ua - ub)),
                             a=v, b=mk))
        series[name] = rows

    # Total: centrelines of the dash quads, in data units, ordered by Mach.
    quads = [q for p in ps if p["fill"] == BLACK and p["stroke"] is None for q in p["subs"] if len(q) == 4]

    def same_edge(e1, e2):
        return (math.dist(e1[0], e2[0]) < 0.05 and math.dist(e1[1], e2[1]) < 0.05) or \
               (math.dist(e1[0], e2[1]) < 0.05 and math.dist(e1[1], e2[0]) < 0.05)

    segs, short = [], 0
    for qi, q in enumerate(quads):
        e = [(q[i], q[(i + 1) % 4]) for i in range(4)]
        k = min(range(2), key=lambda i: math.dist(*e[i]) + math.dist(*e[i + 2]))
        if math.dist(*e[1 - k]) < 2 * math.dist(*e[k]):
            # A piece shorter than twice the line width: its ends are the
            # edge it shares with the next piece of a dash split at a vertex
            # and the edge opposite. With no shared edge (e.g. the 0.4 pt end
            # piece of Fig. 20) its direction is unknown and it is left out.
            shared = [i for i in range(4) if any(same_edge(e[i], f) for qj, o in enumerate(quads) if qj != qi
                                                 for f in [(o[j], o[(j + 1) % 4]) for j in range(4)])]
            if not shared:
                short += 1
                continue
            k = shared[0] % 2
        mid = [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in (e[k], e[k + 2])]
        segs.append(sorted(tr(m) for m in mid))
    segs.sort()
    total = []
    machs = [sum(series[n][i]["mach"] for n, _, _ in SERIES) / 4 for i in range(16)]
    for i, X in enumerate(machs):
        uX = max(series[n][i]["um"] for n, _, _ in SERIES)
        hit = [s for s in segs if s[0][0] - uX <= X <= s[1][0] + uX]
        if hit:
            vals, slope = [], 0.0
            for (xa, ya), (xb, yb) in hit:
                t = 0.0 if xb == xa else min(1.0, max(0.0, (X - xa) / (xb - xa)))
                vals.append(ya + t * (yb - ya))
                if xb - xa > 1e-3:
                    slope = max(slope, abs((yb - ya) / (xb - xa)))
            val, extra, how = sum(vals) / len(vals), (max(vals) - min(vals)) / 2, "dash"
        else:
            # X falls between dashes. A dash lies on one straight piece of the
            # line (a dash that crosses a vertex is drawn as two quads), so the
            # dash on each side, extended to X, gives the value exactly when it
            # lies on a piece that ends at X: the left dash must start at or
            # after the previous Mach, the right dash end at or before the next.
            def ext(s):
                # The value of the piece's line at X, and a bound on it from
                # the resolution of its two end points (each +-res_u):
                # res_u (1 + 2 d / L), d the distance from the nearer end, L the length.
                (xa, ya), (xb, yb) = s
                d = min(abs(X - xa), abs(X - xb))
                return ya + (X - xa) * (yb - ya) / (xb - xa), res_u * (1 + 2 * d / (xb - xa))

            lefts = [s for s in segs if s[1][0] < X and s[1][0] - s[0][0] > 1e-3]
            rights = [s for s in segs if s[0][0] > X and s[1][0] - s[0][0] > 1e-3]
            left = max(lefts, key=lambda s: s[1][0]) if lefts else None
            right = min(rights, key=lambda s: s[0][0]) if rights else None
            prev_m = machs[i - 1] if i > 0 else -math.inf
            next_m = machs[i + 1] if i < 15 else math.inf
            ok = []
            if left is not None and left[0][0] >= prev_m - uX:
                ok.append(ext(left))
            if right is not None and right[1][0] <= next_m + uX:
                ok.append(ext(right))
            assert ok, (fig, i, X)
            used = ([left] if left is not None and left[0][0] >= prev_m - uX else []) + \
                   ([right] if right is not None and right[1][0] <= next_m + uX else [])
            slope = max(abs((q[1][1] - q[0][1]) / (q[1][0] - q[0][0])) for q in used)
            vs = [v for v, _ in ok]
            val = sum(vs) / len(vs)
            extra = max([(max(vs) - min(vs)) / 2] + [e for _, e in ok])
            how = "gap" if len(ok) == 2 else "gap_one_side"
        # The Mach of the point is uncertain by uX, which moves the value by slope * uX.
        total.append(dict(mach=X, u=val, uu=ru + max(res_u, extra) + slope * uX, how=how))

    coef, at = FIGURES[fig]
    return dict(fig=fig, coef=coef, at=at, legend=leg, ymax=ymax, cm=cm, cu=cu, rm=rm, ru=ru, nm=len(eq_m) // 2,
                nu=len(eq_u) // 2, res=(res_m, res_u), dev=(sx, sy), series=series, total=total, ndash=len(segs),
                nshort=short)


# ------------------------------------------------------------------- output
def f(v, n):
    s = f"{v:.{n}f}"
    return "0." + "0" * n if s.startswith("-") and float(s) == 0 else s


def emit(figs, script_sha):
    L = []
    w = L.append
    w("# H. P. Houlden, A. L. Favaregh, M. J. Hemsch, Quantification of the")
    w("# Uncertainties for the Ares I A106 Ascent Aerodynamic Database, 2010,")
    w("# NTRS 20100036626 (source id ARES_A106_UQ2010 in data/aero_analogs.yaml).")
    w("# Figs. 19-24 (pp. 17-19): total database uncertainty U_C,Q and its four")
    w("# components against Mach number; Eq. (14) (p. 6): U_C,Q is the root sum")
    w("# square of U_EXP, U_DBMnet, U_DBM,Re,CFD and U_DBI. Eq. (1) (p. 2): the")
    w("# true coefficient is C_Q +- U_C,Q (an error bound); Eq. (5) (p. 4): U_EXP")
    w("# is a 3-sigma limit. Coefficients are body axis (Nomenclature, p. 1);")
    w("# CLMF and CLNF about a moment reference 13.88 diameters forward of the")
    w("# nozzle gimbal point. Wind tunnel: 1 % model, Boeing PSWT Mach 0.5-1.6")
    w("# and NASA LaRC UPWT Mach 1.6-4.5 (p. 2).")
    w("# GENERATED by tools/c101_ares_a106_extract.py (Duet D-29, C101); do not")
    w("# edit by hand. Values are read from the vector drawing of each figure;")
    w("# the paper gives no table of these numbers.")
    w("status: analog")
    w("similarity: \"Ares I is a single-stick launch vehicle (5-segment solid first stage, no side boosters) flown through the same Mach 0.5-4.5 ascent range as Starship V3; both are long slender bodies of revolution with protuberances, and both databases come from sub-scale wind tunnel tests corrected to flight Reynolds number with CFD (p. 2, Eq. (2)). Starship V3 has a larger diameter, a different nose and fins (forward and aft flaps) and is liquid-fuelled, so the absolute size of each uncertainty is not transferable; the build-up (repeatability, modelling, Reynolds increment, interpolation) and the shape against Mach (a peak in the transonic range, flat above Mach 2.5) are what the analog carries.\"")
    w("applicability: \"Report-only analog for the size and Mach dependence of ascent force and moment coefficient uncertainty (C107 dispersions, C61 sensitivity). Not a Starship coefficient and not a Starship uncertainty.\"")
    w(f"source: {PDF_URL}")
    w("capture:")
    w(f"  pdf_sha256: {PDF_SHA256}")
    w(f"  pdf_bytes: {PDF_BYTES}")
    w(f"  script: tools/c101_ares_a106_extract.py")
    w(f"  script_sha256: {script_sha}")
    w("  command: \"python3 -I tools/c101_ares_a106_extract.py a106.pdf data/reference/aero_analogs/ares_a106_uq_figs19_24.yaml\"")
    w("  render: \"pdftocairo -svg -f N -l N (N = 17, 18, 19): the figures are vector paths (an Excel chart), no raster image; tick labels from pdftotext -bbox\"")
    w("  axes: \"per figure, the gridlines and the labelled major ticks of both axes (each gives its two end points), least-squares affine maps Mach = a x + b y + c and U = d x + e y + f in page points (b, d carry rotation)\"")
    w("  centres: \"(A) vertex of the series line, (B) centre of the bounding box of the marker fill; the value is (A). Total has no markers: centreline of the dash covering that Mach (dash), or the mean of the two neighbouring dash lines extended to it (gap)\"")
    w("  uncertainty_rule: \"per axis: calibration max |residual| + max(resolution, |A - B|), resolution = half a device unit of the drawing mapped to data units. Total: calibration max |residual| + max(resolution, spread) + |slope| u_mach, where spread is the half-difference of the dash values used (and, in a gap, the bound resolution (1 + 2 d / L) of extending a dash of length L over a distance d), and u_mach is the largest Mach uncertainty of the four components at that point. A bound, not a standard deviation.\"")
    w("  legend: \"paths inside the legend box of each figure are left out\"")
    w("  mach_nominal: \"the read Mach rounded to 0.05 (the PSWT and UPWT test points of p. 2 lie on that grid); an inference, the paper lists no breakpoints\"")
    w("series: [UDBMnet, UDBI, UEXP, UDBM_Re_CFD]")
    w("point_columns: [mach_nominal, mach, u_mach, value, u_value, vertex_pt, marker_pt]")
    w("total_columns: [mach_nominal, mach, value, u_value, method]")
    w("figures:")
    for g in figs:
        w(f"  - figure: {g['fig']}")
        w(f"    page: {17 + (g['fig'] - 19) // 2}")
        w(f"    coefficient: {g['coef']}")
        w(f"    total_angle_of_attack_deg: {'null' if g['at'] is None else g['at']}")
        w(f"    axes: {{ mach: [0.0, 5.0], value: [0.0, {g['ymax']}] }}")
        cm, cu = g["cm"], g["cu"]
        w(f"    calibration: {{ mach: [{cm[0]:.8e}, {cm[1]:.8e}, {cm[2]:.8e}], value: [{cu[0]:.8e}, {cu[1]:.8e}, {cu[2]:.8e}], lines_mach: {g['nm']}, lines_value: {g['nu']} }}")
        w(f"    calibration_max_abs_residual: {{ mach: {g['rm']:.2e}, value: {g['ru']:.2e} }}")
        w(f"    resolution: {{ mach: {g['res'][0]:.2e}, value: {g['res'][1]:.2e}, device_unit_pt: [{g['dev'][0]:.7f}, {g['dev'][1]:.7f}] }}")
        lb = g["legend"]
        w(f"    legend_box_pt: [{lb[0]:.2f}, {lb[1]:.2f}, {lb[2]:.2f}, {lb[3]:.2f}]")
        nv = 6 if g["ymax"] < 0.1 else 5 if g["ymax"] <= 0.25 else 4
        w("    points:")
        for name, _, _ in SERIES:
            w(f"      {name}:")
            for r in g["series"][name]:
                nom = round(r["mach"] * 20) / 20
                w(f"        - [{nom:.2f}, {f(r['mach'], 4)}, {r['um']:.1e}, {f(r['u'], nv)}, {r['uu']:.1e}, "
                  f"[{r['a'][0]:.3f}, {r['a'][1]:.3f}], [{r['b'][0]:.3f}, {r['b'][1]:.3f}]]")
        w(f"    total:  # {g['ndash']} dash pieces used, {g['nshort']} shorter than twice the line width left out")
        for r in g["total"]:
            nom = round(r["mach"] * 20) / 20
            w(f"      - [{nom:.2f}, {f(r['mach'], 4)}, {f(r['u'], nv)}, {r['uu']:.1e}, {r['how']}]")
    return "\n".join(L) + "\n"


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    pdf = sys.argv[1]
    data = open(pdf, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    if sha != PDF_SHA256 or len(data) != PDF_BYTES:
        sys.exit(f"PDF checksum {sha} ({len(data)} bytes) is not the pinned {PDF_SHA256} ({PDF_BYTES} bytes)")
    script_sha = hashlib.sha256(open(os.path.abspath(__file__), "rb").read()).hexdigest()
    figs = []
    with tempfile.TemporaryDirectory() as tmp:
        for page in PAGES:
            svg = os.path.join(tmp, f"p{page}.svg")
            subprocess.run(["pdftocairo", "-svg", "-f", str(page), "-l", str(page), pdf, svg], check=True)
            paths = svg_paths(svg)
            ws = words(pdf, page)
            for fig, lo, hi in figure_regions(ws):
                figs.append(digitize_figure(paths, ws, fig, lo, hi))
    figs.sort(key=lambda g: g["fig"])
    assert [g["fig"] for g in figs] == sorted(FIGURES), [g["fig"] for g in figs]
    out = emit(figs, script_sha)
    if len(sys.argv) == 3:
        open(sys.argv[2], "w").write(out)
    else:
        sys.stdout.write(out)


if __name__ == "__main__":
    main()
