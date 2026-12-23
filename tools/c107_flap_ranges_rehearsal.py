"""Rehearsal of c107_flap_ranges.py: the frozen CALCULATED (Newtonian) increments stand in for the measured ones, with the
errors of the measurements. No measured value is used and nothing is written. It shows what the rules can tell at best.

  python3 tools/c107_flap_ranges_rehearsal.py RULE CASE     RULE approved or proposed, CASE one of CASES

`proposed`, not approved: (A) a surface sets the range only within the angles of its own clear increments, one node beyond at
each end; a surface without clear increments only checks. (B) stop condition 5 counts only points up to 66 deg.
"""
import sys

import c107_flap_ranges as fr

CASES = {'perfect': {}, 'I*0.7': {'I': 0.7}, 'I*0.5': {'I': 0.5}, 'F*1.5': {'F': 1.5}, 'E*1.5': {'E': 1.5}}
approved_piece, approved_tally = fr.piece, fr.tally


def clear_span(points):
    angles = [t for p in points if fr.is_clear(p) for t, _ in p['terms'] if t is not None]
    if not angles:
        return None
    below = [t for t in fr.GRID if t < min(angles)]
    above = [t for t in fr.GRID if t > max(angles)]
    return (below[-1] if below else 0.0, above[0] if above else 90.0)


def proposed_piece(variants):
    found = approved_piece(variants)
    span = clear_span(next(iter(variants.values())))
    return {**found, 'range': [r if span and span[0] <= t <= span[1] else None for t, r in zip(fr.GRID, found['range'])]}


def proposed_tally(points, table):
    inside = [p for p in points if fr.is_clear(p) and all(t is None or t <= fr.CHECKED_THETA for t, _ in p['terms'])]
    return {**approved_tally(points, table), 'clear': len(inside), 'clear_not_checkable': sum(fr.widening(p, table) is None for p in inside)}


def rehearse(rule, case):
    if rule == 'proposed':
        fr.piece, fr.tally = proposed_piece, proposed_tally
    found = [{**r, 'value': r['calculated'] * CASES[case].get(r['set'], 1.0)} for r in fr.frozen_items()]
    result = fr.analyse(fr.surfaces(found, ('Cm',), fr.REPORTS), fr.surfaces(found, ('CN', 'CA'), fr.REPORTS))
    print(rule, case, f"widening {result['widening']:.3f}")
    print('  range', ' '.join(f'{t:g}:' + ('-' if r is None else f'{r[0]:.2f}..{r[1]:.2f}') for t, r in zip(fr.GRID, result['final'])))
    print('  clear points that can be checked', {k: f"{t['clear'] - t['clear_not_checkable']}/{t['clear']}" for k, t in result['left_out'].items()})
    print('  stop', result['stop'] or 'none')


if __name__ == '__main__':
    rehearse(*sys.argv[1:3])
