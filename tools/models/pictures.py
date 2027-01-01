"""Pictures on the texture layout of the exterior models (C122): the normals of the
close-up model as a normal map for a coarser level, and an 8-bit PNG writer that the
baking of the ambient occlusion (tools/blender/bake_ao.py) uses too.

A place on the surface has the same texture coordinate in every level (shells.py), so
the two models are compared place by place: no rays, no noise, the same result from the
same input. Only numpy and the standard library, because Blender's Python runs it too.
"""
import struct
import zlib

import numpy as np

FLAT = (0.0, 0.0, 1.0)


def write_png(path, pixels):
    """8-bit picture, rows from the top: (h, w) grey or (h, w, 3) red, green, blue. Every
    row is stored as the difference to the row above (PNG filter 2)."""
    pixels = np.asarray(pixels, np.uint8)
    h, w = pixels.shape[:2]
    rows = pixels.reshape(h, -1)
    above = np.concatenate([np.zeros((1, rows.shape[1]), np.uint8), rows[:-1]])
    data = np.concatenate([np.full((h, 1), 2, np.uint8), rows - above], axis=1).tobytes()

    def chunk(kind, body):
        return struct.pack('>I', len(body)) + kind + body + struct.pack('>I', zlib.crc32(kind + body))
    head = struct.pack('>IIBBBBB', w, h, 8, 0 if pixels.ndim == 2 else 2, 0, 0, 0)
    with open(path, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', head) + chunk(b'IDAT', zlib.compress(data, 9)) + chunk(b'IEND', b''))


def unit(v):
    return v / np.linalg.norm(v, axis=-1, keepdims=True)


def on_grid(values, around, along, s, t):
    """values[row][column] at the places (s, t), mixed inside the same two triangles of
    every four-sided face that the model has."""
    c = np.clip(np.searchsorted(around, s, side='right') - 1, 0, len(around) - 2)
    r = np.clip(np.searchsorted(along, t, side='right') - 1, 0, len(along) - 2)
    p = ((s - around[c]) / (around[c + 1] - around[c]))[..., None]
    q = ((t - along[r]) / (along[r + 1] - along[r]))[..., None]
    low, high = np.minimum(p, q), np.maximum(p, q)
    corner = np.where(p >= q, values[r, c + 1], values[r + 1, c])
    return (1.0 - high) * values[r, c] + (high - low) * corner + low * values[r + 1, c + 1]


def normal_map(size, level, fine, places, tangents, gap):
    """Picture (size, size, 3) of the normals of `fine` in the tangent frame of `level`
    (two lists of grids, the same islands at `places`), and the largest angle [deg]
    between the two models that it takes away. Half of the gap around an island repeats
    its edge. Islands that the level does not have stay flat."""
    picture = np.tile(np.array(FLAT), (size, size, 1))
    largest = 0.0
    for (p, n, around, along, _), (_, true, fine_around, fine_along, _), (x, y, w, h, upright) in zip(level, fine, places):
        if p is None:
            continue
        columns = np.arange(max(0, int((x - gap / 2) * size)), min(size, int(np.ceil((x + w + gap / 2) * size))))
        rows = np.arange(max(0, int((1 - y - h - gap / 2) * size)), min(size, int(np.ceil((1 - y + gap / 2) * size))))
        u, v = np.meshgrid((columns + 0.5) / size, 1.0 - (rows + 0.5) / size)
        a, b = np.clip((u - x) / w, 0, 1), np.clip((v - y) / h, 0, 1)
        s, t = (1.0 - b, a) if upright else (a, b)
        normal = unit(on_grid(n, around, along, s, t))
        d = on_grid(tangents(p, n, upright), around, along, s, t)
        d = unit(d - np.sum(d * normal, axis=-1, keepdims=True) * normal)
        want = unit(on_grid(true, fine_around, fine_along, s, t))
        seen = np.stack([np.sum(want * axis, axis=-1) for axis in (d, np.cross(normal, d), normal)], axis=-1)
        picture[rows[0]:rows[-1] + 1, columns[0]:columns[-1] + 1] = seen
        largest = max(largest, float(np.degrees(np.arccos(np.clip(seen[..., 2].min(), -1, 1)))))
    return np.round((picture + 1.0) / 2 * 255).astype(np.uint8), largest
