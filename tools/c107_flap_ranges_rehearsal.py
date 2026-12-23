"""Rehearsal of c107_flap_ranges.py: the frozen CALCULATED (Newtonian) increments stand in for the measured ones, with the
errors of the measurements. No measured value is used and nothing is written. It shows what the rules can tell at best.

  python3 tools/c107_flap_ranges_rehearsal.py REPORT FACTOR     e.g. `I 0.7` multiplies all increments of report I by 0.7;
                                                                `none 1` leaves them as they are

Ruling 56 additions 4 and 5: `none 1` must not stop. F times 0.7 is not detected; that is the resolution of the method.
"""
import sys

import c107_flap_ranges as fr


def show(name, result):
    print(name, f"widening {result['widening']:.3f}", 'stop', result['stop'] or 'none')
    print('  ', ' '.join(f'{t:g}:' + ('-' if r is None else f'{r[0]:.2f}..{r[1]:.2f}') for t, r in zip(fr.GRID, result['final'])))


def rehearse(report, factor):
    found = [{**r, 'value': r['calculated'] * (factor if r['set'] == report else 1.0)} for r in fr.frozen_items()]
    moments, others = fr.surfaces(found, ('Cm',), fr.REPORTS), fr.surfaces(found, ('CN', 'CA'), fr.REPORTS)
    pieces = {key: fr.piece(variants) for key, variants in moments.items()}
    result = fr.analyse_changed(moments, others, pieces, fr.allowed_nodes(moments))
    print('==', report, factor)
    if report == 'none':
        print('allowed nodes', result['allowed_nodes'])
    show('changed rules', result)
    print('   clear points checked', {k: f"{t['clear_checked_once_per_point']} ({t['clear_checked_without_extension']} without extension)" for k, t in result['left_out'].items()},
          'widening by report', {k: round(t['widening'], 3) for k, t in result['left_out'].items()}, 'forces', round(result['force_check']['widening'], 3))
    show('first rules', fr.analyse(moments, others, pieces))


if __name__ == '__main__':
    rehearse(sys.argv[1], float(sys.argv[2]))
