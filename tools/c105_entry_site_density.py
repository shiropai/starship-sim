"""C105 (Duet D-108): the Indian Ocean grid for the entry-site density check.

Usage:
  python3 -I tools/c105_entry_site_density.py --ne PATH            rebuild and compare with the committed files
  python3 -I tools/c105_entry_site_density.py --ne PATH --write    rebuild and overwrite them

PATH is Natural Earth's ne_10m_land.zip (version and SHA-256 in
data/reference/ocean_limits/natural_earth.json; the zip is not stored in the
repository). Standard library only.

Steps (the design was fixed in data/reference/ocean_limits/README.md before
any density was computed):

1. Resolve the ring of data/reference/ocean_limits/s23_indian_ocean.json:
   vertices printed in IHO S-23 (3rd ed. 1953) keep their coordinates; the
   points S-23 names without coordinates (kind ne_rule) are taken from the
   Natural Earth 10m land vertices by the rule written beside each one
   【推導】. Written to data/reference/ocean_limits/indian_ocean_ring.json.
2. Grid: 1° x 1° cell centres (lat = k + 0.5, lon = k + 0.5) with
   -89.5 <= lat <= 10.5 and 20.5 <= lon <= 146.5. A centre belongs to the
   Indian Ocean if it is inside the ring and not on land. Inside is the
   even-odd rule with the edges drawn as straight lines in longitude and
   latitude ("pc"). S-23 does not say how a "line joining" two points is
   drawn, so membership is also computed with the edges of kind "line"
   drawn as great circles ("gc") 【推導】. Land is the even-odd rule over all
   Natural Earth 10m land rings.
3. Written to data/reference/ocean_limits/indian_ocean_grid.csv: every
   centre in the pc or the gc region, with both flags. The densities are
   computed from this file by tests/checkpoints/C105_entry_site_density.rs
   (NRLMSISE-00 of the project), whose report tools/c105_entry_site_density.sh
   regenerates.
"""
import hashlib
import io
import json
import math
import os
import struct
import sys
import zipfile

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
DIR = os.path.join(ROOT, 'data', 'reference', 'ocean_limits')
SPEC = os.path.join(DIR, 's23_indian_ocean.json')
NE_MANIFEST = os.path.join(DIR, 'natural_earth.json')
RING = os.path.join(DIR, 'indian_ocean_ring.json')
GRID = os.path.join(DIR, 'indian_ocean_grid.csv')
STEP = 1.0
LAT_RANGE = (-89.5, 10.5)
LON_RANGE = (20.5, 146.5)
GC_STEPS = 256


def read_shp(data):
    """Polygon rings of an ESRI shapefile (shape type 5) as [(lon, lat), ...]."""
    off = 100
    rings = []
    while off < len(data):
        _, clen = struct.unpack('>ii', data[off:off + 8])
        off += 8
        rec = data[off:off + 2 * clen]
        off += 2 * clen
        if struct.unpack('<i', rec[:4])[0] != 5:
            continue
        nparts, npts = struct.unpack('<ii', rec[36:44])
        parts = list(struct.unpack('<%di' % nparts, rec[44:44 + 4 * nparts])) + [npts]
        p0 = 44 + 4 * nparts
        pts = struct.unpack('<%dd' % (2 * npts), rec[p0:p0 + 16 * npts])
        xy = list(zip(pts[0::2], pts[1::2]))
        for i in range(nparts):
            rings.append(xy[parts[i]:parts[i + 1]])
    return rings


def vertices_in(rings, lon0, lon1, lat0, lat1):
    return [(x, y) for r in rings for (x, y) in r if lon0 <= x <= lon1 and lat0 <= y <= lat1]


def resolve(spec, rings):
    """Coordinates of every ring vertex; ne_rule vertices by their rule."""
    def pick(box, key):
        v = vertices_in(rings, *box)
        if not v:
            raise SystemExit(f'no Natural Earth vertex in {box}')
        return min(v, key=key)
    south = lambda p: (p[1], p[0])
    rules = {
        'Ras Hafun, eastern extreme': lambda: pick((51.0, 51.7, 10.3, 10.6), lambda p: (-p[0], p[1])),
        'Cape Agulhas on 20° E': lambda: pick((19.9, 20.1, -35.5, -34.0), south),
        'South East Cape, Tasmania, on 146°55\' E': lambda: pick((144.5, 148.5, -44.0, -40.5), south),
        'South West Cape, Tasmania': lambda: pick((144.5, 146.3, -44.0, -40.5), lambda p: (p[1] + 0.5 * p[0], p[0])),
        'Tanjong Ngoendjoe, southern extreme of Sumba': lambda: pick((118.9, 120.9, -10.5, -9.3), south),
        'Tanjong Karosso, western point of Sumba': lambda: pick((118.9, 120.9, -10.5, -9.3), lambda p: (p[0], p[1])),
        'Lombok, southernmost point': lambda: pick((115.8, 116.65, -9.0, -8.1), south),
        'Bali, southernmost point': lambda: pick((114.4, 115.75, -9.0, -8.0), south),
        'Tanjong Bantenan, southeastern extreme of Java': lambda: pick((114.0, 114.7, -9.0, -8.3), south),
        'Dondra Head, southern point of Ceylon': lambda: pick((79.5, 82.0, 5.8, 10.0), south),
        'Addu Atoll, southern extremity': lambda: pick((73.0, 73.3, -0.8, -0.5), south),
    }
    out = []
    for v in spec['vertices']:
        lon, lat = v.get('lon'), v.get('lat')
        if v['kind'] == 'ne_rule':
            x, y = rules[v['name']]()
            # A coordinate S-23 prints is kept; Natural Earth gives the other.
            lon = lon if lon is not None else x
            lat = lat if lat is not None else y
        out.append({'name': v['name'], 'kind': v['kind'], 'edge': v['edge'], 'lon': round(lon, 6), 'lat': round(lat, 6)})
    return out


def great_circle(a, b, n):
    """n+1 points from a to b (lon, lat in degrees) along the great circle."""
    def vec(p):
        lo, la = math.radians(p[0]), math.radians(p[1])
        return (math.cos(la) * math.cos(lo), math.cos(la) * math.sin(lo), math.sin(la))
    u, v = vec(a), vec(b)
    w = math.acos(max(-1.0, min(1.0, sum(i * j for i, j in zip(u, v)))))
    pts = []
    for k in range(n + 1):
        t = k / n
        s0, s1 = math.sin((1 - t) * w) / math.sin(w), math.sin(t * w) / math.sin(w)
        x, y, z = (s0 * i + s1 * j for i, j in zip(u, v))
        pts.append((math.degrees(math.atan2(y, x)), math.degrees(math.atan2(z, math.hypot(x, y)))))
    return pts


def polygon(ring, gc):
    pts = []
    for i, v in enumerate(ring):
        a = (v['lon'], v['lat'])
        b = (ring[(i + 1) % len(ring)]['lon'], ring[(i + 1) % len(ring)]['lat'])
        if gc and v['edge'] == 'line':
            pts.extend(great_circle(a, b, GC_STEPS)[:-1])
        else:
            pts.append(a)
    return pts


def inside(poly, x, y):
    """Even-odd rule, ray towards +lon."""
    c = False
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1):
            c = not c
    return c


def land_mask(rings, points):
    """Points on land: even-odd rule over all rings, ray towards +lon. Grid
    latitudes are k + 0.5 degrees, so each ring edge is visited once and
    gives its crossing longitude for every grid latitude it spans."""
    lat0 = LAT_RANGE[0]
    nlat = int(round((LAT_RANGE[1] - lat0) / STEP)) + 1
    cross = [[] for _ in range(nlat)]
    for r in rings:
        n = len(r)
        for k in range(n):
            xa, ya = r[k]
            xb, yb = r[(k + 1) % n]
            if ya == yb:
                continue
            lo, hi = (ya, yb) if ya < yb else (yb, ya)
            # grid rows j with lo < lat_j <= hi, matching (ya > lat) != (yb > lat)
            j0 = max(0, math.floor((lo - lat0) / STEP) + 1)
            j1 = min(nlat - 1, math.floor((hi - lat0) / STEP))
            for j in range(j0, j1 + 1):
                la = lat0 + j * STEP
                if (ya > la) != (yb > la):
                    cross[j].append(xa + (la - ya) * (xb - xa) / (yb - ya))
    for c in cross:
        c.sort()
    import bisect
    out = []
    for la, lon in points:
        c = cross[int(round((la - lat0) / STEP))]
        out.append((len(c) - bisect.bisect_right(c, lon)) % 2 == 1)
    return out


def frange(a, b, s):
    n = int(round((b - a) / s))
    return [round(a + k * s, 6) for k in range(n + 1)]


def build(ne_zip):
    raw = open(ne_zip, 'rb').read()
    man = json.load(open(NE_MANIFEST))
    sha = hashlib.sha256(raw).hexdigest()
    if sha != man['sha256']:
        raise SystemExit(f'{ne_zip}: SHA-256 {sha} is not {man["sha256"]} (natural_earth.json)')
    z = zipfile.ZipFile(io.BytesIO(raw))
    rings = read_shp(z.read('ne_10m_land.shp'))
    spec = json.load(open(SPEC))
    ring = resolve(spec, rings)
    pc, gc = polygon(ring, False), polygon(ring, True)
    cand = [(la, lo) for la in frange(*LAT_RANGE, STEP) for lo in frange(*LON_RANGE, STEP)]
    flags = [(inside(pc, lo, la), inside(gc, lo, la)) for la, lo in cand]
    keep = [i for i, f in enumerate(flags) if f[0] or f[1]]
    pts = [cand[i] for i in keep]
    land = land_mask(rings, pts)
    rows = [(pts[j][0], pts[j][1], int(flags[keep[j]][0]), int(flags[keep[j]][1])) for j in range(len(pts)) if not land[j]]
    ring_doc = {
        '_doc': 'Resolved vertices of data/reference/ocean_limits/s23_indian_ocean.json (written by tools/c105_entry_site_density.py). edge is the kind of the edge from this vertex to the next.',
        'natural_earth_sha256': sha,
        'vertices': ring,
    }
    head = [
        '# Indian Ocean (IHO S-23 3rd ed. 1953, section 45) 1° grid cell centres not on Natural Earth 10m land.',
        '# Written by tools/c105_entry_site_density.py from s23_indian_ocean.json and ne_10m_land.zip',
        f'# (SHA-256 {sha}). in_pc: inside with straight edges in lon/lat; in_gc: inside with the',
        '# S-23 "line" edges drawn as great circles 【推導】. Columns lat, lon in degrees.',
        'lat,lon,in_pc,in_gc',
    ]
    grid_text = '\n'.join(head + [f'{a},{b},{c},{d}' for a, b, c, d in rows]) + '\n'
    return json.dumps(ring_doc, indent=1, ensure_ascii=False) + '\n', grid_text, rows


def main(argv):
    if '--ne' not in argv:
        raise SystemExit(__doc__)
    ring_text, grid_text, rows = build(argv[argv.index('--ne') + 1])
    print(f'{len(rows)} grid points; in_pc {sum(r[2] for r in rows)}, in_gc {sum(r[3] for r in rows)}, differ {sum(r[2] != r[3] for r in rows)}')
    if '--write' in argv:
        open(RING, 'w').write(ring_text)
        open(GRID, 'w').write(grid_text)
        print('written')
        return
    bad = [p for p, t in ((RING, ring_text), (GRID, grid_text)) if not os.path.exists(p) or open(p).read() != t]
    if bad:
        raise SystemExit('out of date: ' + ', '.join(os.path.relpath(p, ROOT) for p in bad))
    print('up to date')


if __name__ == '__main__':
    main(sys.argv[1:])
