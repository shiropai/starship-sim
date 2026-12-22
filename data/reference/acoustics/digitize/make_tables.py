"""Rebuild the three SP-8072 tables from the digitizing outputs (Duet, D-49).

Run in a scratch directory after the renders and the scripts below:
  pdftoppm -r 450 -png -f 16 -l 16 sp8072.pdf h16   (fig. 5)  -> h16-16.png
  pdftoppm -r 450 -png -f 20 -l 20 sp8072.pdf h20   (fig. 10) -> h20-20.png
  pdftoppm -r 450 -png -f 23 -l 23 sp8072.pdf h23   (fig. 14) -> h23-23.png
  python3 fit5b.py            -> coef5b.npy (fig. 5 polynomial)
  python3 trace14.py; python3 trace14b.py; python3 trace14c.py
        -> cal14.npy, trace14.npy, trace14c.npy (fig. 14 points)
  fig10_table.py holds the fig. 10 values read with cols10.py.
Then: python3 make_tables.py  -> prints the three tables.
"""
import numpy as np
from fig10_table import T

ST5 = [0.002, 0.0025, 0.00315, 0.004, 0.005, 0.0063, 0.008, 0.01, 0.0125, 0.016, 0.02,
       0.025, 0.0315, 0.04, 0.05, 0.063, 0.08, 0.1, 0.125, 0.16, 0.2, 0.25, 0.315, 0.4,
       0.5, 0.63, 0.8, 1.0, 1.25, 1.6, 2.0, 2.5, 3.15, 4.0, 5.0]
c = np.load('coef5b.npy')
fig5 = [(s, round(float(np.polyval(c, np.log10(s / 0.002) / np.log10(2500))), 1)) for s in ST5]

a = np.load('trace14.npy'); b = np.load('trace14c.npy')
pts = np.r_[a[a[:, 0] <= 0.7][:, :2], b[b[:, 0] > 0.7]]
pts = pts[np.argsort(pts[:, 0])]
ST14 = [0.0015] + ST5[:29] + [1.4, 1.5, 1.6]
fig14 = [(s, round(float(10 ** np.interp(np.log10(s), np.log10(pts[:, 0]), np.log10(pts[:, 1]))), 2))
         for s in ST14]
print('fig5', fig5)
print('fig14', fig14)
print('fig10', T)
