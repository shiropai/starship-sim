"""Ares I-X Fig. 15 (NTRS 20110005493 p. 18): Mach at the peak of C_AF.
The y axis carries no numbers (scale removed), so only the Mach of the peak
of each curve is read. x calibration: the centres of the tick labels
0.00..5.00 (found as dark-text column clusters on the label row)."""
import sys, json, numpy as np
from PIL import Image
a = np.array(Image.open(sys.argv[1]).convert('RGB')).astype(int)
R, G, B = a[..., 0], a[..., 1], a[..., 2]
H, W = R.shape
# plot frame: search the label row "0.00 0.50 ... 5.00" below the plot
dark = (R < 90) & (G < 90) & (B < 90)
rows = int(sys.argv[2]), int(sys.argv[3])      # label row band
band = dark[rows[0]:rows[1]]
cols = np.nonzero(band.any(axis=0))[0]
groups, cur = [], [cols[0]]
for c in cols[1:]:
    if c - cur[-1] > 30: groups.append(cur); cur = [c]
    else: cur.append(c)
groups.append(cur)
centres = [(g[0] + g[-1]) / 2 for g in groups]
labels = np.arange(len(centres)) * 0.5
p = np.polyfit(centres, labels, 1); res = np.polyval(p, centres) - labels
mach = lambda c: np.polyval(p, c)
top, bot = int(sys.argv[4]), int(sys.argv[5])  # plot rows to search
x0, x1 = int(sys.argv[6]), int(sys.argv[7])    # plot cols to search (legend excluded by rows)
red = (R > 200) & (G < 80) & (B < 80)
blk = dark
out = {'label_centres_px': [round(c, 1) for c in centres], 'mach_per_px': p[0], 'label_fit_max_abs_residual_mach': float(np.abs(res).max())}
for name, m in [('flight_reconstruction_red', red), ('ftv_database_black', blk)]:
    sub = m[top:bot, x0:x1]
    cs = np.nonzero(sub.any(axis=0))[0]
    first = np.array([np.nonzero(sub[:, c])[0][0] for c in cs])
    rmin = first.min(); peak = cs[first <= rmin + 2]
    out[name] = {'top_row_px': int(top + rmin), 'peak_cols_px': [int(x0 + peak.min()), int(x0 + peak.max())],
                 'mach_peak': round(float(mach(x0 + peak.mean())), 3), 'mach_span_within_2px': [round(float(mach(x0 + peak.min())), 3), round(float(mach(x0 + peak.max())), 3)]}
print(json.dumps(out, indent=1))
