"""Puts the readings of V, W, X, G1 to G4 into data/reference/c107/booster/points.json, in the form tools/c107_booster.py takes.

    python3 tools/c107_booster_reading/assemble.py g2.json g3.json g4.json      (outputs of g2_read.py, g3_read.py, g4_read.py)

Body: angle = 180 deg - alpha, C_N and C_A as printed, C_m with its sign turned: the reports count the centre of pressure from the nose
(x = reference - C_m / C_N D), tools/c107_booster.py from the engine end with the same formula. Fins: `reading` is the larger of the rms difference of two readings / sqrt 2 and half
the radius of the symbol (method, section 5)."""
import json
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import v_table
import w_table
import x_table

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import c107_booster_shapes as shapes

ROOT = Path(__file__).resolve().parents[2]
G1_FILE = ROOT / 'data/reference/c111/orion_fig23_fig27.yaml'
G1_HALF_RADIUS = 2.5 / 152.04 * 0.08 / 2        # symbol 5 units wide on fig. 23, where 152.04 units are .08
G2_HALF_RADIUS = 2.1 / 137.04 * 3.5 / 2
G3_HALF_RADIUS = 0.0107 / 2
G4_HALF_RADIUS = 0.000558 / 2
G4_CURVE_AT_07 = 0.0253                          # middle of the drawn line at Mach 0.70


def body():
    def point(mach, alpha, cn, cm, ca, **where):
        return {'mach': mach, 'angle': round(180.0 - alpha, 3), 'cn': cn, 'cm': -cm, 'ca': ca, **where}
    return {'V': [point(m, a, cn, cm, ca, page=page) for m, page, a, cn, cm, ca, _ in v_table.rows()],
            'W': [point(m, a, cn, cm, ca, page=page, run=run, nozzle=nozzle) for m, nozzle, page, run, a, cn, cm, ca, _ in w_table.rows()],
            'X': [point(m, a, cn, cm, ca, page=page) for m, page, a, cn, ca, cm, _, _ in x_table.rows()]}


def check_centres(points):
    """The centre from the engine end must be 1 - the printed XCP/L of V and W wherever C_N is not close to 0."""
    for name, table, alphas in (('V', v_table, 2), ('W', w_table, 4)):
        model = shapes.MODELS[name]
        for point, row in zip(points[name], table.rows()):
            if abs(point['cn']) > 0.3:
                found = (model['reference'] - point['cm'] / point['cn'] * model['diameter']) / model['length']
                assert abs(180.0 - row[alphas] - point['angle']) < 1e-6 and abs(found - (1.0 - row[-1])) < 2e-3, (name, point, row)


def orion():
    """Horizontal fins F2 and F4 of both figures (already in the repository since D-56)."""
    points, figure = [], None
    for line in G1_FILE.read_text().splitlines():
        if re.match(r'fig\d+_', line):
            figure = line.split('_')[0]
        found = re.match(r'\s+(F[24]): (\[\[.*\]\])', line)
        if figure and found:
            points += [{'mach': 0.9, 'alpha': a, 'deflection': 0.0, 'cn': cn, 'reading': round(G1_HALF_RADIUS, 6), 'figure': figure, 'fin': found[1]}
                       for a, cn in json.loads(found[2])]
    return points


def fins(g2, g3):
    square = []
    for mach, runs in g2.items():
        for deflection, series in zip((0.0, -10.0), runs):           # the second series is 0 near alpha = +9 deg: the fin is set against the flow
            square += [{'mach': float(mach), 'alpha': round(a, 2), 'deflection': deflection, 'cn': round(cn, 4), 'reading': round(G2_HALF_RADIUS, 4)}
                       for a, cn in series]
    differences = [(first - second)**2 for name in g3 for _, first, second in g3[name]]
    sigma = max(math.sqrt(sum(differences) / len(differences) / 2), G3_HALF_RADIUS)
    single = [{'mach': 2.5, 'alpha': a, 'deflection': 0.0, 'cn': first, 'reading': round(sigma, 5), 'fin': name[-1]}
              for name in g3 for a, first, _ in g3[name]]          # at 20 deg the second reading caught a neighbouring symbol
    return {'G1': orion(), 'G2': square, 'G3': single}


def shape(g4):
    slopes = [{'mach': m, 'slope': round((first + second) / 2, 5)} for m, first, second in g4]
    least = min(p['slope'] for p in slopes if 0.8 <= p['mach'] <= 1.6)
    return {'slopes': slopes, 'reading': round(G4_HALF_RADIUS, 5), 'curve at 0.7': G4_CURVE_AT_07, 'dip': round(least / G4_CURVE_AT_07, 3)}


if __name__ == '__main__':
    g2, g3, g4 = (json.loads(Path(name).read_text()) for name in sys.argv[1:4])
    record = {'body': body(), 'fins': fins(g2, g3), 'G4': shape(g4)}
    check_centres(record['body'])
    target = ROOT / 'data/reference/c107/booster/points.json'
    target.parent.mkdir(exist_ok=True)
    lines = []
    for part in ('body', 'fins'):
        groups = [f'  "{name}": [\n' + ',\n'.join('   ' + json.dumps(p) for p in points) + '\n  ]' for name, points in record[part].items()]
        lines.append(f' "{part}": {{\n' + ',\n'.join(groups) + '\n }')
    lines.append(' "G4": ' + json.dumps(record['G4']))
    target.write_text('{\n' + ',\n'.join(lines) + '\n}\n')
    print({k: len(v) for part in ('body', 'fins') for k, v in record[part].items()}, record['G4']['dip'])
