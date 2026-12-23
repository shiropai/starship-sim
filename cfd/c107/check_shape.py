"""Measures the finished surface mesh, not the drawing program: closed surface, plan area, half width and lowest point at stations, volume.
usage: check_shape.py MESH.su2..."""
import os, sys
import numpy as np
X, Y = np.loadtxt(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'planform_edge.csv'), delimiter=',', skiprows=2).T


def read(path):
    tri, pts, mode, left = {}, [], None, 0
    for line in open(path):
        if line.startswith('NPOIN'):
            mode, left = 'p', int(line.split('=')[1].split()[0])
        elif line.startswith('MARKER_TAG'):
            tag, mode = line.split('=')[1].strip(), None
        elif line.startswith('MARKER_ELEMS'):
            mode, left = 'm', int(line.split('=')[1])
            tri[tag] = []
        elif left and mode == 'p':
            pts.append([float(q) for q in line.split()[:3]])
            left -= 1
        elif left and mode == 'm':
            q = line.split()
            tri[tag].append([int(v) for v in q[1:4]])
            left -= 1
    return np.array(pts), {k: np.array(v) for k, v in tri.items()}


def cut(P, T, x):
    """(y, z) end points of the cut of the triangles with the plane at x."""
    out = []
    for a, b in ((0, 1), (1, 2), (2, 0)):
        p, q = P[T[:, a]], P[T[:, b]]
        m = (p[:, 0] - x) * (q[:, 0] - x) < 0
        f = ((x - p[m, 0]) / (q[m, 0] - p[m, 0]))[:, None]
        out.append((p[m] + f * (q[m] - p[m]))[:, 1:])
    return np.vstack(out)


def plan_area(P, T, n=2200):
    """Area of the shadow on the plane z = 0, both sides, by filling a grid."""
    h = 1.2 / n
    grid = np.zeros((n, n // 3), bool)
    for t in P[T][:, :, :2]:
        lo, hi = np.floor(t.min(0) / h).astype(int), np.ceil(t.max(0) / h).astype(int) + 1
        lo = np.maximum(lo, 0)
        gx, gy = np.meshgrid(np.arange(lo[0], hi[0]), np.arange(lo[1], hi[1]), indexing='ij')
        c = np.stack([(gx + .5) * h, (gy + .5) * h], -1)
        s = []
        for i in range(3):
            u, w = t[(i + 1) % 3] - t[i], c - t[i]
            s.append(u[0] * w[..., 1] - u[1] * w[..., 0])
        grid[gx, gy] |= ((s[0] >= 0) & (s[1] >= 0) & (s[2] >= 0)) | ((s[0] <= 0) & (s[1] <= 0) & (s[2] <= 0))
    return 2 * grid.sum() * h * h


for path in sys.argv[1:]:
    P, M = read(path)
    skin = np.vstack([M['wall'], M['base']])
    e = np.sort(np.vstack([skin[:, [0, 1]], skin[:, [1, 2]], skin[:, [2, 0]]]), 1)
    u, c = np.unique(e, axis=0, return_counts=True)
    rim = u[c == 1]
    a, b, d = (P[skin[:, i]] for i in range(3))
    vol = abs(np.einsum('ij,ij->i', a, np.cross(b, d)).sum() / 6) * 2
    print(path, 'wall', len(M['wall']), 'open edges off the symmetry plane', int((abs(P[rim][:, :, 1]).max(1) > 1e-6).sum()), 'edges shared by more than two', int((c > 2).sum()),
          'plan area below z .025, without the canted fin, %.4f volume %.5f' % (plan_area(P, skin[(P[skin][:, :, 2] < .025).all(1)]), vol))
    for x in (.2937, .3527, .4117, .4707, .5397, .5003, .5603, .6203, .8503, .8817, .9003, .9203):  # just off the sections, where nodes lie exactly
        q = cut(P, skin, x)
        low = q[q[:, 1] < q[:, 1].min() + .03]
        print('   x %.4f half width %.4f (fig. 1 edge %.4f, diff %+.4f) lowest z %.4f' % (x, low[:, 0].max(), np.interp(x, X, Y), low[:, 0].max() - np.interp(x, X, Y), q[:, 1].min()))
