"""Rehearsal of c107_belly_body with made-up points only: python3 -B tools/c107_belly_body_rehearsal.py"""
import math

import c107_belly_body as body

MACHS = {'V': (0.4, 0.6, 0.8, 0.9, 1.2, 1.96, 2.74, 3.48, 4.45), 'V2': (0.4, 0.6, 0.8, 1.0, 1.2, 2.0, 3.5), 'X': (2.37, 2.98, 3.90), 'K': (0.6, 0.9, 1.2, 2.0), 'B': (0.8, 0.9, 0.95, 1.05, 1.1, 2.0, 2.7, 3.5, 4.0)}
SHAPE = {'V': 'V clean', 'V2': 'V2', 'X': 'X 1+3', 'K': 'K N1C1', 'B': 'B'}
RE = {'V': 4.2e5, 'V2': 5e6, 'X': 1e6, 'K': 4e5, 'B': 1.1e6}
LOW, SUPERSONIC = body.MACH_BANDS[0], body.MACH_BANDS[2]
STEEP = body.ALPHA_BANDS[1]


def points(group, factor=lambda i: 1.0, end=1, move=0.0, re=None, sigma=0.03, small=None, by_mach=None):
    """Points on one end of the formula times `factor`, centre moved by `move`."""
    out = []
    for mach in MACHS[group]:
        for i, alpha in enumerate((35.0, 45.0, 55.0, 65.0, 80.0, 90.0)):
            pair, stations = body.calculated(SHAPE[group], mach, alpha, re or RE[group])
            out.append({'group': group, 'shape': SHAPE[group], 'mach': mach, 'alpha': alpha, 're': re or RE[group], 'cn': pair[end] * factor(i) * (by_mach or {}).get(mach, 1.0), 'sigma': sigma,
                        'sigma_small': sigma if small is None else small,
                        'x': stations[end] + move})
    return out


def everything(**how):
    return [p for g in MACHS for p in points(g, **how)]


def refuses(point):
    try:
        body.analyse([point])
    except ValueError:
        return True
    return False


def cases():
    release = lambda found: body.released(body.analyse(found))
    exact = release(everything())
    yield 'on the formula: every cell usable, ratios 1', all(v['verdict'] == 'usable' and all(abs(q - 1) < 1e-9 for q in v['ratios']) for v in exact.values())
    yield 'sources: SRB is one shape', exact[SUPERSONIC, STEEP]['sources'] == ['B', 'K', 'SRB', 'X']
    yield 'whole set 1.5 times: stop', all(v['verdict'] == 'stop' for v in release(everything(factor=lambda i: 1.5)).values())
    yield 'whole set 2.5 times: unusable', all(v['verdict'] == 'unusable' for v in release(everything(factor=lambda i: 2.5)).values())
    spread = release(points('V2', factor=lambda i: 1.25 if i % 2 else 1.0))
    yield 'points that disagree: range keeps both', abs(spread[LOW, STEEP]['ratios'][1] - 1.25) < 1e-9
    yield 'opposite errors do not hide a stop', release(points('V2', factor=lambda i: 1.9))[LOW, STEEP]['verdict'] == 'stop'
    yield 'centre moved .05: stop', all(v['verdict'] == 'stop' for v in release(everything(move=0.05)).values())
    yield 'centre moved .15: unusable', all(v['verdict'] == 'unusable' for v in release(everything(move=0.15)).values())
    low = points('V2', factor=lambda i: 1.9, re=1e6)
    mixed = body.analyse(points('V2') + low)
    yield 'low Reynolds numbers set no range', body.released(mixed)[LOW, STEEP]['ratios'][1] < 1 + 1e-9 and mixed['V2 low Re', LOW, STEEP]['report_only']
    yield 'one stopped report closes the cell', release(points('V2') + points('X', factor=lambda i: 1.5))[SUPERSONIC, STEEP]['stopped_by'] == ['X']
    yield 'two points: nothing to compare', release(points('X')[4:6])[SUPERSONIC, STEEP]['verdict'] == 'nothing to compare'
    yield 'refused: 95 deg, Mach .3, Mach 5.5, other report', all(refuses({**points('V')[0], **bad}) for bad in ({'alpha': 95.0}, {'mach': 0.3}, {'mach': 5.5}, {'group': 'N1'}))
    yield 'crossflow drag: rough end beyond the critical range', body.drag(0.26, math.log10(5e7))[1] == body.ROUGH
    lo, hi = body.drag(0.26, math.log10(1e6))
    yield 'crossflow drag: critical range has both ends', lo <= body.critical_floor() and hi == body.SUBCRITICAL
    joint = max(abs(a - b) for a, b in zip(body.drag(0.4999999, 6.5), body.drag(0.5, 6.5)))
    yield 'crossflow drag: no jump at .5', joint < 1e-5
    band_2, shallow = body.MACH_BANDS[1], body.ALPHA_BANDS[0]
    hidden = body.analyse(points('V', by_mach={0.9: 1.5}))['V', band_2, STEEP]
    yield 'Mach .9 at 1.5 and 1.2 at 1.0: the mean passes, the cell stops', hidden['whole'] == ['usable', 'usable'] and hidden['verdict'] == 'stop'
    wobble = release([{**p, 'x': p['x'] + (0.025 if i % 2 else 0.0)} for i, p in enumerate(points('X'))] + points('V', end=0, move=-0.02))
    yield 'centre off by +.025 and -.02: both directions kept', wobble[SUPERSONIC, STEEP]['shifts'] is not None and all(abs(abs(q) - 0.025) < 1e-6 for q in wobble[SUPERSONIC, STEEP]['shifts'])
    alone = release(points('V'))[LOW, STEEP]
    yield 'below Mach .8 without V2: report only', alone['report_only'] and not exact[LOW, STEEP]['report_only'] and not release(points('V'))[SUPERSONIC, STEEP]['report_only']
    yield 'V2 with two points there: report only', release(points('V') + [p for p in points('V2') if p['mach'] == 0.6 and p['alpha'] > 60.0][:2])[LOW, STEEP]['report_only']
    loose = points('X', factor=lambda i: 1.0 if i == 5 else 1.5, sigma=0.0)
    big = [{**p, 'sigma': p['cn'] / 3.0 if abs(p['alpha'] - 90.0) > 1 else 0.0, 'sigma_small': 0.01} for p in loose]
    seen = body.analyse(big)['X', SUPERSONIC, STEEP]
    yield 'large errors hide it, small ones stop it', seen['whole'][0] != 'stop' and seen['verdict'] == 'stop'
    yield 'one shape alone is said', alone['single_shape'] and not exact[SUPERSONIC, STEEP]['single_shape']

    bare = [{k: v for k, v in p.items() if k != 'x'} for p in points('B')]
    second = release(points('V') + bare)[body.MACH_BANDS[1], STEEP]
    yield 'B without a centre of pressure: a second shape, shifts from the others', second['sources'] == ['B', 'SRB'] and not second['single_shape'] and second['shifts'] is not None
    yield 'B does not stand in for V2', release(points('V') + bare)[LOW, STEEP]['report_only']
    yield 'B stopped closes the cell', release(points('V') + [{**p, 'cn': 1.6 * p['cn']} for p in bare])[body.MACH_BANDS[1], STEEP]['stopped_by'] == ['B']
    sphere = body.B['profile'][30]
    yield 'B: the sphere meets its cone without a step', abs((body.B['profile'][31][1] - sphere[1]) / (body.B['profile'][31][0] - sphere[0]) - math.tan(math.radians(31.25))) < 0.02

    def axial(offset, factor=1.0):
        zero = lambda p: 0.5 * math.cos(math.radians(p['alpha']))**2
        return [{**p, 'ca_zero': 0.5, 'ca': factor * zero(p) + offset, 'sigma_ca': 0.01, 'sigma_ca_small': 0.005} for p in points('V')]
    result = body.analyse_axial(axial(0.02))
    yield 'axial force: difference listed', all(abs(d - 0.02) < 1e-9 for v in result.values() for d in v['differences'])
    steep = body.released_axial(result)[SUPERSONIC, STEEP]
    yield 'axial force at 60 to 90 deg: no ratio, not checked, difference added', steep['verdict'] == 'not checked' and steep['ratios'] is None and body.axial_output(0.0, steep) == (0.0, steep['differences'][1])
    gentle = body.released_axial(body.analyse_axial(axial(0.0, 1.2)))[SUPERSONIC, shallow]
    low, high = body.axial_output(1.0, gentle)
    yield 'axial force at 30 to 60 deg: the wider of ratio and difference', gentle['verdict'] == 'usable' and abs(high - 1.2) < 1e-9 and low == 1.0 and body.axial_output(0.1, gentle)[1] > 0.12 + 1e-3
    shut = body.released_axial(body.analyse_axial(axial(0.0, 1.6)))[SUPERSONIC, shallow]
    try:
        body.axial_output(1.0, shut)
        yield 'axial force stopped: refused', False
    except ValueError:
        yield 'axial force stopped: refused', shut['verdict'] == 'stop'


if __name__ == '__main__':
    results = list(cases())
    for name, ok in results:
        print('ok  ' if ok else 'NOT ', name)
    raise SystemExit(0 if all(ok for _, ok in results) else 1)
