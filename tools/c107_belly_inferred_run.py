"""How much N1, N4, N5 (and N2 at 30 deg) widen the calculated ends of the flaps at low speed (section 4e of docs/findings/C107_2b_flap_method.md):
ratios and excesses only, no force of the Starship (rulings 87, 92).

    python3 tools/c107_belly_inferred_run.py        writes data/reference/c107/belly/widening.json
"""
import functools
import hashlib
import json

import c107_belly_compare as compare
import c107_belly_inferred as inferred
import c107_belly_models as models
import c107_belly_points as pointed
from c107_belly_run import plain

CENTRE_OF_MASS = (12.4, 41.0)        # m from the engine end: outermost places of the spread layer in data/reference/c136/cg_range.json (ruling 89)
FARTHEST_CENTRE = 0.005              # body lengths between the centre of the trapezoid and that of the drawing (ruling 92)
SOURCES = ('points.json', 'points_n5.json')


def centres():
    """Middle of the area of each fin of N5, trapezoid and drawing. Refuses if they are too far apart along the body."""
    found = {fin: models.n5_shape(fin) for fin in models.N5_FINS}
    apart = {fin: abs(s['ahead']['trapezoid'] - s['ahead']['drawing']) for fin, s in found.items()}
    if max(apart.values()) > FARTHEST_CENTRE:
        raise ValueError(f'the trapezoid does not have the centre of the drawn fin: {apart}')
    return found


def missing(points):
    """Pairs and Mach numbers of N5 for which there is no difference, because one of the two configurations was not measured there."""
    there = {(p['panel'], p['mach']) for p in points}
    return [f'{fin} Mach {m}' for fin in models.N5_FINS for m in pointed.N5_MACHS if (f'N5 {fin} r0', m) not in there]


def wrong_way(points):
    """Points whose fin pushes against the crossflow or, from the end of the body, noses up. They stay in; the list only checks the signs."""
    ahead_of = lambda p: compare.PANELS[p['panel']][1]['moment_centre'] / compare.PANELS[p['panel']][1]['length']
    return [{k: p.get(k) for k in ('panel', 'mach', 'alpha', 'value', 'station')} for p in points
            if p['panel'].startswith('N5') and (p['value'] < 0 or 'station' in p and p['value'] * (p['station'] - ahead_of(p)) < 0)]


def groups(which):
    """The group that is used and those listed beside it."""
    without = tuple(p for p in inferred.WIDENING[which] if p not in inferred.THIRD_REPORT)
    single = {f'{centre} in, length {length} in': without + tuple(f'N5 {fin} r{k}' for fin in models.N5_FINS) for k, (centre, length) in enumerate(models.N5_REFERENCES)}
    return {'used': inferred.WIDENING[which], 'without N5': without, **{f'moment reference {name}': panels for name, panels in single.items()}}


def run(points, height):
    shares = tuple(1 - x / height for x in CENTRE_OF_MASS)
    marked, lines = compare.with_errors(points), functools.lru_cache(maxsize=None)(inferred.model_lines)
    return {which: {name: plain(inferred.widening(marked, shares, which, lines, panels)) for name, panels in groups(which).items()} for which in inferred.WIDENING}


def main():
    folder = pointed.FOLDER
    texts = [(folder / name).read_bytes() for name in SOURCES]
    points = [p for text in texts for p in json.loads(text)]
    size, _ = inferred.table.starship.dimensions()
    record = {'note': 'widening of the calculated ends, not forces; simulated, inferred, not validated', 'ratio': 'measured / nearer calculated end',
              'sha256': {n: hashlib.sha256(t).hexdigest() for n, t in zip(SOURCES, texts)}, 'fins of N5': plain(centres()),
              'N5 not measured': missing(points), 'N5 against the expected sign': wrong_way(points), 'widening': run(points, size['ship.height'])}
    (folder / 'widening.json').write_text(json.dumps(record, indent=1, ensure_ascii=False) + '\n')
    print(json.dumps(record, indent=1, ensure_ascii=False))


if __name__ == '__main__':
    main()
