"""How far the flow has changed from the free stream on the outer boundary that is set to the free stream (ruling 74, section 3).
MARKER_FAR is only right where nothing has changed; more than 1 % in Mach number or pressure counts as changed.
usage: far_boundary.py MESH.su2 RESTART.dat [NAME]   exit code 1 if any node has changed"""
import struct
import sys

import numpy as np

FREE_MACH, FREE_PRESSURE, UNCHANGED = 6.0, 1000.0, 0.01
GAMMA = 1.4
FLUSH = 1e-3          # [length of the mesh]
MAGIC, NAME_LENGTH = 535532, 33


def restart(path):
    """{field: values at the nodes in the order of the mesh}, from a binary restart file of SU2."""
    with open(path, 'rb') as f:
        magic, fields, nodes = struct.unpack('<5i', f.read(20))[:3]
        if magic != MAGIC:
            raise ValueError(f'{path} is no binary SU2 restart file')
        names = [f.read(NAME_LENGTH).split(b'\0')[0].decode() for _ in range(fields)]
        table = np.frombuffer(f.read(8 * fields * nodes), dtype='<f8').reshape(nodes, fields)
    q = dict(zip(names, table.T))
    kinetic = sum(q['Momentum_' + a]**2 for a in 'xyz') / q['Density'] / 2
    pressure = (GAMMA - 1) * (q['Energy'] - kinetic)   # Energy is per volume here; worked out because compact files leave both out
    return {**q, 'Pressure': pressure, 'Mach': np.sqrt(2 * kinetic / (GAMMA * pressure))}


def marker_nodes(path, marker):
    """(coordinates of all nodes, numbers of the nodes of `marker`)."""
    points, found = [], set()
    with open(path) as f:
        lines = iter(f)
        for q in lines:
            if q.startswith('NPOIN'):
                points = [next(lines).split()[:3] for _ in range(int(q.split('=')[1].split()[0]))]
            elif q.startswith('MARKER_TAG') and q.split('=')[1].strip() == marker:
                for _ in range(int(next(lines).split('=')[1])):
                    found.update(int(i) for i in next(lines).split()[1:4])
    return np.array(points, float), np.array(sorted(found))


def changed(q):
    return (np.abs(q['Mach'] - FREE_MACH) > UNCHANGED * FREE_MACH) | (np.abs(q['Pressure'] - FREE_PRESSURE) > UNCHANGED * FREE_PRESSURE)


def faces(points, far):
    """{face: which of the nodes `far` lie on it}; a node on an edge belongs to both."""
    low, high, p = points.min(axis=0), points.max(axis=0), points[far]
    return {'front': p[:, 0] < low[0] + FLUSH, 'side': p[:, 1] > high[1] - FLUSH, 'below': p[:, 2] < low[2] + FLUSH, 'above': p[:, 2] > high[2] - FLUSH}


def report(mesh, solution, name):
    points, far = marker_nodes(mesh, 'farfield')
    q = restart(solution)
    if len(q['Mach']) != len(points) or ('x' in q and np.abs(np.stack([q[a] for a in 'xyz'], axis=1) - points).max() > 1e-6):
        raise ValueError('mesh and solution do not belong together')
    bad = changed({k: q[k][far] for k in ('Mach', 'Pressure')})
    print(f'{name}: {bad.sum()} of {len(far)} nodes of the far boundary changed by more than 1 %')
    for face, on in faces(points, far).items():
        if on.any():
            p = points[far][on & bad]
            where = f', x {p[:, 0].min():.2f} to {p[:, 0].max():.2f}, z {p[:, 2].min():.2f} to {p[:, 2].max():.2f}' if len(p) else ''
            pressure = q['Pressure'][far][on & bad] / FREE_PRESSURE
            print(f'   {face}: {(on & bad).sum()} of {on.sum()} ({100 * (on & bad).sum() / on.sum():.1f} %){where}' + (f', pressure / free stream {pressure.min():.2f} to {pressure.max():.2f}' if len(p) else ''))
    return int(bad.sum())


if __name__ == '__main__':
    sys.exit(report(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else sys.argv[2]) > 0)
