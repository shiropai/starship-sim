"""Ruling 16 step 1: geometry of the webcast attitude widget (sphere outline
and horizon ellipse) from a static image (10th-percentile over many frames,
so the moving vehicle icon drops out).

Usage: python -I tools/aoa/widget_geometry.py STATIC.pgm
Fits the sphere outline (circle) and the horizon ellipse by RANSAC on line
pixels; prints centre, radius, ellipse axes, axis ratio b/a, tilt, and the
camera elevation e = asin(b/a) for an orthographic view of a horizontal
great circle (its image is an ellipse with semi-major axis equal to the
sphere radius; a perspective view would make the major axis shorter than
the sphere radius, which the fit checks).
"""
import sys

import numpy as np


def read(p):
    b = open(p, "rb").read()
    parts = b.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    return np.frombuffer(parts[3], dtype=np.uint8).reshape(h, w).astype(float)


def fit_conic(x, y):
    D = np.vstack([x * x, x * y, y * y, x, y, np.ones_like(x)]).T
    _, _, vt = np.linalg.svd(D)
    return vt[-1]


def conic_params(c):
    A, B, C, Dx, Ey, F = c
    M = np.array([[A, B / 2], [B / 2, C]])
    x0, y0 = np.linalg.solve(2 * M, [-Dx, -Ey])
    Fc = F + Dx * x0 / 2 + Ey * y0 / 2
    w, v = np.linalg.eigh(M)
    ax = np.sqrt(-Fc / w)
    i = np.argmax(ax)
    return x0, y0, ax.max(), ax.min(), np.degrees(np.arctan2(v[1, i], v[0, i]))


def residual(c, x, y):
    A, B, C, Dx, Ey, F = c
    val = A * x * x + B * x * y + C * y * y + Dx * x + Ey * y + F
    gx, gy = 2 * A * x + B * y + Dx, B * x + 2 * C * y + Ey
    return np.abs(val) / np.maximum(np.hypot(gx, gy), 1e-9)


def ransac(x, y, n, it=4000, tol=0.8, circle=False, seed=1):
    rng = np.random.default_rng(seed)
    best = None
    for _ in range(it):
        idx = rng.choice(len(x), n, replace=False)
        if circle:
            A = np.vstack([x[idx], y[idx], np.ones(n)]).T
            s, *_ = np.linalg.lstsq(A, -(x[idx] ** 2 + y[idx] ** 2), rcond=None)
            c = np.array([1, 0, 1, s[0], s[1], s[2]])
        else:
            c = fit_conic(x[idx], y[idx])
            if c[1] ** 2 - 4 * c[0] * c[2] >= 0:
                continue
        r = residual(c, x, y)
        inl = r < tol
        if best is None or inl.sum() > best[1].sum():
            best = (c, inl)
    c, inl = best
    if not circle:
        c = fit_conic(x[inl], y[inl])
    return c, inl


if __name__ == "__main__":
    img = read(sys.argv[1])
    thr = np.percentile(img, 85)
    ys, xs = np.nonzero(img > thr)
    x, y = xs.astype(float), -ys.astype(float)  # y up
    cc, cin = ransac(x, y, 3, circle=True, tol=0.7)
    cx, cy = -cc[3] / 2, -cc[4] / 2
    R = np.sqrt(cx * cx + cy * cy - cc[5])
    rest = ~cin & (np.hypot(x - cx, y - cy) < R - 2) & (np.hypot(x - cx, y - cy) > 0.35 * R)
    ec, ein = ransac(x[rest], y[rest], 5, tol=0.7)
    x0, y0, a, b, tilt = conic_params(ec)
    print(f"sphere centre ({cx:.2f}, {-cy:.2f}) px, radius {R:.2f} px, {cin.sum()} pixels")
    print(f"horizon ellipse centre ({x0:.2f}, {-y0:.2f}), a {a:.2f}, b {b:.2f}, b/a {b/a:.4f}, tilt {tilt:.2f} deg, {ein.sum()} pixels")
    print(f"a/R {a/R:.4f} (1 for orthographic); camera elevation asin(b/a) = {np.degrees(np.arcsin(b/a)):.2f} deg")
