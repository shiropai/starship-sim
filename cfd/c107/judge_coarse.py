"""Verdict on the four coarse states with the corrected shape (ruling 55, addition 7), fixed before any of them was run.
Reads no measured coefficient, only the increment sizes. Criteria 1 and 2 are taken at 1,200 steps, as before; criterion 3 needs 2,400.
The figures at 2,400 steps for criteria 1 and 2 are printed for information. usage: judge_coarse.py WORKDIR"""
import sys
from converge import COLUMN, SIZE, history
work = sys.argv[1]
mean = lambda h, k: sum(q[k] for q in h[-500:]) / 500


def drop_and_span(h, size):
    tail = h[-500:]
    return (h[0]['res'] - max(q['res'] for q in tail),
            {k: (max(q[k] for q in tail) - min(q[k] for q in tail)) / size[k] for k in COLUMN})


passed = {}
for alpha in ('30.17', '50.21'):
    for sweep in ('m10', 'p10'):
        size, full = SIZE[alpha], history(f'{work}/{sweep}c@{alpha}+cfl')
        assert len(full) == 2400, len(full)
        half = full[:1200]
        drop, span = drop_and_span(half, size)
        shift = {k: abs(mean(full, k) - mean(half, k)) / size[k] for k in COLUMN}
        ok = [drop >= 3, span['CA'] < .01 and span['Cm'] < .01, shift['CA'] < .01 and shift['Cm'] < .01]
        passed[alpha, sweep] = all(ok)
        text = lambda d: ' '.join(f'{k} {100 * v:.3f}%' for k, v in d.items())
        print(f'{sweep}c@{alpha}', 'PASS' if all(ok) else 'FAIL', ok)
        print(f'   1 residual drop {drop:.2f} (need 3), mean of last 500 {half[0]["res"] - mean(half, "res"):.2f}')
        print('   2 span of last 500:', text(span), '(CN report only)')
        print('   3 shift of the 500-step mean, 1,200 to 2,400:', text(shift), '(CN report only)')
        late, late_span = drop_and_span(full, size)
        print(f'   for information, at 2,400 steps: drop {late:.2f}, span', text(late_span))
        print('   means at 2,400:', ' '.join(f'{k} {mean(full, k):.5f}' for k in COLUMN))
low = passed['30.17', 'm10'] and passed['30.17', 'p10']
print('ALL PASS: medium and fine as planned' if all(passed.values()) else
      '30 deg ONLY: medium and fine for 30 deg, 50 deg not converged, no phase 2' if low else
      'CLOSED: phase 1 not converged, no third repair, no comparison with the measurement')
