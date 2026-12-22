"""Axis calibration of BLM1994 Fig. 11 (shared by fig11_digitize.py and fig11_curve.py)."""
import numpy as np

def calibrate(im):
    H, W = im.shape
    xt_cols = [105.5, 389.5, 675.0, 959.0, 1246.5, 1532.5, 1820.5]   # decade ticks 1e-5..1e1
    m, b = -0.01323, 938.66                                            # bottom edge of x axis line
    axis_mid = lambda c: m * c + b - 1.5                               # axis line is 4 px thick
    yt_rows = [935.5, 759.5, 585.5, 411.5, 235.5, 62.5]                # ticks 0..25 (at col 108-125)
    def y_axis_col(r):
        row = np.nonzero(im[int(round(r)), 80:115])[0]
        return 80 + row.mean() if len(row) else np.nan
    P, D = [], []
    for i, c in enumerate(xt_cols):
        P.append((c, axis_mid(c))); D.append((-5 + i, 0.0))
    for j, r in enumerate(yt_rows):
        P.append((y_axis_col(r), r)); D.append((-5.0, 5.0 * j))
    P, D = np.array(P), np.array(D)
    A = np.hstack([P, np.ones((len(P), 1))])
    coef, *_ = np.linalg.lstsq(A, D, rcond=None)
    res = A @ coef - D
    to_data = lambda c, r: np.array([c, r, 1.0]) @ coef
    return coef, res
