"""Trace the model curve of BLM1994 Fig. 11 at the seven decade ticks (an
independent check of the axis calibration: the curve values follow from
eqs. 15-16, not from this digitization)."""
import sys, json, numpy as np
from PIL import Image
im = np.array(Image.open(sys.argv[1]).convert('L')) < 128
sys.path.insert(0, __import__('os').path.dirname(__file__))
from fig11_axes import calibrate
coef, res = calibrate(im)
# solve (c, r) for given (L, y): data = [c r 1] @ coef
M = coef[:2, :].T; t = coef[2, :]
def px(L, y): return np.linalg.solve(M, np.array([L, y]) - t)
out = []
for L in range(-5, 2):
    runs = []
    for dc in (-2, -1, 0, 1, 2):
        c0, _ = px(L, 10.0)
        c = int(round(c0)) + dc
        col = im[:, c]
        r = 20
        while r < im.shape[0] - 5:
            if col[r]:
                s = r
                while r < im.shape[0] and col[r]: r += 1
                runs.append((c, s, r - 1))
            r += 1
    out.append({'log10_kn': L, 'runs': runs})
print(json.dumps(out))
