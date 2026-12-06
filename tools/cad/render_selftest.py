"""C63 end-to-end self-test on Blender-rendered images (ruling 23):
render -> pick -> resection -> re-render -> IoU and Chamfer.

Usage: tools/.venv/bin/python -I tools/cad/render_selftest.py BLENDER MODEL.glb OUT.json

For each of 3 cameras of known pose (Super Heavy skeleton GLB, metres):
  1. Blender renders the silhouette and red marker spheres at 12 feature
     points (tools/blender/render_views.py, Workbench, flat colours, no pixel
     filter); occluded markers are hidden.
  2. "Picking": the centroid of each visible red blob (+0.5 px: Blender
     pixel centres), plus Gaussian pick noise with 2-D RMS sigma_pick (each
     axis sigma_pick / sqrt 2, ruling 23). Blobs are labelled with the point
     they belong to by the nearest true projection (labelling only, as a
     person knows which feature they clicked).
  3. Resection (tools/cad/camera_resect.py, focal length unknown, >= 6 points).
  4. Blender renders the silhouette from the solved camera.
Pass (ruling 21 §4 with ruling 23, fixed before the run), for every camera
and sigma_pick in {1, 2} px:
  * reprojection RMS <= 1.5 sigma_pick;
  * silhouette IoU >= IoU_max = (A - P delta) / (A + P delta), A = true
    silhouette area [px^2], P = its perimeter [px], delta = sqrt 2 sigma_pick;
  * mean symmetric Chamfer distance between the two silhouette edges
    <= sqrt 2 sigma_pick.
"""
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here))
import camera_resect as cr  # noqa: E402

SIZE = (1200, 900)


def look(position, target):
    fwd = np.array(target, float) - np.array(position, float)
    fwd /= np.linalg.norm(fwd)
    right = np.cross(fwd, [0, 0, 1.0])
    right /= np.linalg.norm(right)
    down = np.cross(fwd, right)
    return np.column_stack([right, down, fwd])  # columns = camera axes in world


def render(blender, glb, out, position, R_wc, f, markers):
    cam = {"position": list(map(float, position)), "R_world_cam": R_wc.tolist(), "f_px": float(f), "size": list(SIZE)}
    out.mkdir(parents=True, exist_ok=True)
    (out / "cam.json").write_text(json.dumps(cam))
    cmd = [blender, "-b", "--factory-startup", "--python", str(here.parent / "blender" / "render_views.py"), "--", str(glb), str(out), str(out / "cam.json")]
    subprocess.run(cmd + (["markers"] if markers else []), check=True, capture_output=True)
    return json.loads((out / "scene.json").read_text())


def image(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.uint8).reshape(SIZE[1], SIZE[0], 3)


def blobs(img):
    m = (img[:, :, 0] > 128) & (img[:, :, 1] < 80) & (img[:, :, 2] < 80)
    lab = np.zeros(m.shape, int)
    out = []
    for i, j in zip(*np.nonzero(m)):
        if lab[i, j]:
            continue
        st, pts = [(i, j)], []
        lab[i, j] = 1
        while st:
            a, b = st.pop()
            pts.append((a, b))
            for da, db in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                aa, bb = a + da, b + db
                if 0 <= aa < m.shape[0] and 0 <= bb < m.shape[1] and m[aa, bb] and not lab[aa, bb]:
                    lab[aa, bb] = 1
                    st.append((aa, bb))
        if len(pts) >= 4:
            p = np.array(pts, float)
            out.append((p[:, 1].mean() + 0.5, p[:, 0].mean() + 0.5))
    return np.array(out)


def edges(mask):
    e = mask & ~(np.roll(mask, 1, 0) & np.roll(mask, -1, 0) & np.roll(mask, 1, 1) & np.roll(mask, -1, 1))
    return np.argwhere(e).astype(float)


def chamfer(a, b):
    def one(x, y):
        d = []
        for k in range(0, len(x), 2000):
            d.append(np.sqrt(((x[k:k + 2000, None, :] - y[None, :, :]) ** 2).sum(2)).min(1))
        return np.concatenate(d).mean()
    return 0.5 * (one(a, b) + one(b, a))


def main(blender, glb, out_json):
    rng = np.random.default_rng(2023)
    cams = [((120.0, -180.0, 60.0), (0, 0, 36.0), 2400.0), ((-180.0, -170.0, 25.0), (0, 0, 40.0), 2000.0), ((190.0, 180.0, 90.0), (0, 0, 30.0), 3000.0)]
    cases, ok = [], True
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for ci, (pos, tgt, f) in enumerate(cams):
            R_wc = look(pos, tgt)
            sc = render(blender, glb, tmp / f"c{ci}", pos, R_wc, f, True)
            X = np.array(sc["points"])
            p_true = np.r_[cr.rot_to_vec(R_wc.T), -R_wc.T @ np.array(pos), f, 0.0]
            proj = cr.project(p_true, X, SIZE)
            found = blobs(image(tmp / f"c{ci}" / "markers.png"))
            idx = [int(np.argmin(((proj - b) ** 2).sum(1))) for b in found]
            pick_err = float(np.sqrt(((found - proj[idx]) ** 2).sum(1).mean()))
            truth_mask = image(tmp / f"c{ci}" / "mask.png")[:, :, 0] > 128
            A = float(truth_mask.sum())
            te = edges(truth_mask)
            P = float(len(te))
            for sigma in (1.0, 2.0):
                u = found + rng.normal(0, sigma / math.sqrt(2), found.shape)
                r = cr.resect(X[idx], u, SIZE)
                R_cw = cr.rodrigues(np.array(r["rvec"]))
                C = -R_cw.T @ np.array(r["t"])
                render(blender, glb, tmp / f"c{ci}s{sigma}", C, R_cw.T, r["f"], False)
                m2 = image(tmp / f"c{ci}s{sigma}" / "mask.png")[:, :, 0] > 128
                print(f"camera {ci} sigma {sigma}: {len(found)} markers, rms {r['rms_px']:.3f} px, f {r['f']:.1f}, silhouette {int(m2.sum())} px", file=sys.stderr)
                iou = float((truth_mask & m2).sum() / (truth_mask | m2).sum())
                delta = math.sqrt(2) * sigma
                iou_max = (A - P * delta) / (A + P * delta)
                ch = float(chamfer(te, edges(m2)))
                passed = r["rms_px"] <= 1.5 * sigma and iou >= iou_max and ch <= delta
                ok &= passed
                cases.append({"camera": ci, "sigma_pick_px": sigma, "markers_visible": int(len(found)), "render_pick_error_px": round(pick_err, 3),
                              "rms_px": round(r["rms_px"], 3), "rms_limit_px": 1.5 * sigma, "iou": round(iou, 5), "iou_max": round(iou_max, 5),
                              "chamfer_px": round(ch, 3), "chamfer_limit_px": round(delta, 3), "focal_px_true": f, "focal_px_solved": round(r["f"], 1),
                              "camera_position_error_m": round(float(np.linalg.norm(C - np.array(pos))), 2), "pass": bool(passed)})
    json.dump({"note": "C63 end-to-end self-test on Blender-rendered images (ruling 23): render, pick marker centroids with 2-D RMS noise sigma_pick, resect, re-render, compare silhouettes. Gates fixed before the run.",
               "model": Path(glb).name, "image_size": list(SIZE), "all_pass": bool(ok), "cases": cases}, open(out_json, "w"), indent=1)
    open(out_json, "a").write("\n")
    return ok


if __name__ == "__main__":
    sys.exit(0 if main(*sys.argv[1:]) else 1)
