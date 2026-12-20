#!/usr/bin/env python3
"""C133 (D-91): digitize the turbulent separation data of NASA TP-1207.

E. L. Morrisette and T. J. Goldberg, Turbulent-Flow Separation Criteria for
Overexpanded Supersonic Nozzles, NASA TP-1207, Langley Research Center,
August 1978 (NTRS 19780022611). The PDF is a 300 dpi 1-bit scan; the figures
are raster images, so the points are read from the page images.

Figures read (PDF page, printed page):
  fig8b  PDF p. 34 (printed 30)  conical nozzles, alpha = 9 to 12.5 deg
  fig8d  PDF p. 36 (printed 32)  conical nozzles, alpha = 16 to 35 deg
  fig10  PDF p. 38 (printed 34)  axisymmetric contoured nozzles
Each plots p_s/p_a (linear axis) against M_s (linear axis, 1.0 to 5.0).

Method, the same for every figure:
  1. Render the page at 300 dpi with pdftoppm (the scan's own resolution) and
     rotate it upright (the figures are printed sideways).
  2. Axes: the left frame is the column with the most black pixels in the left
     half, the bottom frame the row with the most black pixels in the lower
     half. Tick marks are the short strokes on the inner side of each frame;
     the left frame itself is M_s = 1.0 and the bottom frame p_s/p_a = 0.1.
     A straight line is fitted by least squares through (pixel, label) for each
     axis; the largest residual is written to the output.
  3. Symbols: the open symbols are closed outlines. After closing one-pixel gaps
     (3x3 minimum filter on the grey image), the white area reachable from the
     page border is filled; the white regions left over are the insides of
     closed outlines. Each such region of at least MIN_HOLE pixels inside the
     frame is one point, at the region's centroid. Solid symbols (laminar data
     in TP-1207) have no inside and are not read. Letters and digits inside the
     frame have insides smaller than MIN_HOLE.
  4. Uncertainty: the symbol centre lies within half a symbol width of the
     centroid of its inside. Half a symbol width is taken as half the 90th
     percentile of the insides' larger bounding-box side plus OUTLINE pixels
     (the outline and the one-pixel closing), converted with the axis slopes,
     plus the calibration residual of that axis. Points whose inside is smaller
     than half the median inside are flagged `partial` (an outline cut by a
     curve or by a neighbouring symbol); they keep the same uncertainty.

Limits, written to the output as well: overlapping symbols can merge into one
inside or split one inside into two, so the count of points in dense clusters
is not exact; the symbol key (which reference a point comes from) is not read.

Usage:
  python3 -I tools/c133_digitize_tp1207.py PATH/TO/tp1207.pdf OUT.yaml
Needs numpy, Pillow and pdftoppm (poppler-utils).
"""
import hashlib
import subprocess
import sys
import tempfile
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

PDF_SHA256 = "1c640e790279031a817a39633c79c2df3813c2888f3d9fb15f5a97a3c228677e"
DPI = 300
MIN_HOLE = 80          # px, smallest inside counted as a symbol
OUTLINE = 4            # px, outline width plus the one-pixel closing
TICK_IN = (4, 18)      # px from the frame where a tick stroke is looked for
TICK_FILL = 0.8        # fraction of TICK_IN that must be black on a tick

FIGURES = [
    # id, PDF page, printed page, caption, p_s/p_a tick labels (bottom frame first)
    ("fig8b", 34, 30, "Conical nozzles, alpha = 9 to 12 1/2 deg", [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]),
    ("fig8d", 36, 32, "Conical nozzles, alpha = 16 to 35 deg", [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]),
    ("fig10", 38, 34, "Axisymmetrical contoured nozzles", [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]),
]
MACH_TICKS = [1.0, 2.0, 3.0, 4.0, 5.0]  # left frame is 1.0


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def render(pdf, page, tmp):
    stem = Path(tmp) / f"p{page}"
    subprocess.run(["pdftoppm", "-r", str(DPI), "-f", str(page), "-l", str(page), "-png", str(pdf), str(stem)], check=True)
    out = sorted(Path(tmp).glob(f"p{page}-*.png"))
    if len(out) != 1:
        raise SystemExit(f"page {page}: pdftoppm wrote {len(out)} files")
    return out[0]


def runs(mask):
    """Centres of runs of True in a 1-D boolean array."""
    out, start = [], None
    for i, v in enumerate(list(mask) + [False]):
        if v and start is None:
            start = i
        elif not v and start is not None:
            out.append(((start + i - 1) / 2.0, i - start))
            start = None
    return out


def trace(black, start, along, fixed0, horizontal):
    """Follow a frame line pixel by pixel; returns the fitted line
    other = c0 + c1 * along (rows of the bottom frame as a function of the
    column, or columns of the left frame as a function of the row)."""
    pos, xs, ys = fixed0, [], []
    for t in range(start, along):
        win = black[pos - 3 : pos + 4, t] if horizontal else black[t, pos - 3 : pos + 4]
        hit = np.nonzero(win)[0]
        if len(hit) == 0:
            continue
        pos = pos - 3 + int(round(hit.mean()))
        xs.append(t)
        ys.append(pos)
    if len(xs) < 200:
        raise SystemExit(f"frame trace found {len(xs)} pixels")
    c1, c0 = np.polyfit(xs, ys, 1)
    return c0, c1, min(xs), max(xs)


def longest_line(black, lo, hi):
    """Row (lo <= row < hi) through which the straightest long line passes:
    black pixels are summed along lines row = r0 + s * column for small slopes
    s (the scan is slightly skewed) and the best r0, evaluated at column 0..,
    is returned as the row at the middle column."""
    ys, xs = np.nonzero(black[lo:hi])
    best = (-1, 0, 0.0)
    mid = black.shape[1] / 2.0
    for s in np.arange(-0.012, 0.0121, 0.0005):
        r0 = np.round(ys - s * (xs - mid)).astype(int)
        r0 = r0[(r0 >= 0) & (r0 < hi - lo)]
        cnt = np.bincount(r0, minlength=hi - lo)
        k = int(np.argmax(cnt))
        if cnt[k] > best[0]:
            best = (int(cnt[k]), k, s)
    return lo + best[1]


def axes(black, y_labels):
    """Frame lines (with the scan's small skew), ticks, and an affine map from
    pixels to (M_s, p_s/p_a) fitted by least squares."""
    h, w = black.shape
    xa = longest_line(black.T, 0, w // 2)
    ya = longest_line(black, h // 2, h)
    # bottom frame: row = b0 + b1 * column; left frame: column = l0 + l1 * row
    b0, b1, bx0, bx1 = trace(black, xa + 20, w - 1, ya, True)
    # left frame traced upward from just above the bottom frame
    pos, rows, cols = xa, [], []
    for y in range(int(b0 + b1 * xa) - 20, 0, -1):
        win = black[y, pos - 3 : pos + 4]
        hit = np.nonzero(win)[0]
        if len(hit) == 0:
            continue
        pos = pos - 3 + int(round(hit.mean()))
        rows.append(y)
        cols.append(pos)
    l1, l0 = np.polyfit(rows, cols, 1)
    ytop = min(rows)
    row_b = lambda x: b0 + b1 * x
    col_l = lambda y: l0 + l1 * y
    # p_s/p_a ticks: short strokes right of the left frame
    band = np.zeros(h, bool)
    for y in range(ytop, int(row_b(xa)) - 10):
        c = int(round(col_l(y)))
        band[y] = black[y, c + TICK_IN[0] : c + TICK_IN[1]].mean() >= TICK_FILL
    yt = sorted((c for c, n in runs(band) if n <= 10), reverse=True)
    # M_s ticks: short strokes above the bottom frame
    band = np.zeros(w, bool)
    xstart = int(round(col_l(row_b(xa)))) + 10
    for x in range(xstart, bx1 + 1):
        r = int(round(row_b(x)))
        band[x] = black[r - TICK_IN[1] : r - TICK_IN[0], x].mean() >= TICK_FILL
    xt = sorted(c for c, n in runs(band) if n <= 10)
    # Keep the strokes on the even tick spacing: the top tick and the frame
    # corner fix the spacing; a symbol touching the frame is dropped here.
    corner_r = row_b(col_l(row_b(xa)))
    if yt:
        d = (corner_r - min(yt)) / (len(y_labels) - 1)
        yt = [y for y in yt if abs((corner_r - y) / d - round((corner_r - y) / d)) < 0.05]
    if xt:
        corner_c = col_l(corner_r)
        d = (max(xt) - corner_c) / (len(MACH_TICKS) - 1)
        xt = [x for x in xt if abs((x - corner_c) / d - round((x - corner_c) / d)) < 0.05]
    if len(yt) != len(y_labels) - 1:
        raise SystemExit(f"found {len(yt)} p_s/p_a ticks above the frame, expected {len(y_labels) - 1}: {yt}")
    if len(xt) != len(MACH_TICKS) - 1:
        raise SystemExit(f"found {len(xt)} M_s ticks right of the frame, expected {len(MACH_TICKS) - 1}: {xt}")
    # Calibration points: ticks on their frame; the left frame is M_s = 1.0 and
    # the bottom frame p_s/p_a = 0.1 along their whole length.
    corner_y = (b0 + b1 * l0) / (1 - b1 * l1)
    corner_x = col_l(corner_y)
    ms_pts = [(corner_x, corner_y, MACH_TICKS[0]), (col_l(ytop), ytop, MACH_TICKS[0])]
    ms_pts += [(x, row_b(x), m) for x, m in zip(xt, MACH_TICKS[1:])]
    r_pts = [(corner_x, corner_y, y_labels[0]), (bx1, row_b(bx1), y_labels[0])]
    r_pts += [(col_l(y), y, v) for y, v in zip(yt, y_labels[1:])]

    def affine(pts):
        A = np.array([[1.0, px, py] for px, py, _ in pts])
        v = np.array([val for _, _, val in pts])
        coef, *_ = np.linalg.lstsq(A, v, rcond=None)
        return coef, float(np.max(np.abs(A @ coef - v)))

    cm, rx = affine(ms_pts)
    cr, ry = affine(r_pts)
    return dict(corner=(corner_x, corner_y), xt=xt, yt=yt, skew_bottom=b1, skew_left=l1,
                cm=cm, cr=cr, rx=rx, ry=ry, ytop=ytop, xright=bx1, row_b=row_b, col_l=col_l)


def holes(grey, box):
    closed = grey.point(lambda v: 0 if v < 128 else 255).filter(ImageFilter.MinFilter(3))
    ImageDraw.floodfill(closed, (0, 0), 128)
    a = np.array(closed)
    inside = a == 255
    x0, y0, x1, y1 = box
    mask = np.zeros_like(inside)
    mask[y0:y1, x0:x1] = True
    inside &= mask
    h, w = inside.shape
    seen = np.zeros_like(inside)
    out = []
    for sy, sx in zip(*np.nonzero(inside)):
        if seen[sy, sx]:
            continue
        q = deque([(sy, sx)])
        seen[sy, sx] = True
        pts = []
        while q:
            y, x = q.popleft()
            pts.append((y, x))
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                yy, xx = y + dy, x + dx
                if 0 <= yy < h and 0 <= xx < w and inside[yy, xx] and not seen[yy, xx]:
                    seen[yy, xx] = True
                    q.append((yy, xx))
        if len(pts) < MIN_HOLE:
            continue
        p = np.array(pts)
        out.append(dict(n=len(p), cx=float(p[:, 1].mean()), cy=float(p[:, 0].mean()),
                        size=int(max(np.ptp(p[:, 1]), np.ptp(p[:, 0])) + 1)))
    return out


def digitize(png, y_labels):
    grey = Image.open(png).convert("L").rotate(-90, expand=True)
    black = np.array(grey) < 128
    cal = axes(black, y_labels)
    cx, cy = cal["corner"]
    box = (int(cx) + 6, int(cal["ytop"]) - 10, int(cal["xright"]) + 10, int(cy) - 6)
    hs = holes(grey, box)
    half_px = 0.5 * float(np.percentile([h["size"] for h in hs], 90)) + OUTLINE
    med = float(np.median([h["n"] for h in hs]))
    cm, cr = cal["cm"], cal["cr"]
    ux = float(np.hypot(cm[1], cm[2])) * half_px + cal["rx"]
    uy = float(np.hypot(cr[1], cr[2])) * half_px + cal["ry"]
    pts = []
    for h in sorted(hs, key=lambda h: (h["cx"], h["cy"])):
        # keep only insides between the frames (left of the frame or below it is outside the plot)
        if h["cx"] <= cal["col_l"](h["cy"]) + 6 or h["cy"] >= cal["row_b"](h["cx"]) - 6:
            continue
        m = cm[0] + cm[1] * h["cx"] + cm[2] * h["cy"]
        r = cr[0] + cr[1] * h["cx"] + cr[2] * h["cy"]
        pts.append((round(m, 4), round(r, 4), h["n"], h["n"] < 0.5 * med))
    return cal, half_px, ux, uy, pts


def main():
    pdf, out = Path(sys.argv[1]), Path(sys.argv[2])
    got = sha256(pdf)
    if got != PDF_SHA256:
        raise SystemExit(f"{pdf}: sha256 {got}, expected {PDF_SHA256}")
    ver = subprocess.run(["pdftoppm", "-v"], capture_output=True, text=True).stderr.splitlines()[0].strip()
    tool_sha = sha256(Path(__file__))
    L = []
    L.append("# C133 (D-91): turbulent separation points of NASA TP-1207, read from the page")
    L.append("# images by tools/c133_digitize_tp1207.py. Generated; do not edit by hand.")
    L.append("# Columns of points: [M_s, p_s/p_a, inside_px, partial]. u_ms and u_ratio are")
    L.append("# the uncertainty of every point of the figure (see the tool's docstring).")
    L.append("source:")
    L.append('  title: "E. L. Morrisette, T. J. Goldberg, Turbulent-Flow Separation Criteria for Overexpanded Supersonic Nozzles, NASA TP-1207, NASA Langley Research Center, August 1978"')
    L.append("  ntrs: 19780022611")
    L.append("  url: https://ntrs.nasa.gov/api/citations/19780022611/downloads/19780022611.pdf")
    L.append("  retrieved: 2026-12-18")
    L.append(f"  pdf_sha256: {got}")
    L.append("  pages: 42")
    L.append("tool:")
    L.append("  path: tools/c133_digitize_tp1207.py")
    L.append(f"  sha256: {tool_sha}")
    L.append(f'  render: "pdftoppm -r {DPI} -f N -l N -png (poppler {ver})"')
    L.append(f"  min_hole_px: {MIN_HOLE}")
    L.append(f"  outline_px: {OUTLINE}")
    L.append('  limits: "Overlapping symbols can merge into one inside or split one inside into two, so counts in dense clusters are not exact. The symbol key (Table I, which reference a point comes from) is not read. Solid (laminar) symbols are not read."')
    L.append("figures:")
    with tempfile.TemporaryDirectory() as tmp:
        for fid, page, printed, caption, ylab in FIGURES:
            png = render(pdf, page, tmp)
            cal, half_px, ux, uy, pts = digitize(png, ylab)
            L.append(f"  {fid}:")
            L.append(f"    pdf_page: {page}")
            L.append(f"    printed_page: {printed}")
            L.append(f'    caption: "{caption}"')
            L.append(f"    page_png_sha256: {sha256(png)}")
            L.append("    calibration:")
            L.append(f"      corner_px: [{cal['corner'][0]:.1f}, {cal['corner'][1]:.1f}]")
            L.append(f"      skew_bottom_frame: {cal['skew_bottom']:.6f}")
            L.append(f"      skew_left_frame: {cal['skew_left']:.6f}")
            L.append(f"      ms_ticks_px: [{', '.join(f'{v:.1f}' for v in cal['xt'])}]")
            L.append(f"      ms_labels: [{', '.join(f'{v:.1f}' for v in MACH_TICKS[1:])}]")
            L.append(f"      ratio_ticks_px: [{', '.join(f'{v:.1f}' for v in cal['yt'])}]")
            L.append(f"      ratio_labels: [{', '.join(f'{v:.1f}' for v in ylab[1:])}]")
            L.append(f"      ms_affine: [{', '.join(f'{v:.9g}' for v in cal['cm'])}]")
            L.append(f"      ratio_affine: [{', '.join(f'{v:.9g}' for v in cal['cr'])}]")
            L.append(f"      ms_residual: {cal['rx']:.5f}")
            L.append(f"      ratio_residual: {cal['ry']:.5f}")
            L.append(f"    half_symbol_px: {half_px:.1f}")
            L.append(f"    u_ms: {ux:.4f}")
            L.append(f"    u_ratio: {uy:.4f}")
            L.append(f"    count: {len(pts)}")
            L.append("    points:")
            for m, r, n, part in pts:
                L.append(f"      - [{m:.4f}, {r:.4f}, {n}, {'true' if part else 'false'}]")
    out.write_text("\n".join(L) + "\n", encoding="utf-8")
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
