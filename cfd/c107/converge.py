"""Convergence and mesh error of the elevon increments (docs/findings/C107_euler_plan.md, sections 4 and 5, ruling 55 with additions).
The only measured numbers used are the sizes of the increments that set the 1 % and 10 % limits. usage: converge.py WORKDIR ALPHA..."""
import csv, glob, math, sys
RATIO = 1.32  # nominal; the real one comes from the element counts, and the larger error of the two is used
COUNT = {'c': (608454, 607340), 'm': (1390835, 1389380), 'f': (3179867, 3180934)}  # elevon -10, +10 deg; NELEM of the six meshes
REAL = tuple((sum(COUNT[b]) / sum(COUNT[a])) ** (1 / 3) for a, b in ('cm', 'mf'))
# measured size of the -10 to +10 deg increment, data/reference/c107/comparison_corrected.json, fig. 9
SIZE = {'30.17': {'CA': 0.0250, 'Cm': 0.0241, 'CN': 0.0587}, '50.21': {'CA': 0.0367, 'Cm': 0.0251, 'CN': 0.1707}}
COLUMN = {'CA': 'CFx', 'CN': 'CFz', 'Cm': 'CMy'}


def history(folder):
    rows = []
    for f in sorted(glob.glob(f'{folder}/history_*.csv'), key=lambda q: int(q.split('_')[-1].split('.')[0])):
        r = list(csv.reader(open(f)))
        head = [c.strip().strip('"') for c in r[0]]
        rows += [{k: float(q[head.index(c)]) for k, c in [*COLUMN.items(), ('res', 'rms[Rho]')]} for q in r[1:] if len(q) == len(head)]
    return rows


def state(folder, size):
    h = history(folder)
    tail = h[-500:]
    out = {'steps': len(h), 'drop': h[0]['res'] - max(q['res'] for q in tail)}
    for k in COLUMN:
        v = [q[k] for q in tail]
        out[k] = v[-1]
        out[k + ' ok'] = len(h) >= 1000 and max(v) - min(v) < 0.01 * size[k] and out['drop'] >= 3
        out[k + ' span'] = (max(v) - min(v)) / size[k]
    return out


def order(a, b, r):
    """Observed order p: a/b = r2^p (r1^p - 1)/(r2^p - 1), with r1 = coarse/medium and r2 = medium/fine step; a and b have the same sign."""
    gap = lambda p: r[1]**p * (r[0]**p - 1) / (r[1]**p - 1) - abs(a / b)
    lo, hi = -20.0, 20.0
    for _ in range(80):
        mid = (lo + hi) / 2 or 1e-9
        lo, hi = (lo, mid) if gap(mid) > 0 else (mid, hi)
    return (lo + hi) / 2


def mesh_error(c, m, f, r=(RATIO, RATIO)):
    """(fine error, medium error, how), increments on the coarse, medium and fine mesh."""
    a, b = m - c, f - m
    biggest = max(abs(a), abs(b), abs(f - c))
    if a * b <= 0:
        return 3 * biggest, 3 * biggest, 'not monotone, 3 x largest difference'
    p = order(a, b, r)
    if p < 0.5:
        return 3 * biggest, 3 * biggest, f'order {p:.2f} below 0.5, 3 x largest difference'
    q, safety = (p, 1.25) if p <= 2 else (2.0, 3.0)
    fine = safety * abs(b) / (r[1]**q - 1)
    return fine, fine * r[1]**q, f'order {p:.2f}, used {q:.2f}, safety {safety}'


if __name__ == '__main__':
    work, passed = sys.argv[1], True
    for alpha in sys.argv[2:]:
        s = {d + l: state(f'{work}/{d}{l}@{alpha}', SIZE[alpha]) for d in ('m10', 'p10') for l in 'cmf'}
        for n, q in s.items():
            print(alpha, n, q['steps'], 'steps, residual drop %.1f' % q['drop'], ' '.join('%s %.5f (span %.2f %%, %s)' % (k, q[k], 100 * q[k + ' span'], 'ok' if q[k + ' ok'] else 'NOT CONVERGED') for k in COLUMN))
        for k in COLUMN:
            inc = [s['p10' + l][k] - s['m10' + l][k] for l in 'cmf']
            both = [mesh_error(*inc), mesh_error(*inc, REAL)]
            print(alpha, k, 'step ratio 1.32: %.6f, real %.4f/%.4f: %.6f' % (both[0][0], *REAL, both[1][0]))
            fine, medium, how = max(both)
            ok = fine < 0.10 * SIZE[alpha][k] and all(q[k + ' ok'] for q in s.values())
            passed &= ok or k == 'CN'
            print(alpha, k, 'increment c/m/f %.5f %.5f %.5f' % tuple(inc), 'mesh error fine %.1f %% medium %.1f %% of the measured size;' % (100 * fine / SIZE[alpha][k], 100 * medium / SIZE[alpha][k]), how, 'OK' if ok else 'NO', '(not used for the decision)' if k == 'CN' else '')
    print('PHASE 1', 'PASS: go on' if passed else 'STOP: send to the supervisor')
