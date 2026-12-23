"""The three conditions of ruling 55, addition 6, fixed before any frozen step was run. Reads no measured coefficient, only the increment sizes.
usage: judge_freeze.py WORKDIR"""
import sys
from converge import COLUMN, SIZE, history
work, good = sys.argv[1], True
STATES = ['m10c@30.17', 'p10c@30.17', 'm10c@50.21', 'p10c@50.21']
mean = lambda h, k: sum(q[k] for q in h[-500:]) / 500


def check(name, ok, text):
    global good
    good &= ok
    print('  ', 'ok ' if ok else 'NO ', name, text)


for s in STATES:
    size, before, after = SIZE[s.split('@')[1]], history(f'{work}/{s}+cfl'), history(f'{work}/{s}+frz1200')
    tail = after[-500:]
    print(s, 'frozen steps', len(after))
    drop = before[0]['res'] - max(q['res'] for q in tail)
    check('1 residual', len(after) >= 500 and drop >= 3, 'drop from the very first step %.2f (mean %.2f, end %.2f)' % (drop, before[0]['res'] - mean(after, 'res'), before[0]['res'] - after[-1]['res']))
    for k in COLUMN:
        span = (max(q[k] for q in tail) - min(q[k] for q in tail)) / size[k]
        check('1 span', span < .01, '%s %.4f %%' % (k, 100 * span))
        shift = abs(mean(after, k) - mean(before, k)) / size[k]
        if k == 'CN':
            print('       report only: CN moved %.3f %% on freezing' % (100 * shift))
        else:
            check('2 before/after freezing', shift < .01, '%s %.3f %%' % (k, 100 * shift))
size, a, b = SIZE['30.17'], history(f'{work}/m10c@30.17+frz1200'), history(f'{work}/m10c@30.17+frz2400')
for k in ('CA', 'Cm'):
    d = abs(mean(a, k) - mean(b, k)) / size[k]
    check('3 frozen at 1,200 or 2,400', d < .01, '%s %.3f %%' % (k, 100 * d))
print('FREEZE', 'PASS: all states the same way' if good else 'STOP: phase 1 not converged, send to the supervisor')
