"""C107: symbols printed on top of each other (supervisor ruling 53, section 4).

  python3 -I tools/c107_overlap.py list         every pair of symbols of one figure and coefficient, at different settings,
                                                closer than half a symbol
  python3 -I tools/c107_overlap.py fit FOLDER   fits both outlines of the ten overlapping C_N pairs of TM X-2508 fig. 9 at the
                                                same time and writes data/reference/c107/readings_corrections.json

FOLDER holds 19720022344.pdf. The outlines are compared with the ink on the 300 dpi page; rows and columns of the printed grid
are left out. The same fit on single symbols (C_m of the same figure) gives the sizes and the mean offset, which is taken off.
The reading error of each point stays the 2 px bound of the first reading. Needs numpy, scipy, PIL and pdftoppm.
"""
import collections
import itertools
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
READINGS = os.path.join(HERE, '../data/reference/c107/readings_figures.json')
CORRECTIONS = os.path.join(HERE, '../data/reference/c107/readings_corrections.json')
FIGURE, PDF_PAGE = 'F9', 29
PAIRS = ((-20, -10), (0, 10))
ALPHAS = (15, 18, 20, 30, 40)
SINGLE_ALPHAS = {-20: (40, 45, 50), -10: (40, 45, 50), 0: (40, 45, 50), 10: (40, 45)}  # the last triangle touches a frame line
KIND = {-20: 'circle', -10: 'square', 0: 'diamond', 10: 'triangle'}
SIZES = {'circle': 10.0, 'square': 9.0, 'diamond': 13.0, 'triangle': (11.0, 18.0)}  # best of a scan on the single symbols, px
HALF, LINE_HALF_WIDTH = 17, 1.55
COLUMN_DARK, ROW_DARK = 0.45, 0.55


def points():
    with open(READINGS) as f:
        return json.load(f)['points']


def symbol_size(p):
    return max(p['size']) if isinstance(p['size'], list) else p['size']


def close_pairs():
    groups = collections.defaultdict(list)
    for p in points():
        groups[p['set'], p['figure'], p['coefficient']].append(p)
    for name, group in groups.items():
        for p, q in itertools.combinations(group, 2):
            if p['case'] == q['case'] or not p['px'] or not q['px']:
                continue
            distance = ((p['px'][0] - q['px'][0]) ** 2 + (p['px'][1] - q['px'][1]) ** 2) ** 0.5
            if distance < max(symbol_size(p), symbol_size(q)) / 2:
                yield name, p['case'], q['case'], p['alpha'], distance


def fit_all(folder):
    import numpy as np
    from PIL import Image
    from scipy.optimize import minimize

    with tempfile.TemporaryDirectory() as tmp:
        page = os.path.join(tmp, 'page')
        subprocess.run(['pdftoppm', '-r', '300', '-f', str(PDF_PAGE), '-l', str(PDF_PAGE), '-gray', '-png', '-singlefile',
                        os.path.join(folder, '19720022344.pdf'), page], check=True)
        ink = 1 - np.asarray(Image.open(page + '.png').convert('L'), float) / 255

    def outline(kind):
        s = SIZES[kind]
        if kind == 'circle':
            t = np.linspace(0, 2 * np.pi, 160, endpoint=False)
            return np.c_[s * np.cos(t), s * np.sin(t)]
        corners = {'square': [(-1, -1), (1, -1), (1, 1), (-1, 1)], 'diamond': [(0, -1), (1, 0), (0, 1), (-1, 0)]}.get(kind)
        # triangle about the centre of its area, as in the first reading
        v = np.array(corners, float) * s if corners else np.array([(0, -s[1] * 2 / 3), (s[0], s[1] / 3), (-s[0], s[1] / 3)])
        part = np.linspace(0, 1, 160 // len(v), endpoint=False)[:, None]
        return np.concatenate([v[i] + (v[(i + 1) % len(v)] - v[i]) * part for i in range(len(v))])

    rows, columns = np.mgrid[0:2 * HALF, 0:2 * HALF]

    def fit(kinds, x, y):
        x0, y0, n = int(x) - HALF, int(y) - HALF, 2 * HALF
        window = ink[y0:y0 + n, x0:x0 + n]
        tall, wide = ink[y0 - 60:y0 + n + 60, x0:x0 + n], ink[y0:y0 + n, x0 - 60:x0 + n + 60]
        column = np.r_[tall[:55], tall[-55:]].mean(0) > COLUMN_DARK
        row = np.c_[wide[:, :55], wide[:, -55:]].mean(1) > ROW_DARK
        used = ~(column[None, :] | row[:, None])
        shapes = [outline(k) for k in kinds]

        def misfit(p):
            drawn = np.zeros((n, n))
            for i, shape in enumerate(shapes):
                at = shape + p[2 * i:2 * i + 2]
                d = np.sqrt((columns[..., None] + x0 - at[:, 0]) ** 2 + (rows[..., None] + y0 - at[:, 1]) ** 2).min(-1)
                drawn = np.maximum(drawn, np.clip(LINE_HALF_WIDTH - d, 0, 1))
            return ((drawn - window) ** 2)[used].mean()

        starts = itertools.product((-2, 0, 2), repeat=2 * len(kinds))
        best = min((minimize(misfit, np.array(s, float) + np.tile([x, y], len(kinds)), method='Nelder-Mead',
                             options={'xatol': 0.05, 'fatol': 1e-5, 'maxiter': 250}) for s in starts), key=lambda r: r.fun)
        return best.fun, best.x.reshape(-1, 2)

    with open(READINGS) as f:
        axis = json.load(f)['figures']
    find = {(p['coefficient'], p['case'], round(p['alpha'])): p for p in points() if p['figure'] == FIGURE}
    offsets = {}
    for case, alphas in SINGLE_ALPHAS.items():
        shifts = [fit([KIND[case]], *find['Cm', case, a]['px'])[1][0] - find['Cm', case, a]['px'] for a in alphas]
        offsets[case] = np.mean(shifts, 0)
        print('single', case, 'offset', np.round(offsets[case], 2), 'largest departure', np.round(np.abs(shifts - offsets[case]).max(), 2), 'px')
    cn = [p for (c, *_), p in find.items() if c == 'CN']
    px, data = np.array([p['px'] for p in cn]), np.array([[p['alpha'], p['value']] for p in cn])
    axes = np.linalg.lstsq(np.c_[px, np.ones(len(px))], data, rcond=None)[0]  # the page to data map of the first reading
    out = []
    for pair in PAIRS:
        for a in ALPHAS:
            old = [find['CN', c, a] for c in pair]
            cost, at = fit([KIND[c] for c in pair], *np.mean([p['px'] for p in old], 0))
            for case, p, xy in zip(pair, old, at):
                xy = xy - offsets[case]
                alpha, value = np.array([*xy, 1.0]) @ axes
                out.append({'set': 'F', 'figure': FIGURE, 'case': case, 'coefficient': 'CN', 'alpha_first': p['alpha'], 'value_first': p['value'],
                            'alpha': round(float(alpha), 4), 'value': round(float(value), 5), 'px': [round(float(v), 1) for v in xy], 'misfit': round(float(cost), 3)})
                print(case, a, 'value', p['value'], '->', out[-1]['value'], 'misfit', out[-1]['misfit'])
    assert FIGURE in axis
    with open(CORRECTIONS, 'w') as f:
        json.dump({'note': 'Second reading of ten overlapping pairs, supervisor ruling 53 section 4; tools/c107_overlap.py. Errors as in the first reading.',
                   'points': out}, f, indent=1)
        f.write('\n')


if __name__ == '__main__':
    if sys.argv[1] == 'fit':
        fit_all(sys.argv[2])
    else:
        found = list(close_pairs())
        for name, n in collections.Counter(f[0] for f in found).items():
            print(*name, n)
        for f in found:
            if f[0][0] != 'H':
                print(*f[0], f[1], f[2], f'alpha {f[3]:.1f} distance {f[4]:.1f} px')
