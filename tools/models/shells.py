"""Closed shells of simple outer shapes at a chosen fineness, for the exterior models
(C122): turned parts, bent tubes, plates around circles. One description gives the fine
model and every coarser level: a coarser level keeps fewer of the same points, so it
differs only by its chords, and a place on the surface has the same texture coordinate
in all levels (one set of pictures serves them all). Used by raptor_exterior.py.

Lengths in metres, z along the axis towards the vehicle. Every vertex lies on the true
surface and has its true normal. `chord` is how far a flat face may lie from the curved
surface it stands for: half of it around the axis and half along, or all of it around
where the outline has corners only. Sides around an axis come in fours, so that the
widths along x and y stay exact.
"""
import json
import math
import struct
from pathlib import Path

import numpy as np

CREASE = math.radians(30.0)     # a larger turn of the outline is an edge, not a curve
ARC = 0.02                      # rad, step of a true curve before points are left out
CELL = 0.1                      # m, side of the cells in which distances are measured
EVEN = 9                        # decimals of a distance: points equally far off stay so on every machine
GAP = 0.004                     # free strip between the islands, in units of the picture


def sides(radius, tol):
    n = math.pi / math.acos(1.0 - tol / radius) if tol < radius else 4
    return max(4, 4 * math.ceil(n / 4.0))


def keep(points, tol):
    """Indices of the points needed to stay within `tol` of the line (Douglas and Peucker)."""
    points = np.asarray(points, float)

    def part(i, j):
        if j - i < 2:
            return [i]
        a, d = points[i], points[j] - points[i]
        rel = points[i + 1:j] - a
        length = float(d @ d)
        s = np.clip(rel @ d / length, 0.0, 1.0) if length > 0.0 else np.zeros(len(rel))
        off = np.round(np.linalg.norm(rel - s[:, None] * d, axis=1), EVEN)
        k = int(np.argmax(off))
        return [i] if off[k] <= tol else part(i, i + 1 + k) + part(i + 1 + k, j)
    return part(0, len(points) - 1) + [len(points) - 1]


def lengths(points):
    return np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(np.asarray(points, float), axis=0), axis=1))])


def arc(centre, radius, start, end):
    """Points (radius, height) on an arc, angles in degrees from the outward direction."""
    a, b = math.radians(start), math.radians(end)
    n = max(2, math.ceil(abs(b - a) / ARC))
    return [(centre[0] + radius * math.cos(a + (b - a) * i / n), centre[1] + radius * math.sin(a + (b - a) * i / n)) for i in range(n + 1)]


class Shell:
    """One named part at one fineness: grids of vertices with normals, each grid an
    island of the texture. Several closed shells may be added to one part. A shell no
    thicker than `thin` is left out, but keeps its island: `thickness` says it."""

    def __init__(self, chord, thin=0.0):
        self.chord, self.tol, self.thin, self.grids = chord, chord / 2, thin, []

    def grid(self, points, normals, around, along, size):
        """points[row][column]; `around` and `along`: texture coordinates 0 to 1 of the
        columns and rows, `size` of the island in metres. Seen from outside, columns run
        to the right and rows upwards."""
        self.grids.append((np.asarray(points, float), np.asarray(normals, float), np.asarray(around, float), np.asarray(along, float), size))
        return self

    def _left_out(self, build, thickness):
        """The islands of a shell without its points, where it is too thin to be drawn."""
        if thickness > self.thin:
            return False
        whole = Shell(self.chord)
        build(whole)
        self.grids += [(None, None, None, None, g[4]) for g in whole.grids]
        return True

    def turned(self, outline, centre=(0.0, 0.0), closed=False, thickness=math.inf):
        """Outline of (radius, z) turned about an axis through `centre`, walked upwards
        on the outside; it begins and ends on the axis, or is a loop (`closed`)."""
        if self._left_out(lambda s: s.turned(outline, centre, closed), thickness):
            return self
        p = [tuple(map(float, q)) for i, q in enumerate(outline) if i == 0 or math.dist(q, outline[i - 1]) > 1e-9]
        if closed and math.dist(p[0], p[-1]) < 1e-9:
            p.pop()
        count = len(p)
        step = [math.atan2(p[(i + 1) % count][1] - p[i][1], p[(i + 1) % count][0] - p[i][0]) for i in range(count if closed else count - 1)]

        def turn(i):
            d = step[i % len(step)] - step[i - 1]
            return abs((d + math.pi) % (2 * math.pi) - math.pi)
        edges = [i for i in range(0 if closed else 1, count if closed else count - 1) if turn(i) > CREASE]
        if closed:
            first = edges[0] if edges else 0
            stops = [i - first for i in edges] + [count] if edges else [0, count]
            p = p[first:] + p[:first] + [p[first]]
            step = step[first:] + step[:first]
        else:
            stops = [0, *edges, count - 1]
        corners_only = all(b - a == 1 for a, b in zip(stops, stops[1:]))
        for a, b in zip(stops, stops[1:]):
            self._band(p[a:b + 1], step[a:b], centre, closed and not edges, sides(max(r for r, _ in p), self.chord if corners_only else self.tol))
        return self

    def _band(self, line, step, centre, loop, n):
        widest = max(r for r, _ in line)
        angle = [2 * math.pi * (i % n) / n for i in range(n + 1)]
        cos, sin = np.cos(angle), np.sin(angle)
        across = [(math.sin(s), -math.cos(s)) for s in step]         # outward of each piece
        rows, place = keep(line, self.tol), lengths(line)
        points, normals = [], []
        for i in rows:
            before = across[i - 1] if i or loop else across[0]
            after = across[i % len(across)] if i < len(across) or loop else across[-1]
            nr, nz = (before[0] + after[0]), (before[1] + after[1])
            size = math.hypot(nr, nz)
            nr, nz = nr / size, nz / size
            r, z = line[i]
            points.append(np.stack([centre[0] + r * cos, centre[1] + r * sin, np.full(n + 1, z)], 1))
            normals.append(np.stack([nr * cos, nr * sin, np.full(n + 1, nz)], 1))
        self.grid(points, normals, np.arange(n + 1) / n, place[rows] / place[-1], (2 * math.pi * widest, place[-1]))

    def ring(self, radius, z, thickness, centre=(0.0, 0.0)):
        """Round tube around an axis and against a wall: the side towards the axis is flat."""
        return self.turned(arc((radius, z), thickness, -100.0, 100.0), centre, True, thickness)

    def tube(self, corners, bend, radius):
        """Round tube along straight pieces with bends of radius `bend`, flat ends."""
        if self._left_out(lambda s: s.tube(corners, bend, radius), radius):
            return self
        way = bent(corners, bend)
        step = np.diff(way, axis=0)
        step /= np.linalg.norm(step, axis=1)[:, None]
        n = sides(radius, self.tol)
        angle = [2 * math.pi * (i % n) / n for i in range(n + 1)]
        side = np.cross(step[0], [0.0, 0.0, 1.0] if abs(step[0][2]) < 0.9 else [1.0, 0.0, 0.0])
        points, normals = [], []
        for i, p in enumerate(way):
            ahead = step[max(i - 1, 0)] + step[min(i, len(step) - 1)]
            ahead /= np.linalg.norm(ahead)
            side = side - (side @ ahead) * ahead          # carried along without twist
            side /= np.linalg.norm(side)
            up = np.cross(ahead, side)
            out = np.stack([math.cos(a) * side + math.sin(a) * up for a in angle])
            points.append(p + radius * out)
            normals.append(out)
        rows, place, share = keep(way, self.tol), lengths(way), np.arange(n + 1) / n
        self.grid([points[i] for i in rows], [normals[i] for i in rows], share, place[rows] / place[-1], (2 * math.pi * radius, place[-1]))
        for k, ahead in ((0, -step[0]), (-1, step[-1])):
            rim = points[k] if k else points[k][::-1]
            flat = np.tile(ahead, (n + 1, 1))
            self.grid([rim, np.tile(way[k], (n + 1, 1))], [flat, flat], share, [0.0, 1.0], (2 * math.pi * radius, radius))
        return self

    def plate(self, circles, low, high):
        """Plate between two heights whose outline runs around circles (x, y, radius)."""
        if self._left_out(lambda s: s.plate(circles, low, high), high - low):
            return self
        n = math.ceil(2 * math.pi / ARC / 4) * 4
        rim = hull([(x + r * math.cos(2 * math.pi * i / n), y + r * math.sin(2 * math.pi * i / n), x, y, r) for x, y, r in circles for i in range(n)])
        rim = np.array([*rim, rim[0]])
        half = len(rim) // 2
        tol = min(self.tol, 0.25 * min(r for _, _, r in circles))      # never flatter than a few corners
        rows = keep(rim[:half + 1, :2], tol)[:-1] + [half + i for i in keep(rim[half:, :2], tol)]
        place = lengths(rim[:, :2])
        xy, out = rim[rows, :2], (rim[rows, :2] - rim[rows, 2:4]) / rim[rows, 4:5]
        share = place[rows] / place[-1]
        flat = np.zeros(len(rows))
        middle = np.mean(np.array(circles)[:, :2], axis=0)

        def at(points, z):
            return np.column_stack([points, np.full(len(points), z)])
        side = np.column_stack([out, flat])
        self.grid([at(xy, low), at(xy, high)], [side, side], share, [0.0, 1.0], (place[-1], high - low))
        reach = float(np.max(np.linalg.norm(rim[:, :2] - middle, axis=1)))
        for z, sign in ((low, -1.0), (high, 1.0)):
            order = slice(None, None, int(sign))
            normal = np.tile([0.0, 0.0, sign], (len(rows), 1))
            self.grid([at(xy, z)[order], np.tile([*middle, z], (len(rows), 1))], [normal, normal], share if sign > 0 else 1.0 - share[order], [0.0, 1.0], (place[-1], reach))
        return self


def hull(points):
    """Convex outline, counter-clockwise (Andrew's monotone chain); extra columns are carried."""
    points = sorted(points)

    def half(row):
        out = []
        for p in row:
            while len(out) > 1 and (out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) - (out[-1][1] - out[-2][1]) * (p[0] - out[-2][0]) <= 1e-12:
                out.pop()
            out.append(p)
        return out[:-1]
    return half(points) + half(points[::-1])


def bent(corners, bend):
    """Points along a line with its corners rounded by arcs of radius `bend`."""
    corners = [np.array(c, float) for c in corners]
    out = [corners[0]]
    for a, b, c in zip(corners, corners[1:], corners[2:]):
        u, v = (a - b) / np.linalg.norm(a - b), (c - b) / np.linalg.norm(c - b)
        turn = math.pi - math.acos(float(np.clip(u @ v, -1.0, 1.0)))
        reach = bend * math.tan(turn / 2)
        if reach > min(np.linalg.norm(out[-1] - b), np.linalg.norm(c - b)):
            raise ValueError(f'no room for a bend of {bend} m at {tuple(b)}')
        middle = b + (u + v) / np.linalg.norm(u + v) * bend / math.cos(turn / 2)
        start, end = b + reach * u - middle, b + reach * v - middle
        n = max(2, math.ceil(turn / ARC))
        out += [middle + (math.sin(turn * (1 - i / n)) * start + math.sin(turn * i / n) * end) / math.sin(turn) for i in range(n + 1)]
    return np.array(out + [corners[-1]])


def shelves(sizes):
    """Places of the islands in one square picture: rows of falling height, the largest
    scale that fits. Depends on the sizes only, so every level gets the same places."""
    order = sorted(range(len(sizes)), key=lambda i: (-round(min(sizes[i]), 6), -round(max(sizes[i]), 6), i))

    def lay(scale):
        x = y = GAP
        height, places = 0.0, [None] * len(sizes)
        for i in order:
            upright = sizes[i][0] < sizes[i][1]
            w, h = (s * scale for s in (sizes[i][::-1] if upright else sizes[i]))
            if x + w + GAP > 1.0:
                x, y, height = GAP, y + height + GAP, 0.0
            if x + w + GAP > 1.0 or y + h + GAP > 1.0:
                return None
            places[i] = (x, y, w, h, upright)
            x, height = x + w + GAP, max(height, h)
        return places
    low, high = 0.0, 1.0 / max(max(s) for s in sizes)
    for _ in range(40):
        mid = 0.5 * (low + high)
        low, high = (mid, high) if lay(mid) else (low, mid)
    return lay(low)


def tangents(p, n, upright):
    """Direction in which the picture's u grows, at every vertex of a grid."""
    # direction of growing s on the surface, from the neighbouring columns (every row
    # goes once around); a row on the axis is one point and takes that of the widest
    wide = np.linalg.norm(p[:, 0] - p[:, p.shape[1] // 2], axis=1)
    row = np.where(wide > 1e-9, np.arange(len(p)), int(np.argmax(wide)))
    around_it = np.concatenate([p[:, -2:-1], p, p[:, 1:2]], axis=1)[row]
    d = around_it[:, 2:] - around_it[:, :-2]
    if upright:             # the picture's u runs along the rows
        d = np.cross(n, d)
    d = d - np.sum(d * n, axis=2, keepdims=True) * n
    return d / np.linalg.norm(d, axis=2, keepdims=True)


def arrays(shell, places):
    """Positions, normals, tangents, texture coordinates and triangles of one part."""
    out, tri, start = [], [], 0
    for (p, n, around, along, _), (x, y, w, h, upright) in zip(shell.grids, places):
        if p is None:
            continue
        rows, columns = p.shape[:2]
        s, t = np.meshgrid(around, along)
        u, v = (x + t * w, y + (1.0 - s) * h) if upright else (x + s * w, y + t * h)
        # islands are turned, never mirrored: the picture's up is normal x tangent
        out.append(np.concatenate([p, n, tangents(p, n, upright), np.ones((rows, columns, 1)), u[..., None], 1.0 - v[..., None]], axis=2).reshape(-1, 12))
        for r in range(rows - 1):
            for c in range(columns - 1):
                a, b, e, f = (start + k for k in (r * columns + c, r * columns + c + 1, (r + 1) * columns + c + 1, (r + 1) * columns + c))
                flat = np.linalg.norm(p[r, c] - p[r, c + 1]) < 1e-9, np.linalg.norm(p[r + 1, c] - p[r + 1, c + 1]) < 1e-9
                tri += ([] if flat[0] else [(a, b, e)]) + ([] if flat[1] else [(a, e, f)])
        start += rows * columns
    return (np.concatenate(out), np.array(tri, np.uint32)) if tri else None


def points_on(corners, step):
    """Points on the edges of triangles (n, 3, 3), no more than `step` apart."""
    ends = np.stack([corners, np.roll(corners, -1, axis=1)], axis=2).reshape(-1, 2, 3).round(7)
    swap = [tuple(a) > tuple(b) for a, b in ends]
    ends[swap] = ends[swap][:, ::-1]
    ends = np.unique(ends, axis=0)
    parts = np.ceil(np.linalg.norm(ends[:, 1] - ends[:, 0], axis=1) / step).astype(int)
    rows = [ends[parts == n] for n in np.unique(parts)]
    pieces = [(e[:, :1] + np.linspace(0.0, 1.0, n + 1)[:, None] * (e[:, 1:] - e[:, :1])).reshape(-1, 3) for e, n in zip(rows, np.unique(parts))]
    return np.unique(np.concatenate(pieces).round(7), axis=0)


def farthest(points, corners):
    """Largest distance from any of the points to the triangles (n, 3, 3) [m]. Points are
    taken cell by cell, each only against the triangles that can be the nearest there."""
    middle = corners.mean(axis=1)
    reach = np.linalg.norm(corners - middle[:, None], axis=2).max(axis=1)
    cells = np.floor(points / CELL).astype(int)
    order = np.lexsort(cells.T)
    stops = np.flatnonzero(np.any(np.diff(cells[order], axis=0), axis=1)) + 1
    worst = 0.0
    for block in np.split(points[order], stops):
        centre = block.mean(axis=0)
        radius = np.linalg.norm(block - centre, axis=1).max()
        nearest = np.linalg.norm(corners - centre, axis=2).min()
        near = corners[np.linalg.norm(middle - centre, axis=1) - reach <= nearest + 2 * radius + 1e-9]
        worst = max(worst, float(distances(block, near).max()))
    return round(worst, EVEN)


def distances(points, corners):
    """Distance of every point to the nearest of the triangles [m]."""
    a, ab, ac = corners[:, 0], corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]
    normal = np.cross(ab, ac)
    d11, d12, d22 = np.sum(ab * ab, 1), np.sum(ab * ac, 1), np.sum(ac * ac, 1)
    det = d11 * d22 - d12 * d12
    rel = points[:, None] - a
    x, y = np.einsum('ijk,jk->ij', rel, ab), np.einsum('ijk,jk->ij', rel, ac)
    s, t = (d22 * x - d12 * y) / det, (d11 * y - d12 * x) / det
    flat = np.abs(np.einsum('ijk,jk->ij', rel, normal)) / np.linalg.norm(normal, axis=1)
    best = np.where((s >= 0) & (t >= 0) & (s + t <= 1), flat, np.inf).min(1)
    for i in range(3):
        o, e = corners[:, i], corners[:, (i + 1) % 3] - corners[:, i]
        rel = points[:, None] - o
        k = np.clip(np.einsum('ijk,jk->ij', rel, e) / np.sum(e * e, 1), 0.0, 1.0)
        best = np.minimum(best, np.linalg.norm(rel - k[..., None] * e, axis=2).min(1))
    return best


def write_glb(path, name, parts, material, extras, pictures):
    """parts: {name: (origin, arrays, extras)}; z up becomes glTF's y up. `material`:
    {name, color, metallic, roughness, extras}; `extras` go to the node of the model.
    `pictures`: {'occlusionTexture' or 'normalTexture': file name of a PNG beside it}."""
    def turn(v):
        return np.stack([v[..., 0], v[..., 2], -v[..., 1]], axis=-1)
    blob, views, accessors, meshes, nodes = b'', [], [], [], []

    def add(data, kind, target, **more):
        nonlocal blob
        views.append({'buffer': 0, 'byteOffset': len(blob), 'byteLength': data.nbytes, 'target': target})
        part = {5: 5126, 3: 5123, 4: 5125}[{'f': 5, 'H': 3, 'I': 4}[data.dtype.char]]
        accessors.append({'bufferView': len(views) - 1, 'componentType': part, 'count': len(data), 'type': kind, **more})
        blob += data.tobytes() + b'\0' * (-data.nbytes % 4)
        return len(accessors) - 1
    for part, (origin, (v, tri), more) in parts.items():
        v = v.astype(np.float64)
        xyz = turn(v[:, 0:3] - np.array(origin)).astype(np.float32)
        tangent = np.concatenate([turn(v[:, 6:9]), v[:, 9:10]], axis=1).astype(np.float32)
        attributes = {
            'POSITION': add(xyz, 'VEC3', 34962, min=xyz.min(0).tolist(), max=xyz.max(0).tolist()),
            'NORMAL': add(turn(v[:, 3:6]).astype(np.float32), 'VEC3', 34962),
            'TANGENT': add(tangent, 'VEC4', 34962),
            'TEXCOORD_0': add(v[:, 10:12].astype(np.float32), 'VEC2', 34962),
        }
        index = add(tri.ravel().astype(np.uint16 if len(v) < 65536 else np.uint32), 'SCALAR', 34963)
        meshes.append({'name': part, 'primitives': [{'attributes': attributes, 'indices': index, 'material': 0}]})
        nodes.append({'name': part, 'mesh': len(meshes) - 1, 'translation': [float(x) + 0.0 for x in turn(np.array(origin, float))], 'extras': more})
    nodes.append({'name': name, 'children': list(range(len(nodes))), 'extras': extras})
    look = {'name': material['name'], 'extras': material['extras'],
            'pbrMetallicRoughness': {'baseColorFactor': [*material['color'], 1.0], 'metallicFactor': material['metallic'], 'roughnessFactor': material['roughness']},
            **{use: {'index': i} for i, use in enumerate(pictures)}}
    doc = {'asset': {'version': '2.0', 'generator': 'starship-sim tools/models/shells.py'}, 'scene': 0, 'scenes': [{'nodes': [len(nodes) - 1]}],
           'nodes': nodes, 'materials': [look], 'textures': [{'source': i, 'sampler': 0} for i in range(len(pictures))],
           'samplers': [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 33071, 'wrapT': 33071}], 'images': [{'name': Path(f).stem, 'uri': f} for f in pictures.values()], 'meshes': meshes, 'accessors': accessors, 'bufferViews': views, 'buffers': [{'byteLength': len(blob)}]}
    text = json.dumps(doc, ensure_ascii=False).encode()
    text += b' ' * (-len(text) % 4)
    with open(path, 'wb') as f:
        f.write(struct.pack('<III', 0x46546C67, 2, 28 + len(text) + len(blob)) + struct.pack('<II', len(text), 0x4E4F534A) + text + struct.pack('<II', len(blob), 0x004E4942) + blob)
