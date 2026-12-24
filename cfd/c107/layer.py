"""Number of mesh cells between the windward surface and the shock, at stations in front of and on the elevon. Reads one finished state.
usage: layer.py WORKDIR STATE MESH   prints x, y, layer thickness, mean cell size in the layer, cells across"""
import struct, sys
import numpy as np
from scipy.spatial import cKDTree
work, name, mesh = sys.argv[1:4]


def restart(path):
    raw = open(path, 'rb').read()
    _, nv, n = struct.unpack('<3i', raw[:12])
    names = [raw[20 + 33 * i:53 + 33 * i].split(b'\0')[0].decode().strip() for i in range(nv)]
    v = np.frombuffer(raw, '<f8', nv * n, 20 + 33 * nv).reshape(n, nv)
    return names, v


def tets(path, n):
    with open(path) as f:
        for line in f:
            if line.startswith('NELEM'):
                k = int(line.split('=')[1])
                break
        return np.array([f.readline().split()[1:5] for _ in range(k)], dtype=np.int64)


names, v = restart(f'{work}/{name}/restart.dat')
xyz = v[:, :3]
rho = v[:, names.index('Density')]
t = tets(f'{work}/{mesh}.su2', len(v))
p = xyz[t]
size = np.cbrt(np.abs(np.einsum('ij,ij->i', p[:, 1] - p[:, 0], np.cross(p[:, 2] - p[:, 0], p[:, 3] - p[:, 0])))) * 2**(1 / 6)  # edge of the regular tet of that volume
tree, cells = cKDTree(xyz), cKDTree(p.mean(1))
free = np.median(rho[xyz[:, 0] < xyz[:, 0].min() + 0.02])
wall = np.genfromtxt(f'{work}/{name}/surface.csv', delimiter=',', skip_header=1, usecols=(1, 2, 3))
STEP = 0.0005
print('free-stream density', free, 'nodes', len(v), 'cells', len(t))
for x in (0.70, 0.80, 0.86, 0.90, 0.94, 0.98):
    for y in (0.12, 0.16, 0.20):
        near = wall[(abs(wall[:, 0] - x) < .006) & (abs(wall[:, 1] - y) < .006)]
        if not len(near):
            continue
        z = np.arange(near[:, 2].min(), -.45, -STEP)
        ray = np.column_stack([np.full_like(z, x), np.full_like(z, y), z])
        d, i = tree.query(ray, 4)
        w = 1 / (d + 1e-9)
        r = (rho[i] * w).sum(1) / w.sum(1) / free
        # the shock is where the density has fallen half way from the first plateau outside the wall to the free stream
        outside = np.where(r < 1 + 0.5 * (r[2:12].mean() - 1))[0]
        if not len(outside):
            continue
        b = outside[0]
        h = size[cells.query(ray[:b + 1])[1]]
        print(f'x {x:.2f} y {y:.2f}: wall z {z[0]:.4f}, layer {z[0] - z[b]:.4f}, mean cell {h.mean():.4f}, cells across {np.sum(STEP / h):.1f}, density ratio near the wall {r[2:12].mean():.2f}')
