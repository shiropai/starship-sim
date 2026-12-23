"""Where the density residual sits in finished stage A cases (ruling 73, section 4). Explanation only: no verdict uses it.
usage: worst_nodes.py WORKDIR CASE...
The regions are this project's own split of the shape of mesh.py: sphere nose x -0.5 to 0, cylinder to x = 2.9, base behind it.
'shock layer' means more than one element off the wall and pressure or Mach number changed from the free stream."""
import csv
import sys

import numpy as np

import mesh

RADIUS = 0.5
WALL_LAYER = 1.5 * mesh.H      # nodes on the wall and the first row off it
FREE_MACH, FREE_PRESSURE, UNCHANGED = 6.0, 1000.0, 0.01
RIM = 0.15                     # distance from the edge of the base
SIDE, ELEMENT_FAR = 3.0, 5 * mesh.H   # outer boundary of the half model, element size there


def load(folder):
    with open(f'{folder}/restart.csv') as f:
        head = [c.strip().strip('"') for c in next(csv.reader(f))]
        table = np.loadtxt(f, delimiter=',')
    return {n: table[:, head.index(n)] for n in ('x', 'y', 'z', 'Mach', 'Pressure', 'Residual_Density')}


def regions(q):
    """{name: mask}, every node in exactly one."""
    x, off_axis = q['x'], np.hypot(q['y'], q['z'])
    from_wall = np.where(x < 0, np.sqrt(x**2 + off_axis**2) - RADIUS, off_axis - RADIUS)
    disturbed = (np.abs(q['Mach'] - FREE_MACH) > UNCHANGED * FREE_MACH) | (np.abs(q['Pressure'] - FREE_PRESSURE) > UNCHANGED * FREE_PRESSURE)
    rim = np.hypot(x - mesh.BASE, off_axis - RADIUS) < RIM
    behind, near = (x > mesh.BASE) & ~rim, (from_wall < WALL_LAYER) & ~rim
    ahead = (x <= mesh.BASE) & ~rim
    side = disturbed & (q['y'] > SIDE - ELEMENT_FAR)
    return {'edge of the base': rim, 'disturbed flow at the outer side boundary': side, 'behind the base': behind & disturbed & ~side, 'wall of the nose': ahead & near & (x < 0),
            'joint of nose and cylinder, wall': ahead & near & (x >= 0) & (x < 0.2), 'wall of the cylinder': ahead & near & (x >= 0.2),
            'shock layer, nose': ahead & ~near & disturbed & (x < 0) & ~side, 'shock layer, cylinder': ahead & ~near & disturbed & (x >= 0) & ~side,
            'undisturbed stream': ~rim & ~disturbed & ~(ahead & near)}


def describe(name, q):
    squares = q['Residual_Density']**2
    order, total, where = np.argsort(-squares), squares.sum(), regions(q)
    assert (sum(m.astype(int) for m in where.values()) == 1).all()
    print(f"{name}: {len(squares)} nodes, root mean square 10^{np.log10(np.sqrt(squares.mean())):.2f}")
    for count in (10, 100, 1000):
        worst = order[:count]
        parts = sorted(((squares[worst][m[worst]].sum() / total, int(m[worst].sum()), k) for k, m in where.items()), reverse=True)
        rest = np.log10(np.sqrt(squares[order[count:]].mean()))
        print(f'   worst {count}: {100 * squares[worst].sum() / total:.1f} % of the sum of squares; without them 10^{rest:.2f}; '
              + ', '.join(f'{k} {100 * s:.1f} % ({n})' for s, n, k in parts if n))
    for i in order[:5]:
        print(f"      x {q['x'][i]:.3f} y {q['y'][i]:.3f} z {q['z'][i]:.3f}  Mach {q['Mach'][i]:.2f}  pressure / free stream {q['Pressure'][i] / FREE_PRESSURE:.3f}  {100 * squares[i] / total:.1f} %")


if __name__ == '__main__':
    for case in sys.argv[2:]:
        describe(case, load(f'{sys.argv[1]}/{case}'))
