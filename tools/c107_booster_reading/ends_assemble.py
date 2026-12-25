"""Puts the readings of S, C6 and C8 into data/reference/c107/booster/ends_points.json, in the form tools/c107_booster_ends.py takes, and checks the
signs and moment references against another column before anything is compared (rules, section 14.4).

    python3 tools/c107_booster_reading/ends_assemble.py c3.json      (output of c3_read.py)

S: angle = 180 deg - alpha, C_m with its sign turned, as for V. C6, C8: the flat front end is the engine end, angle = alpha, C_m as printed; C_m is
taken between its own symbols at the angle of each C_N."""
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import s_table
from c3_read import RADIUS, UNIT

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import c107_booster_ends as last

ROOT = Path(__file__).resolve().parents[2]
TARGET = ROOT / 'data/reference/c107/booster/ends_points.json'
# S, clean body, Mach .899, PDF p. 222: alpha, C_N, C_m; centre / length from the nose read on the report's own plot, PDF p. 194
PLOTTED = [(91.49, 17.786, 7.3556, 0.553), (99.36, 17.5002, 3.1569, 0.571), (107.23, 16.4347, -1.9530, 0.594)]


def solid_booster():
    return [{'mach': mach, 'angle': round(180.0 - alpha, 3), 'cn': cn, 'cm': -cm, 'page': page} for mach, page, alpha, cn, cm in s_table.rows()]


def cylinders(raw):
    differences = [(p['eye'] - p['fit'])**2 for plots in raw.values() for p in plots['cn']]
    reading = max(math.sqrt(sum(differences) / len(differences) / 2), RADIUS / 2 / UNIT)
    out, curves = {}, []
    for group, plots in raw.items():
        points = []
        for mach in sorted({p['mach'] for p in plots['cn']}):
            moment = sorted((p['angle'], (p['eye'] + p['fit']) / 2) for p in plots['cm'] if p['mach'] == mach)
            force = [(p['angle'], round((p['eye'] + p['fit']) / 2, 4)) for p in plots['cn'] if p['mach'] == mach]
            curves.append(force)
            points += [{'mach': mach, 'angle': a, 'cn': cn, 'cm': round(float(np.interp(a, *zip(*moment))), 4)} for a, cn in force]
        out[group] = points
    sigma = round(last.cylinder_errors(curves, reading), 4)
    return {g: [{**p, 'sigma': sigma} for p in points] for g, points in out.items()}, reading, sigma


def check_plotted():
    for alpha, cn, cm, plotted in PLOTTED:
        found = (s_table.REFERENCE - cm / cn * s_table.DIAMETER) / s_table.LENGTH
        print(f'S, alpha {alpha}: centre {found:.3f} of the length from the nose, plotted {plotted}')
        assert abs(found - plotted) < 0.004


if __name__ == '__main__':
    check_plotted()
    bodies, reading, sigma = cylinders(json.loads(Path(sys.argv[1]).read_text()))
    sets = {'S': solid_booster(), **bodies}
    groups = [f' "{name}": [\n' + ',\n'.join('  ' + json.dumps(p) for p in points) + '\n ]' for name, points in sets.items()]
    TARGET.write_text('{\n' + ',\n'.join(groups) + '\n}\n')
    print({k: len(v) for k, v in sets.items()}, f'C6, C8: reading error {reading:.3f}, with the intercepts {sigma}')
