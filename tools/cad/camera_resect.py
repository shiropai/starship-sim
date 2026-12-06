"""C63 (M0, ruling 21 §4): camera resection for photo comparison, and its
self-test on synthetic images of known pose.

Model: pinhole camera, square pixels, principal point at the image centre,
focal length f [px] and one radial distortion term k1 on the normalised
image coordinates (x_d = x (1 + k1 r²)). Unknowns: rotation (Rodrigues
vector), translation, f, k1 (k1 only when `radial=True`, for wide lenses).

  resect(X, u, size, f=None, radial=False)
    X: N x 3 world points [m], u: N x 2 pixels, size: (width, height).
    With f unknown: N >= 6 non-coplanar points; start from the direct linear
    transform (Hartley & Zisserman 2nd ed. §7.1, algorithm 7.1) and refine all
    parameters by Levenberg-Marquardt on the reprojection error.
    With a trusted EXIF focal length f: N >= 4; Levenberg-Marquardt from 64
    starting rotations, best final cost kept.
    Returns dict: rvec, t, f, k1, rms_px (reprojection RMS over the points).

Self-test (run as a script): the 3D points are features of the Super Heavy
skeleton from data/models/dimensions.yaml (engine centres on the three rings
at the exit plane, grid-fin pivot height, body top rim), seen by cameras at
known poses; the true projections get Gaussian pick noise and the resection
must give RMS <= 1.5 sigma_pick in every trial. sigma_pick and the RMS are
both 2-D distances (pixels): sigma_pick is the RMS distance of repeated picks
of one point from their mean, so each axis has sigma_pick / sqrt(2) (ruling 21 §4,
fixed before the first run). The synthetic "renders" are exact projections
of known 3D points (no rasterisation); a rendered-image test follows when
the asset GLBs exist.

Usage: tools/.venv/bin/python -I tools/cad/camera_resect.py OUT.json
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parents[2]


def rodrigues(r):
    th = np.linalg.norm(r)
    if th < 1e-12:
        return np.eye(3)
    k = r / th
    K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    return np.eye(3) + math.sin(th) * K + (1 - math.cos(th)) * K @ K


def rot_to_vec(R):
    c = max(-1.0, min(1.0, (np.trace(R) - 1) / 2))
    th = math.acos(c)
    if th < 1e-12:
        return np.zeros(3)
    v = np.array([R[2, 1] - R[1, 2], R[0, 2] - R[2, 0], R[1, 0] - R[0, 1]]) / (2 * math.sin(th))
    return v * th


def project(p, X, size):
    rvec, t, f, k1 = p[:3], p[3:6], p[6], p[7]
    Xc = X @ rodrigues(rvec).T + t
    x = Xc[:, :2] / Xc[:, 2:3]
    r2 = (x ** 2).sum(1, keepdims=True)
    x = x * (1 + k1 * r2)
    return f * x + np.array(size) / 2.0


def lm(p, X, u, size, free, iters=200):
    lam = 1e-3
    p = p.copy()

    def res(q):
        return (project(q, X, size) - u).ravel()

    r = res(p)
    cost = r @ r
    for _ in range(iters):
        J = np.zeros((r.size, len(free)))
        for j, i in enumerate(free):
            h = 1e-6 * max(1.0, abs(p[i]))
            q = p.copy()
            q[i] += h
            J[:, j] = (res(q) - r) / h
        A = J.T @ J
        g = J.T @ r
        while True:
            step = np.linalg.solve(A + lam * np.diag(np.diag(A) + 1e-12), -g)
            q = p.copy()
            q[free] += step
            rq = res(q)
            cq = rq @ rq
            if cq < cost:
                p, r, cost = q, rq, cq
                lam = max(lam / 10, 1e-12)
                break
            lam *= 10
            if lam > 1e12:
                return p, cost
        if np.abs(step).max() < 1e-12:
            break
    return p, cost


def dlt(X, u, size):
    """Normalised DLT (Hartley & Zisserman alg. 7.1 with data normalisation,
    §4.4.4), then P = K [R | t] by RQ decomposition; sign chosen so the
    points are in front of the camera."""
    c = np.array(size) / 2.0
    uc = u - c
    s2 = math.sqrt(2) / np.mean(np.linalg.norm(uc, axis=1))
    m3 = X.mean(0)
    s3 = math.sqrt(3) / np.mean(np.linalg.norm(X - m3, axis=1))
    T2 = np.diag([s2, s2, 1.0])
    T3 = np.eye(4) * s3
    T3[3, 3] = 1.0
    T3[:3, 3] = -s3 * m3
    Xn = (X - m3) * s3
    un = uc * s2
    A = []
    for (x, y, z), (a, b) in zip(Xn, un):
        A.append([x, y, z, 1, 0, 0, 0, 0, -a * x, -a * y, -a * z, -a])
        A.append([0, 0, 0, 0, x, y, z, 1, -b * x, -b * y, -b * z, -b])
    Pn = np.linalg.svd(np.array(A))[2][-1].reshape(3, 4)
    P = np.linalg.inv(T2) @ Pn @ T3
    for sign in (1.0, -1.0):
        Ps = sign * P
        M = Ps[:, :3]
        q, rr = np.linalg.qr(np.flipud(M).T)
        K = np.flipud(np.fliplr(rr.T))
        R = np.flipud(q.T)
        S = np.diag(np.sign(np.diag(K)))
        K, R = K @ S, S @ R
        if np.linalg.det(R) < 0:
            continue
        t = np.linalg.solve(K, Ps[:, 3])
        if ((X @ R.T + t)[:, 2] > 0).mean() > 0.5:
            f = 0.5 * (K[0, 0] + K[1, 1]) / K[2, 2]
            return rot_to_vec(R), t, f
    raise ValueError("DLT found no camera with the points in front")


def resect(X, u, size, f=None, radial=False):
    X, u = np.asarray(X, float), np.asarray(u, float)
    if f is None:
        if len(X) < 6:
            raise ValueError("unknown focal length needs >= 6 points")
        sv = np.linalg.svd(X - X.mean(0), compute_uv=False)
        if sv[2] < 1e-6 * sv[0]:
            raise ValueError("points are coplanar; the focal length needs >= 6 non-coplanar points")
        rvec, t, f0 = dlt(X, u, size)
        # The DLT scale of t is fixed by refitting with f free.
        p0 = np.r_[rvec, t, f0, 0.0]
        free = [0, 1, 2, 3, 4, 5, 6] + ([7] if radial else [])
        p, _ = lm(p0, X, u, size, free)
    else:
        if len(X) < 4:
            raise ValueError("needs >= 4 points")
        best = None
        rng = np.random.default_rng(0)
        centroid = X.mean(0)
        dist = 3.0 * np.linalg.norm(X - centroid, axis=1).max() * f / max(size)
        for _ in range(64):
            rv = rng.normal(size=3)
            rv *= rng.uniform(0, math.pi) / np.linalg.norm(rv)
            t0 = -rodrigues(rv) @ centroid + np.array([0, 0, dist])
            p0 = np.r_[rv, t0, f, 0.0]
            p, cost = lm(p0, X, u, size, [0, 1, 2, 3, 4, 5] + ([7] if radial else []))
            if best is None or cost < best[1]:
                best = (p, cost)
        p = best[0]
    if p[6] < 0:
        # (R, t, f) and (Rz(pi) R, Rz(pi) t, -f) project identically; keep f > 0.
        Rz = np.diag([-1.0, -1.0, 1.0])
        p = np.r_[rot_to_vec(Rz @ rodrigues(p[:3])), Rz @ p[3:6], -p[6], p[7]]
    rms = float(np.sqrt(((project(p, X, size) - u) ** 2).sum(1).mean()))
    return {"rvec": p[:3].tolist(), "t": p[3:6].tolist(), "f": float(p[6]), "k1": float(p[7]), "rms_px": rms}


def skeleton_points():
    import yaml
    dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
    d = lambda k: float(dims[k]["value"])
    pts = []
    for n, key in ((3, "center"), (10, "middle"), (20, "outer")):
        r = d(f"super_heavy.engine_ring_radius_{key}")
        for k in range(0, n, max(1, n // 4)):
            a = 2 * math.pi * k / n
            pts.append((r * math.cos(a), r * math.sin(a), 0.0))
    R, H = d("super_heavy.diameter") / 2, d("super_heavy.height")
    zf = H - d("super_heavy.grid_fin_center_below_top")
    for az in (0, 90, 180):
        a = math.radians(az)
        pts.append((R * math.cos(a), R * math.sin(a), zf))
    for az in (45, 135, 225, 315):
        a = math.radians(az)
        pts.append((R * math.cos(a), R * math.sin(a), H))
    return np.array(pts)


def selftest(out):
    X = skeleton_points()
    size = (4000, 3000)
    rng = np.random.default_rng(63)
    cases = []
    ok = True
    for sigma in (0.5, 1.0, 2.0):
        for mode in ("free_f", "free_f_radial", "exif_f_4pt"):
            worst, pose_err = 0.0, 0.0
            for trial in range(40):
                az = rng.uniform(0, 2 * math.pi)
                el = rng.uniform(-0.15, 0.35)
                dist = rng.uniform(150, 400)
                cam = np.array([dist * math.cos(el) * math.cos(az), dist * math.cos(el) * math.sin(az), 36 + dist * math.sin(el)])
                fwd = (np.array([0, 0, 36.0]) - cam)
                fwd /= np.linalg.norm(fwd)
                right = np.cross(fwd, [0, 0, 1.0])
                right /= np.linalg.norm(right)
                down = np.cross(fwd, right)
                Rt = np.vstack([right, down, fwd])
                f_true = rng.uniform(2500, 9000)
                k1 = -0.08 if mode == "free_f_radial" else 0.0
                p_true = np.r_[rot_to_vec(Rt), -Rt @ cam, f_true, k1]
                sel = X if mode != "exif_f_4pt" else X[[0, 7, len(X) - 6, len(X) - 1]]
                # sigma_pick is the RMS 2-D pick error (a distance, as the
                # reprojection RMS is), so each axis gets sigma / sqrt(2).
                u = project(p_true, sel, size) + rng.normal(0, sigma / math.sqrt(2), (len(sel), 2))
                r = resect(sel, u, size, f=f_true if mode == "exif_f_4pt" else None, radial=(mode == "free_f_radial"))
                worst = max(worst, r["rms_px"] / sigma)
                pose_err = max(pose_err, float(np.linalg.norm(-rodrigues(np.array(r["rvec"])).T @ np.array(r["t"]) - cam)))
            passed = worst <= 1.5
            ok &= passed
            cases.append({"sigma_pick_px": sigma, "mode": mode, "points": int(len(X) if mode != "exif_f_4pt" else 4), "trials": 40,
                          "worst_rms_over_sigma": round(worst, 3), "worst_camera_position_error_m": round(pose_err, 2), "pass": bool(passed)})
    json.dump({"note": "C63 resection self-test (ruling 21 4): synthetic exact projections of Super Heavy skeleton features with Gaussian pick noise; pass = reprojection RMS <= 1.5 sigma_pick in every trial (threshold fixed before the run); sigma_pick and RMS are 2-D distances (per axis sigma_pick / sqrt 2). Not yet on rendered images.",
               "threshold_rms_over_sigma": 1.5, "all_pass": bool(ok), "cases": cases}, open(out, "w"), indent=1)
    open(out, "a").write("\n")
    return ok


if __name__ == "__main__":
    sys.exit(0 if selftest(sys.argv[1]) else 1)
