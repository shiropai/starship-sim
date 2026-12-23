"""Verdict of a case of stage A: residual drop, where the residual sits, and the normal Mach number on the outlet (ruling 61).
usage: judge.py WORKDIR CASE...     Converged: the largest density residual of the last 500 steps is 3 orders below the first step
and the residual does not rise over those steps. A run that goes back to the settings of A0 (name ending in r) starts from a
converged solution, so its drop counts from the first step of A0 (ruling 62).
Ruling 67: a drop of 3 orders that has stopped falling is "reached, but stalled", never "converged"; a cause needs the conditions above and
1 order more than A0; back to A0 means within 0.5 orders of where A0 stood. The 0.5 and the 1 are the project's own numbers.
Ruling 69 (C0 to C5): the drop of the largest residual of the last 500 steps counts from the first step of the uniform start on the same mesh,
and a case passes with 3 orders and at least 1 more than C0. A run SU2 broke off is "diverged", never "stalled".
Ruling 74 (names with w, the wide domain): a run counts only if no node of the far boundary has changed (far_boundary.py). C0w takes the place of
C0; if C0w itself drops 3 orders and still falls, or 6, the cause was the domain."""
import csv
import glob
import sys

import numpy as np

import cases
import far_boundary

ORDERS, TAIL = 3.0, 500
FALLING, FAR_DOWN, GAIN, BACK = 0.5, 6.0, 1.0, 0.5   # orders, ruling 67
BASE_X = 2.9
UNIFORM_START = {'': 'A0', 's2': 'A1s2', 'f': 'A4', 'w': 'A1w', 'ws2': 'A1ws2', 'wf': 'A1wf'}   # near_s2 has no second-order uniform start; the first step of the first-order one is used, also on the wide ones


def residuals(folder):
    out = []
    for path in sorted(glob.glob(f'{folder}/history_*.csv'), key=lambda q: int(q.split('_')[-1].split('.')[0])):
        with open(path) as f:
            rows = list(csv.reader(f))
        column = [c.strip().strip('"') for c in rows[0]].index('rms[Rho]')
        out += [float(q[column]) for q in rows[1:] if len(q) == len(rows[0])]
    return np.array(out)


def converged(log_residual, start=None):
    """(verdict, drop in orders below `start` or else the first step, slope over the tail in orders per 500 steps)"""
    if len(log_residual) < 2 * TAIL or not np.all(np.isfinite(log_residual)):
        return False, float('nan'), float('nan')
    tail = log_residual[-TAIL:]
    drop = (log_residual[0] if start is None else start) - tail.max()
    slope = np.polyfit(np.arange(TAIL), tail, 1)[0] * TAIL
    return bool(drop >= ORDERS and slope <= 0.05), drop, slope


def state(log_residual):
    """'stalled', 'reached, but stalled' or 'falls on' (ruling 67)."""
    ok, drop, _ = converged(log_residual)
    if not drop >= ORDERS:
        return 'stalled'
    falls = log_residual[-2 * TAIL:-TAIL].mean() - log_residual[-TAIL:].mean() >= FALLING
    return 'falls on' if drop >= FAR_DOWN or (ok and falls) else 'reached, but stalled'


def is_cause(log_residual, of_a0):
    """The change of this case made it converge: the first conditions, and at least one order more than A0."""
    ok, drop, _ = converged(log_residual)
    return bool(ok and drop >= converged(of_a0)[1] + GAIN)


def back_at(log_residual, of_a0):
    return bool(abs(log_residual[-TAIL:].mean() - of_a0[-TAIL:].mean()) <= BACK)


def diverged(folder):
    """SU2 broke the run off, or a residual is no number."""
    with open(f'{folder}/run.log', errors='replace') as f:
        return 'has diverged' in f.read() or not np.all(np.isfinite(residuals(folder)))


def drop_from(log_residual, start):
    return start - log_residual[-TAIL:].max()


def passes(log_residual, start, of_c0, start_c0):
    """Ruling 69: 3 orders, and 1 more than C0."""
    drop = drop_from(log_residual, start)
    return bool(np.all(np.isfinite(log_residual)) and drop >= ORDERS and drop >= drop_from(of_c0, start_c0) + GAIN)


def of_domain(log_residual, start):
    """C0w: did the wide domain alone make it converge (ruling 74, section 3, step 5)?"""
    drop = drop_from(log_residual, start)
    falls = log_residual[-2 * TAIL:-TAIL].mean() - log_residual[-TAIL:].mean() >= FALLING
    return bool(np.all(np.isfinite(log_residual)) and drop >= ORDERS and (falls or drop >= FAR_DOWN))


def valid(work, name):
    return far_boundary.report(f'{work}/{cases.mesh_of(name)}.su2', f'{work}/{name}/restart.dat', name) == 0


def report_c(work, name):
    wide = 'w' in name
    if wide and not diverged(f'{work}/{name}') and not valid(work, name):
        print(f'{name}: INVALID, the far boundary is not undisturbed; what follows is no verdict')
    if diverged(f'{work}/{name}'):
        print(f'{name}: DIVERGED after {len(residuals(f"{work}/{name}"))} steps')
        return
    r = residuals(f'{work}/{name}')
    start = residuals(f'{work}/{UNIFORM_START[name.removeprefix(cases.bare(name))]}')[0]
    of_c0, start_c0 = residuals(f'{work}/C0w' if wide else f'{work}/C0'), residuals(f'{work}/A1w' if wide else f'{work}/A0')[0]
    verdict = ('stalled, as it must' if drop_from(r, start) < ORDERS else 'NOT STALLED: the other cases cannot be read') if name == 'C0' else (
        'passes' if passes(r, start, of_c0, start_c0) else 'does not pass')
    if name == 'C0w':
        verdict = 'converges: THE CAUSE WAS THE DOMAIN, stop and send' if of_domain(r, start) else 'stalls in the wide domain as well'
    print(f'{name}: {verdict}, drop {drop_from(r, start):.2f} orders (C0 {drop_from(of_c0, start_c0):.2f}) in {len(r)} steps')
    print('   mean of each 500 steps', *(f'{r[k:k + TAIL].mean():.2f}' for k in range(0, len(r), TAIL)))
    print('   CFL number of the last 500 steps: lowest {:.2f}, mean {:.2f}, highest {:.2f}'.format(*cfl_numbers(f'{work}/{name}')))


def coefficients(folder):
    """{coefficient: (mean, largest minus smallest)} over the last 500 steps; the shape is no comparison case (ruling 69)."""
    with open(f'{folder}/history_0.csv') as f:
        rows = list(csv.reader(f))
    head = [c.strip().strip('"') for c in rows[0]]
    tail = np.array([[float(v) for v in q] for q in rows[1:] if len(q) == len(head)])[-TAIL:]
    return {n: (tail[:, head.index(k)].mean(), np.ptp(tail[:, head.index(k)])) for n, k in (('C_A', 'CFx'), ('C_N', 'CFz'), ('C_m', 'CMy'))}


def cfl_numbers(folder):
    with open(f'{folder}/history_0.csv') as f:
        rows = list(csv.reader(f))
    head = [c.strip().strip('"') for c in rows[0]]
    tail = [q for q in rows[1:] if len(q) == len(head)][-TAIL:]
    column = lambda name: np.array([float(q[head.index(name)]) for q in tail])
    return column('Min CFL').min(), column('Avg CFL').mean(), column('Max CFL').max()


def outlet_triangles(mesh):
    with open(mesh) as f:
        lines = iter(f)
        for q in lines:
            if q.replace(' ', '').startswith('MARKER_TAG=outlet'):
                count = int(next(lines).split('=')[1])
                return np.array([[int(v) for v in next(lines).split()[1:4]] for _ in range(count)])
    raise ValueError('no outlet in the mesh')


def normal_mach(points, velocity, sound, triangles):
    """Area, outward normal Mach number and centre of each outlet face; the outlet planes face +x or +z."""
    a, b, c = (points[triangles[:, k]] for k in range(3))
    cross = np.cross(b - a, c - a)
    twice = np.linalg.norm(cross, axis=1)
    normal = cross / twice[:, None]
    normal = normal * np.sign(normal.sum(axis=1))[:, None]
    mach = np.stack([np.einsum('ij,ij->i', velocity[triangles[:, k]], normal) / sound[triangles[:, k]] for k in range(3)]).min(axis=0)
    return twice / 2, mach, (a + b + c) / 3


def field(folder, name='restart.csv'):
    with open(f'{folder}/{name}') as f:
        head = [c.strip().strip('"') for c in next(csv.reader(f))]
        data = np.loadtxt(f, delimiter=',')
    data = data[np.argsort(data[:, head.index('PointID')])]
    return {h: data[:, i] for i, h in enumerate(head)}


def report(work, name):
    if diverged(f'{work}/{name}'):
        print(f'{name}: DIVERGED after {len(residuals(f"{work}/{name}"))} steps')
        return
    log_residual = residuals(f'{work}/{name}')
    of_a0 = residuals(f'{work}/A0')
    if name.endswith('r'):
        print(f'{name}: {"BACK at the level of A0" if back_at(log_residual, of_a0) else "NOT back at the level of A0"} with the settings of A0,'
              f' mean of the last {TAIL} steps {log_residual[-TAIL:].mean():.2f}, A0 {of_a0[-TAIL:].mean():.2f}')
    else:
        _, drop, slope = converged(log_residual)
        print(f'{name}: {state(log_residual)}, drop {drop:.2f} orders in {len(log_residual)} steps, slope {slope:+.3f} per {TAIL} steps'
              + ('' if name == 'A0' else f'; its change is {"a cause, to be confirmed backwards" if is_cause(log_residual, of_a0) else "not the cause"}'))
    print('   mean of each 500 steps', *(f'{log_residual[k:k + TAIL].mean():.2f}' for k in range(0, len(log_residual), TAIL)))
    print('   CFL number of the last 500 steps: lowest {:.2f}, mean {:.2f}, highest {:.2f}'.format(*cfl_numbers(f'{work}/{name}')))
    q = field(f'{work}/{name}')
    points = np.stack([q['x'], q['y'], q['z']], axis=1)
    velocity = np.stack([q[f'Momentum_{c}'] / q['Density'] for c in 'xyz'], axis=1)
    sound = np.sqrt(1.4 * q['Pressure'] / q['Density'])
    area, mach, centre = normal_mach(points, velocity, sound, outlet_triangles(f'{work}/{cases.mesh_of(name)}.su2'))
    slow = mach < 1
    print(f'   outlet: normal Mach below 1 on {100 * area[slow].sum() / area.sum():.2f} % of the area, lowest {mach.min():.2f} at {centre[mach.argmin()].round(2)}')
    if slow.any():
        print(f'   slow faces between {centre[slow].min(axis=0).round(2)} and {centre[slow].max(axis=0).round(2)}')
    square = q['Residual_Density'] ** 2
    behind = q['x'] > BASE_X
    worst = np.argmax(square)
    print(f'   residual behind the base {100 * square[behind].sum() / square.sum():.1f} %, worst node at {points[worst].round(2)}')


if __name__ == '__main__':
    for case in sys.argv[2:]:
        (report_c if cases.bare(case) in cases.C_CHANGE else report)(sys.argv[1], case)
        if case.startswith('A1w') and not diverged(f'{sys.argv[1]}/{case}'):
            print('   far boundary undisturbed:', valid(sys.argv[1], case))
        if not diverged(f'{sys.argv[1]}/{case}'):
            print('   last 500 steps:', ', '.join(f'{n} {m:.6f} (moves {p:.1e})' for n, (m, p) in coefficients(f'{sys.argv[1]}/{case}').items()))
