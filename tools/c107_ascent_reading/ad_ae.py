"""Adds the readings of AD, AE and N to points.json. usage: ad_ae.py ad_read.json ae_read.json points.json [n_read.json]"""
import collections
import json
import math
import sys

CRITICAL = {0.7: 16, 0.8: 20, 0.9: 30, 0.95: 40}  # AD fig. 2, its own study: above this half-angle the flow leaves the joint [deg]
GIMBAL = 10.456  # AE: calibers from the nose to station 100, where its centres are counted from
PER_CALIBER = 0.02 * 180 / math.pi  # AE: one caliber of the left scale is 0.02 per degree on the right one


def spread(pairs):
    """Error of one reading from the differences of two, in the units given."""
    return math.sqrt(sum((a - b) ** 2 for a, b in pairs) / len(pairs)) / math.sqrt(2)


def error(row, shared):
    half_radius = row['size'] / 2 * row['px']
    return math.hypot(max(shared, half_radius), row['rms'], row.get('tri', 0.0))


def flow(mach, theta, after):
    if not after:
        return 'cone alone'
    limit = CRITICAL.get(mach)
    if limit is None or theta < limit:
        return 'attached'
    return 'on the boundary' if theta == limit else 'separated'


def ad(rows):
    shared = {item: spread([(r['a'], r['b']) for r in rows if r['item'] == item]) for item in ('CN', 'CM')}
    by_key = {(r['item'], r['mach'], r['theta'], r['xd']): r for r in rows}
    for (item, mach, theta, after), r in by_key.items():
        if item != 'CN':
            continue
        cone = 0.5 / math.tan(math.radians(theta))
        length, e_n = cone + after, error(r, shared['CN'])
        common = {'set': 'AD', 'shape': f'AD {theta:g}+{after:g}', 'mach': {1.5: 1.46, 2.0: 1.96}.get(mach, mach) if after else mach, 'alpha': 0.0, 'alpha_reading': 0.0, 'flow': flow(mach, theta, after), 'second_hand': True}
        letter = 'abcdefghi'[(0.7, 0.8, 0.9, 0.95, 1.0, 1.1, 1.2, 1.5, 2.0).index(mach)]
        yield {**common, 'item': 'CN slope', 'value': round(r['a'], 4), 'reading': round(e_n, 4), 'figure': f'7{letter}'}
        moment = by_key.get(('CM', mach, theta, after))
        if moment is None:
            continue  # figure 8 shows no cone alone at Mach 0.8 and 0.9
        arm = moment['a'] / r['a']  # diameters ahead of the joint
        e_arm = math.hypot(error(moment, shared['CM']), arm * e_n) / r['a']
        yield {**common, 'item': 'CP slope', 'value': round((cone - arm) / length, 4), 'reading': round(e_arm / length, 4), 'figure': f'7{letter}, 8{letter}'}


def ae(rows):
    shared = {page: spread([(r['eye'], r['fit']) for r in rows if r['page'] == page]) for page in {r['page'] for r in rows}}
    for r in rows:
        e, common = error(r, shared[r['page']]), {'set': 'AE', 'shape': r['shape'], 'mach': r['mach'], 'item': r['item'], 'alpha': 0.0, 'alpha_reading': 0.0, 'figure': r['fig'], 'tunnel': r['tunnel']}
        value, e = ((r['fit'] * PER_CALIBER, e * PER_CALIBER) if r['item'] == 'CN slope' else (1 - r['fit'] / GIMBAL, e / GIMBAL))
        yield {**common, 'value': round(value, 4), 'reading': round(e, 4)}


N_REFERENCE, N_LENGTH, N_DIAMETER = 36.375 - 1.320, 36.375 - 0.291, 3.3924  # in; centres are counted forward of station 100


def n(rows):
    shared = {page: spread([(r['eye'], r['fit']) for r in rows if r['page'] == page]) for page in {r['page'] for r in rows}}
    for r in rows:
        e = error(r, shared[r['page']])
        value, e = ((math.degrees(r['fit'] / 100), math.degrees(e / 100)) if r['item'] == 'CN slope' else ((N_REFERENCE - r['fit'] * N_DIAMETER) / N_LENGTH, e * N_DIAMETER / N_LENGTH))
        yield {'set': 'N', 'shape': r['shape'], 'mach': r['mach'], 'item': r['item'], 'alpha': 0.0, 'value': round(value, 4), 'reading': round(e, 4), 'alpha_reading': 0.0, 'figure': r['fig']}


def main(ad_file, ae_file, target, n_file=None):
    with open(target) as f:
        kept = [p for p in json.load(f) if p['set'] not in ('AD', 'AE', 'N')]
    with open(ad_file) as f:
        first = list(ad(json.load(f)))
    with open(ae_file) as f:
        second = list(ae(json.load(f)))
    third = []
    if n_file:
        with open(n_file) as f:
            third = list(n(json.load(f)))
    points = kept + first + second + third
    with open(target, 'w') as f:
        f.write('[\n' + ',\n'.join(json.dumps(p) for p in points) + '\n]\n')
    print(collections.Counter((p['set'], p['item']) for p in points), len(points))


if __name__ == '__main__':
    main(*sys.argv[1:])
