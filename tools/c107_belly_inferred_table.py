"""Inferred force and moment of ONE Starship flap at 60 to 90 deg angle of attack: aft below Mach 1.46, forward below Mach 1.96 (C107 part 2b, section 4e of
docs/findings/C107_2b_flap_method.md; ruling 123). simulated, inferred, NOT validated; never a reference or a pass threshold. Not for C136 before the supervisor
has confirmed the range.

    python3 tools/c107_belly_inferred_table.py            writes data/reference/c107/belly/starship_inferred.json (once)
    python3 tools/c107_belly_inferred_table.py --check    checks the stored table

C_N, C_Y: on 63.6 m2, to leeward and outward. C_m: about a station above the base of the Ship, on 63.6 m2 and 9 m. Force and moment stand apart: any force of the
range may go with any moment. There is no middle value.
"""
import functools
import hashlib
import json
import math
import sys
from concurrent.futures import ProcessPoolExecutor

import c107_belly_inferred as inferred
import c107_belly_inferred_run as run
import c107_belly_table as table

FOLDER = table.FOLDER
TARGET = FOLDER / 'starship_inferred.json'
LOW_MACHS = (0.1, 0.2, 0.3, 0.4, 0.5)            # added to those of the measured table; below the first: an error
JUST_BELOW = 1e-9                                # the last Mach number of a flap is the limit from below
JUMP = {'panel': 'N5 V2 ', 'mach': 0.95, 'alpha': (82.0, 86.5)}          # the three points of ruling 95, only for the group listed beside
FLAGS = ('simulated, inferred, not validated: no direct measurement was found; N1, N2, N4 and N5 are analogs and only widen; ADA054349, ADA070250 and ADA318705 could not be opened',
         'the lower end of C_N is negative: the data cannot exclude that an open flap adds no normal force; it does not say that the flap is useless (ruling 95)',
         'only the two ends, no middle value; force and moment in any combination',
         'nothing is measured below Mach 0.6, for a forward flap, or at flap angles of 90, 45 and 0 deg',
         'N1 stays failed and N4 stays stopped at Mach 0.6 and 0.9 to 1.2: widening does not turn them into a pass',
         '"without_three_points" was computed after seeing the result; for reference only, no conclusion may rest on it',
         'no moving flap, no pitch rate, no plume, no wake of the forward flap on the aft one, no hinge moment')


def machs(which):
    top = inferred.TOP_MACH[which]
    return (*LOW_MACHS, *(m for m in table.MACHS if m < top), top)


def is_jump(p):
    low, high = JUMP['alpha']
    return p['panel'].startswith(JUMP['panel']) and p['mach'] == JUMP['mach'] and low <= p['alpha'] <= high


def widenings():
    """The stored widening, refused if it was not made from the stored points, and the one without the three points of ruling 95."""
    stored = json.loads((FOLDER / 'widening.json').read_text())
    texts = {n: (FOLDER / n).read_bytes() for n in run.SOURCES}
    if {n: hashlib.sha256(t).hexdigest() for n, t in texts.items()} != stored['sha256']:
        raise ValueError('widening.json was made from other points')
    points = [p for t in texts.values() for p in json.loads(t)]
    rest = [p for p in points if not is_jump(p)]
    if len({(p['mach'], p['alpha']) for p in points if is_jump(p)}) != 3:
        raise ValueError('not the three points of ruling 95')
    size, _ = table.starship.dimensions()
    shares = tuple(1 - x / size['ship.height'] for x in run.CENTRE_OF_MASS)
    marked, lines = run.compare.with_errors(rest), functools.lru_cache(maxsize=None)(inferred.model_lines)
    return {which: {'used': stored['widening'][which]['used'], 'without_three_points': run.plain(inferred.widening(marked, shares, which, lines))} for which in inferred.WIDENING}


def outward(pair, unit):
    return [math.floor(pair[0] / unit * 1e4) / 1e4, math.ceil(pair[1] / unit * 1e4) / 1e4]


def node(job):
    which, mach, alpha, angle, root, by, record = job
    size, _ = table.starship.dimensions()
    area, diameter = math.pi * size['ship.diameter']**2 / 4, size['ship.diameter']
    at = min(mach, inferred.TOP_MACH[which] - JUST_BELOW)
    inferred.in_scope(which, at, alpha, angle)
    inferred.confirmed(record)
    plain = table.with_reading_errors(which, at, alpha, angle, root)
    shaped = lambda f: {'C_N': outward(f['C_N'], area), 'C_Y': outward(f['C_Y'], area), 'C_m': [outward(f[s], area * diameter) for s in table.STATIONS]}
    return {'calculated': shaped(plain), **{name: shaped(inferred.flap(plain, b, size, which, at, alpha)) for name, b in by.items()}}


def jobs(by, record):
    for which in inferred.WIDENING:
        for mach in machs(which):
            for angle in inferred.FLAP_ANGLES:
                for root in table.ROOTS:
                    for alpha in table.STEEP:
                        yield which, mach, alpha, angle, root, by[which], record


def build():
    record = inferred.search_record()
    inferred.confirmed(record)
    by = widenings()
    work = list(jobs(by, record))
    with ProcessPoolExecutor(table.PROCESSES) as pool:
        cells = list(pool.map(node, work, chunksize=4))
    out = {}
    for (which, mach, alpha, angle, root, *_), cell in zip(work, cells):
        for name, values in cell.items():
            out.setdefault(name, {}).setdefault(which, {}).setdefault(root, {}).setdefault(f'{angle:g}', {}).setdefault(f'{mach:g}', {})[f'{alpha:g}'] = values
    return {'note': 'One flap. ' + __doc__.split('\n\n')[-1].replace('\n', ' ').strip(), 'status': 'simulated', 'inferred': True, 'validated': False, 'supervisor_confirmed_range': 'ruling-2026-12-28-125-c107-low-speed-ranges-c136-use.md',
            'flags': FLAGS, 'search': record, 'stations_m': table.STATIONS, 'widened_by': by, 'flaps': out.pop('used'), 'listed_only': out}


def look_up(stored, which, mach, alpha, angle, station, root='filled', group=None):
    """{C_N, C_Y, C_m: (least, most)}: the widest of the nodes around in Mach number and alpha; between flap angles only from 60 to 90 deg; the moment is a
    straight line between two stations, which can only widen it."""
    nodes = machs(which)
    if not nodes[0] <= mach < inferred.TOP_MACH[which] or not table.STEEP[0] <= alpha <= table.STEEP[-1] or angle not in inferred.FLAP_ANGLES and not 60.0 < angle < 90.0:
        raise ValueError(f'{which} flap at {angle} deg, alpha {alpha} deg, Mach {mach}: outside the inferred table')
    cells = (stored['listed_only'][group] if group else stored['flaps'])[which][root]
    around = [cells[f'{d:g}'][f'{m:g}'][f'{a:g}'] for d in table.around(angle, inferred.FLAP_ANGLES) for m in table.around(mach, nodes) for a in table.around(alpha, table.STEEP)]
    beside = table.around(station, table.STATIONS)
    share = (station - beside[0]) / (beside[-1] - beside[0]) if len(beside) > 1 else 0.0
    first, last = (table.STATIONS.index(s) for s in (beside[0], beside[-1]))
    moments = [[c['C_m'][first][i] + share * (c['C_m'][last][i] - c['C_m'][first][i]) for i in (0, 1)] for c in around]
    wide = lambda pairs: (min(p[0] for p in pairs), max(p[1] for p in pairs))
    return {'C_N': wide([c['C_N'] for c in around]), 'C_Y': wide([c['C_Y'] for c in around]), 'C_m': wide(moments)}


CHECK_ALPHAS, CHECK_STATIONS = (61.2, 74.0, 88.7), (12.4, 41.0)


def between_nodes(stored):
    """How many calculated, not widened, ranges between the nodes the table does not hold; the worst by how much."""
    size, lines = table.starship.dimensions()
    area, diameter = math.pi * size['ship.diameter']**2 / 4, size['ship.diameter']
    out, total, worst = 0, 0, 0.0
    for which in inferred.WIDENING:
        cases = [{**c, 'above_base': lines[which]['x_from_base_m']['lower_end']} for c in table.starship.flap_cases(which)]
        for mach in [(a + b) / 2 for a, b in zip(machs(which), machs(which)[1:])]:
            for alpha in CHECK_ALPHAS:
                for angle in (*inferred.FLAP_ANGLES, 75.0):
                    found = table.raw(cases, mach, alpha, angle, True)
                    given = look_up(stored, which, mach, alpha, angle, 20.0)
                    for key, name, unit in (('C_N', 'C_N', area), ('C_Y', 'C_Y', area), (20.0, 'C_m', area * diameter)):
                        gap = max(given[name][0] - found[key][0] / unit, found[key][1] / unit - given[name][1])
                        out, total, worst = out + (gap > 1e-9), total + 1, max(worst, gap)
    return out, total, worst


def check(stored):
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)
    expect('nothing outside the range', all(table.refused(lambda q=q: look_up(stored, *q, 20.0)) for q in (
        ('aft', 1.46, 70.0, 90.0), ('forward', 1.96, 70.0, 90.0), ('aft', 0.05, 70.0, 90.0), ('aft', 1.0, 59.0, 90.0), ('aft', 1.0, 70.0, 30.0), ('aft', 1.0, 70.0, 50.0), ('aft', math.nan, 70.0, 90.0))))
    expect('nothing without the confirmed search', table.refused(lambda: inferred.confirmed({**stored['search'], 'supervisor_confirmed': None})))
    cells = lambda flaps: [(w, r, d, m, a, c) for w, x in flaps.items() for r, y in x.items() for d, z in y.items() for m, u in z.items() for a, c in u.items()]
    pairs = lambda c: (c['C_N'], c['C_Y'], *c['C_m'])
    used, plain, without = (cells(f) for f in (stored['flaps'], stored['listed_only']['calculated'], stored['listed_only']['without_three_points']))
    inside = lambda small, large: all(b[0] <= a[0] and a[1] <= b[1] for s, l in zip(small, large) for a, b in zip(pairs(s[-1]), pairs(l[-1])))
    expect('every cell there', len(used) == sum(len(machs(w)) for w in inferred.WIDENING) * len(inferred.FLAP_ANGLES) * len(table.ROOTS) * len(table.STEEP), f'{len(used)} cells')
    expect('the calculated range only becomes wider', inside(plain, used) and inside(plain, without))
    expect('without the three points it is not wider', inside(without, used))
    out, total, worst = between_nodes(stored)
    expect('between the nodes the table holds the calculated range', out == 0, f'{total - out} of {total}, worst {worst:.4f}')
    print('all ok' if good else 'NOT ok')
    return good


if __name__ == '__main__':
    if '--check' not in sys.argv:
        if TARGET.exists():
            raise SystemExit(f'{TARGET.name} is there: it is computed once')
        TARGET.write_text(json.dumps(build(), separators=(',', ':'), ensure_ascii=False) + '\n')
    raise SystemExit(not check(json.loads(TARGET.read_text())))
