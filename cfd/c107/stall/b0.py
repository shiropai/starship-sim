"""Stage B0 (ruling 93): reads records that already exist, computes no flow. usage: b0.py EULER_WORKDIR STAGE_A_WORKDIR STALL_WORKDIR
1. F group, coarse grids: edges still at first order at the end, and the period of the residual. The coefficients of F are never read.
2. D2 against C0w: the three coefficients and the pressure on the wall. 3. The cone and the wedge: edges at first order at the end."""
import csv
import glob
import json
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import judge

LIMIT = 0.005                   # difference of a coefficient above which the work stops [this project's own]
COEFFICIENTS = {'C_A': 'CFx', 'C_N': 'CFz', 'C_m': 'CMy'}
WARNING = re.compile(r'Warning: (\d+) reconstructed states for upwinding are non-physical')


def column(path, names):
    with open(path) as file:
        rows = csv.reader(file)
        head = [h.strip().strip('"') for h in next(rows)]
        at = [head.index(n) for n in names]
        return np.array([[float(r[i]) for i in at] for r in rows if r])


def first_order_edges(log):
    """The number in the solver's last closing note; 0 if a finished run has none."""
    text = open(log, errors='replace').read()
    ends = text.split('Exit Success')
    if len(ends) < 2:
        raise ValueError(f'{log}: not finished')
    found = WARNING.findall(ends[-2])
    return int(found[-1]) if found else 0


def mesh_cells(path, marker=None):
    """Tetrahedra, or the triangles of a marker."""
    cells, inside, left = [], marker is None, 0
    with open(path) as file:
        for line in file:
            if left:
                numbers = line.split()
                cells.append(numbers[1:5] if marker is None else numbers[1:4])
                left -= 1
                if not left:
                    return np.array(cells, dtype=np.int64)
            elif marker is None and line.startswith('NELEM='):
                left = int(line.split('=')[1])
            elif marker and line.startswith('MARKER_TAG='):
                inside = line.split('=')[1].strip() == marker
            elif marker and inside and line.startswith('MARKER_ELEMS='):
                left = int(line.split('=')[1])
    raise ValueError(f'{path}: {marker or "cells"} not found')


def edge_count(path):
    cells = mesh_cells(path)
    pairs = np.sort(np.concatenate([cells[:, [i, j]] for i in range(4) for j in range(i + 1, 4)]), axis=1)
    return len(np.unique(pairs[:, 0] * (cells.max() + 1) + pairs[:, 1]))


def beat(level):
    same = {k: v for k, v in judge.correlation(level).items() if k in judge.OLD_LAGS}
    hit, best = judge.old_period(level)
    return {'strongest period': best, 'its correlation': round(same[best], 3), 'correlation at 21 and 22': [round(same[k], 3) for k in judge.OLD], '21, 22 or 2 or 3 times that': hit}


def f_group(folder):
    out, counts = {}, {}
    for run in sorted(glob.glob(f'{folder}/run/*c@*') + glob.glob(f'{folder}/run2/*c@*')):
        text = open(f'{run}/run.cfg').read()
        mesh = re.search(r'MESH_FILENAME= *(\S+)', text).group(1)
        counts[mesh] = counts.get(mesh) or edge_count(mesh)
        last = max(glob.glob(f'{run}/history_*.csv'), key=lambda p: int(os.path.basename(p).split('_')[1]))
        edges = first_order_edges(f'{run}/run.log')
        out[os.path.relpath(run, folder)] = {'edges at first order at the end': edges, 'of': counts[mesh], 'share': round(edges / counts[mesh], 5),
                                             'CFL varies': 'CFL_ADAPT= YES' in text, 'steps of the last chunk': len(column(last, ['rms[Rho]'])),
                                             **beat(column(last, ['rms[Rho]'])[:, 0])}
    return out


def sphere_cylinder(stage_a, stall):
    names = list(COEFFICIENTS.values())
    (old, new) = (column(f'{f}/history_0.csv', names)[-500:].mean(axis=0) for f in (f'{stage_a}/C0w', f'{stall}/D2'))
    difference = {k: float(b / a - 1) for k, a, b in zip(COEFFICIENTS, old, new)}
    mesh = re.search(r'MESH_FILENAME= *(\S+)', open(f'{stall}/D2/run.cfg').read()).group(1)
    triangles = mesh_cells(mesh, 'wall')
    fields = ['PointID', 'x', 'y', 'z', 'Pressure_Coefficient']
    first, second = (column(f'{f}/restart.csv', fields) for f in (f'{stage_a}/C0w', f'{stall}/D2'))
    if not np.array_equal(first[:, :4], second[:, :4]) or not np.array_equal(first[:, 0], np.arange(len(first))):
        raise ValueError('the two solutions are not on the same points')
    wall = np.unique(triangles)
    change = second[wall, 4] - first[wall, 4]
    corner = first[triangles][:, :, 1:4]
    area = 0.5 * np.linalg.norm(np.cross(corner[:, 1] - corner[:, 0], corner[:, 2] - corner[:, 0]), axis=1)
    mean = float((np.abs(second[triangles, 4] - first[triangles, 4]).mean(axis=1) * area).sum() / area.sum())
    order = np.argsort(-np.abs(change))[:5]
    return {'C0w': dict(zip(COEFFICIENTS, map(float, old))), 'D2': dict(zip(COEFFICIENTS, map(float, new))), 'D2 / C0w - 1': difference,
            'within the limit': max(map(abs, difference.values())) <= LIMIT, 'limit': LIMIT, 'greatest C_p on the wall, C0w': float(first[wall, 4].max()),
            'largest change of C_p on the wall': [{'x y z': first[wall[i], 1:4].round(4).tolist(), 'C0w': float(first[wall[i], 4]), 'change': float(change[i])} for i in order],
            'mean of |change of C_p| over the wall area': mean, 'points of the wall': len(wall), 'points that change by more than 0.01': int((np.abs(change) > 0.01).sum())}


def simple_shapes(folder):
    return {os.path.basename(p)[:-4]: first_order_edges(p) for p in sorted(glob.glob(f'{folder}/check/*.log')) if 'Exit Success' in open(p, errors='replace').read()}


if __name__ == '__main__':
    euler, stage_a, stall = sys.argv[1:]
    result = {'note': 'existing records only; the coefficients of the F group were not read', 'F group, coarse grids': f_group(euler),
              'sphere-cylinder': sphere_cylinder(stage_a, stall), 'cone and wedge, edges at first order at the end': simple_shapes(euler)}
    text = json.dumps(result, indent=1, ensure_ascii=False)
    open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'result', 'b0.json'), 'w').write(text + '\n')
    print(text)
