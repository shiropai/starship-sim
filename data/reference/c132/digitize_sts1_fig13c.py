"""Read the STS-1 flight curves of NASA CP-2283 Fig. 13(c) (BP 1801, HRSI
tile panel), 1100-1250 s only, as D-25 review 2 section 2 allows.

Source: Ried, Goodrich, Li, Scott, Derry & Maraia (NASA Lyndon B. Johnson
Space Center), "Space Shuttle Orbiter Entry Heating and TPS Response: STS-1
Predictions and Flight Data", NASA CP-2283, pp. 331-, NTRS 19820015618,
https://ntrs.nasa.gov/citations/19820015618, PDF SHA-256
5b723841e36cdbf9a1ddc7340daffbe2adfd7ffeeb30cba0fda059e67516491d,
PDF p. 19 (printed p. 345), "HRSI TILE COMPARISON", Figure 13 (c) At BP 1801.
Legend: square = surface, circle = 0.635 cm depth, triangle = 1.270 cm depth;
solid = analysis, dashed = flight data.

The page is a 300 ppi bilevel scan (CCITT strips). Render it at its own
resolution, then run this script on the render:

    pdftoppm -f 19 -l 19 -r 300 -gray cp.pdf g19
    python3 -I digitize_sts1_fig13c.py g19-19.pgm > sts1_fig13c_bp1801.yaml

The render (2446 x 3167 px) is not stored in the repository; its SHA-256 is
written into the output.

Reading rules (D-12, D-45):
- Axes from the tick marks: 7 ticks on the temperature axis (200 to 1400 K),
  6 on the time axis (0 to 2500 s), found here as dark runs outside the frame.
  Between ticks the scale is linear (piecewise), because the scan is not:
  the tick spacing varies from 97.5 to 101.5 px for 200 K. The largest
  departure of the ticks from one straight line is written out.
- Two estimators per reading. Markers: (a) the centre of the symbol's
  bounding box; (b) the mean over rows of the mid-point between the first and
  last dark pixel, and the same over columns (robust to the line that passes
  through the square). Curves: (a) the mid-point of the dark run in a pixel
  column; (b) a least-squares line through the same curve's run mid-points
  in the five columns centred on that column, evaluated there.
- Upper bound on the reading: half the spread of (a) and (b), plus half the
  drawn line's vertical extent in that column (the curve may lie anywhere in
  the drawn line), plus half a pixel of tick-centre uncertainty, all
  converted with the local scale. Time is quantized by the pixel column
  (about 3.4 s); the column centre is used.
- Only 1100-1250 s is read. The surface flight curve lies on the analysis
  curve (both drawn over each other from the square marker on), so the line
  is read as both, within its width; this is stated in the output. The two
  depth curves are dashed: only the dashes and the markers are read, gaps are
  not filled here.
- Windows (pixel boxes) are set by hand from looking at the render and are
  listed in the output, so another reader can redo them.
"""

import hashlib
import sys

import numpy as np

T_MIN, T_MAX = 1100.0, 1250.0


def load_pgm(path):
    raw = open(path, "rb").read()
    parts = raw.split(maxsplit=4)
    if parts[0] != b"P5":
        raise SystemExit("expected a binary PGM (P5)")
    w, h, mx = int(parts[1]), int(parts[2]), int(parts[3])
    if mx != 255:
        raise SystemExit("expected 8-bit PGM")
    im = np.frombuffer(parts[4][: w * h], np.uint8).reshape(h, w)
    return im < 128, hashlib.sha256(raw).hexdigest(), (w, h)


def runs(v, off):
    out, s = [], None
    for i, x in enumerate(v):
        if x and s is None:
            s = i
        if not x and s is not None:
            out.append((off + s, off + i - 1))
            s = None
    if s is not None:
        out.append((off + s, off + len(v) - 1))
    return out


# Tick zones (outside the frame) and the tick labels, from the page.
Y_TICK_COLS = (505, 528)
Y_TICK_ROWS = (700, 1320)
Y_LABELS = [1400.0, 1200.0, 1000.0, 800.0, 600.0, 400.0, 200.0]
X_TICK_ROWS = (1311, 1330)
X_TICK_COLS = (520, 1280)
X_LABELS = [0.0, 500.0, 1000.0, 1500.0, 2000.0, 2500.0]


def ticks(dark):
    a, b = Y_TICK_COLS
    rows = [y for y in range(*Y_TICK_ROWS) if dark[y, a:b].sum() >= 6]
    ry = runs([y in rows for y in range(*Y_TICK_ROWS)], Y_TICK_ROWS[0])
    yc = [0.5 * (p + q) for p, q in ry if q - p <= 6]
    a, b = X_TICK_ROWS
    cols = [x for x in range(*X_TICK_COLS) if dark[a:b, x].sum() >= 6]
    rx = runs([x in cols for x in range(*X_TICK_COLS)], X_TICK_COLS[0])
    xc = [0.5 * (p + q) for p, q in rx if q - p <= 6]
    if len(yc) != len(Y_LABELS) or len(xc) != len(X_LABELS):
        raise SystemExit(f"tick count: y {yc} x {xc}")
    return xc, yc


def linear_residual(px, val):
    a, b = np.polyfit(px, val, 1)
    return float(np.max(np.abs(np.polyval([a, b], px) - val)))


class Axis:
    def __init__(self, px, val):
        o = np.argsort(px)
        self.px = np.asarray(px, float)[o]
        self.val = np.asarray(val, float)[o]

    def __call__(self, p):
        return float(np.interp(p, self.px, self.val))

    def scale(self, p):
        """|d value / d px| on the tick interval holding p."""
        i = int(np.clip(np.searchsorted(self.px, p) - 1, 0, len(self.px) - 2))
        return abs((self.val[i + 1] - self.val[i]) / (self.px[i + 1] - self.px[i]))


# Markers at about 1100 s: (name, depth_cm, window x0, x1, y0, y1 inclusive).
# The square's window starts at its top edge (row 793): above it only the
# analysis line runs into the corner; below row 811 only the line leaves.
MARKERS = [
    ("surface", 0.0, 844, 868, 793, 811),
    ("depth_0635", 0.635, 842, 868, 899, 921),
    ("depth_1270", 1.270, 844, 866, 1034, 1054),
]


def marker(dark, x0, x1, y0, y1):
    sub = dark[y0 : y1 + 1, x0 : x1 + 1]
    ys, xs = np.nonzero(sub)
    a = (x0 + 0.5 * (xs.min() + xs.max()), y0 + 0.5 * (ys.min() + ys.max()))
    rm = [0.5 * (np.nonzero(r)[0].min() + np.nonzero(r)[0].max()) for r in sub if r.any()]
    cm = [0.5 * (np.nonzero(c)[0].min() + np.nonzero(c)[0].max()) for c in sub.T if c.any()]
    b = (x0 + float(np.mean(rm)), y0 + float(np.mean(cm)))
    return a, b


# Surface line: columns, row band, and a guide through two points on it
# (the run nearest the guide in each column is taken).
SURFACE_COLS = (860, 894)  # 894: beyond it the line merges with the 0.635 cm analysis curve
SURFACE_ROWS = (816, 904)  # below the square, above the 1000 K grid line at row 906
SURFACE_GUIDE = ((866.0, 828.0), (894.0, 896.0))
# Dashes: windows that hold only that curve's dashes (and grid-line dots,
# dropped by size).
DASH_WINDOWS = {
    "depth_0635": (870, 894, 912, 945),  # 895-896 would catch the merged surface line
    "depth_1270": (866, 896, 1013, 1034),
}
MIN_DASH = 15  # pixels; grid-line dots are 4-10


def components(dark, x0, x1, y0, y1):
    sub = dark[y0 : y1 + 1, x0 : x1 + 1]
    lab = np.zeros(sub.shape, int)
    n, out = 0, []
    for y in range(sub.shape[0]):
        for x in range(sub.shape[1]):
            if sub[y, x] and not lab[y, x]:
                n += 1
                st, pts = [(y, x)], []
                lab[y, x] = n
                while st:
                    a, b = st.pop()
                    pts.append((y0 + a, x0 + b))
                    for da in (-1, 0, 1):
                        for db in (-1, 0, 1):
                            c, d = a + da, b + db
                            if 0 <= c < sub.shape[0] and 0 <= d < sub.shape[1] and sub[c, d] and not lab[c, d]:
                                lab[c, d] = n
                                st.append((c, d))
                out.append(pts)
    return out


def column_runs_of(pts):
    """For one component: {column: (top, bottom)} of its pixels."""
    cols = {}
    for y, x in pts:
        lo, hi = cols.get(x, (y, y))
        cols[x] = (min(lo, y), max(hi, y))
    return cols


def surface_runs(dark):
    (gx0, gy0), (gx1, gy1) = SURFACE_GUIDE
    out = {}
    for x in range(SURFACE_COLS[0], SURFACE_COLS[1] + 1):
        guide = gy0 + (x - gx0) * (gy1 - gy0) / (gx1 - gx0)
        rs = [r for r in runs(dark[SURFACE_ROWS[0] : SURFACE_ROWS[1] + 1, x], SURFACE_ROWS[0]) if r[1] - r[0] >= 2]
        r = min(rs, key=lambda r: abs(0.5 * (r[0] + r[1]) - guide))
        if abs(0.5 * (r[0] + r[1]) - guide) > 12:
            raise SystemExit(f"surface run far from guide at column {x}")
        out[x] = r
    return out


def readings(cols, tax, yax):
    """Both estimators and the bound for each column of one curve piece."""
    xs = sorted(cols)
    mid = {x: 0.5 * (cols[x][0] + cols[x][1]) for x in xs}
    out = []
    for x in xs:
        win = [c for c in xs if abs(c - x) <= 2]
        if len(win) >= 3:
            k, c0 = np.polyfit(win, [mid[c] for c in win], 1)
            yb = k * x + c0
        else:
            yb = mid[x]
        ya = mid[x]
        t = tax(x)
        ta, tb = yax(ya), yax(yb)
        s = yax.scale(ya)
        half_line = 0.5 * (cols[x][1] - cols[x][0] + 1) * s
        bound = 0.5 * abs(ta - tb) + half_line + 0.5 * s
        out.append((t, 0.5 * (ta + tb), ta, tb, half_line, bound, x))
    return out


def main():
    dark, sha, (w, h) = load_pgm(sys.argv[1])
    xc, yc = ticks(dark)
    tax, yax = Axis(xc, X_LABELS), Axis(yc, Y_LABELS)
    print("# Generated by digitize_sts1_fig13c.py from a 300 ppi render of PDF p. 19")
    print("# of NASA CP-2283 (NTRS 19820015618); do not edit by hand.")
    print('source: { id: c132_ntrs_19820015618, url: "https://ntrs.nasa.gov/citations/19820015618",'
          ' pdf_sha256: "5b723841e36cdbf9a1ddc7340daffbe2adfd7ffeeb30cba0fda059e67516491d",'
          ' page_pdf: 19, page_printed: 345, figure: "Fig. 13(c) At BP 1801, HRSI tile comparison" }')
    print(f'render: {{ command: "pdftoppm -f 19 -l 19 -r 300 -gray", size_px: [{w}, {h}], pgm_sha256: "{sha}" }}')
    print(f"calibration: {{ x_ticks_px: {xc}, x_labels_s: {X_LABELS}, y_ticks_px: {yc}, y_labels_k: {Y_LABELS},"
          f" interpolation: piecewise_linear, x_straight_line_residual_s: {linear_residual(xc, X_LABELS):.1f},"
          f" y_straight_line_residual_k: {linear_residual(yc, Y_LABELS):.1f} }}")
    print("window_s: [1100, 1250]")
    print("units: { t: s, temp: K, depth: cm }")
    print('fields: "temp = mean of estimators a and b; temp_a, temp_b as in the script docstring;'
          ' half_line = half the drawn line in that column; reading_bound = half the a-b spread'
          ' + half_line + half a pixel; column = pixel column of the render"')
    print("notes:")
    print('  - "Surface: the flight curve is drawn over the analysis curve from the square marker on;'
          ' the line is read as both, within its width."')
    print(f'  - "Surface line read in columns {SURFACE_COLS[0]}-{SURFACE_COLS[1]}; past column'
          f' {SURFACE_COLS[1]} it merges with the 0.635 cm analysis curve and is not read."')
    print('  - "Depth curves: only dashes are read; the gaps between dashes are not filled here."')
    print("markers:")
    for name, depth, x0, x1, y0, y1 in MARKERS:
        (ax, ay), (bx, by) = marker(dark, x0, x1, y0, y1)
        t = 0.5 * (tax(ax) + tax(bx))
        T = 0.5 * (yax(ay) + yax(by))
        sx, sy = tax.scale(ax), yax.scale(ay)
        tb = 0.5 * abs(tax(ax) - tax(bx)) + 0.5 * sx
        Tb = 0.5 * abs(yax(ay) - yax(by)) + 0.5 * sy
        print(f"  - {{ curve: {name}, depth_cm: {depth}, t_s: {t:.1f}, temp_k: {T:.1f},"
              f" temp_a: {yax(ay):.1f}, temp_b: {yax(by):.1f}, t_bound_s: {tb:.1f}, reading_bound_k: {Tb:.1f},"
              f" window_px: [{x0}, {x1}, {y0}, {y1}] }}")
    pieces = [("surface", 0.0, surface_runs(dark))]
    for name, depth in (("depth_0635", 0.635), ("depth_1270", 1.270)):
        x0, x1, y0, y1 = DASH_WINDOWS[name]
        comps = [c for c in components(dark, x0, x1, y0, y1) if len(c) >= MIN_DASH]
        for c in sorted(comps, key=lambda c: min(p[1] for p in c)):
            pieces.append((name, depth, column_runs_of(c)))
    print("curves:")
    for i, (name, depth, cols) in enumerate(pieces):
        for t, T, ta, tb, hl, bd, x in readings(cols, tax, yax):
            if T_MIN <= t <= T_MAX:
                print(f"  - {{ curve: {name}, depth_cm: {depth}, piece: {i}, t_s: {t:.1f}, temp_k: {T:.1f},"
                      f" temp_a: {ta:.1f}, temp_b: {tb:.1f}, half_line: {hl:.1f}, reading_bound_k: {bd:.1f},"
                      f" column: {x} }}")


if __name__ == "__main__":
    main()
