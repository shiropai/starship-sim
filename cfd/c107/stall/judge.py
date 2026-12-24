"""Verdict of the last check of the stall (ruling 79). usage: judge.py WORKDIR STAGE_A_WORKDIR, or judge.py --rehearse
The predictions were written down before anything was built. All of D1, D2 and D2r must come true; there is no second try."""
import importlib.util
import os
import sys

import numpy as np

STAGE_A = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'stage_a')
sys.path.insert(0, STAGE_A)
spec = importlib.util.spec_from_file_location('judge_stage_a', f'{STAGE_A}/judge.py')
stage_a_judge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stage_a_judge)

SAME, EARLY = 1e-6, 20          # orders, D0: all 200 steps, or at least the first 20 and then the control D0c (ruling 82)
ORDERS, GAIN = 4.0, 1.0        # D2: orders below the uniform start, and more than C0w (the ruling asks 4; judge.py of stage A asks 3)
PERIODS = (41, 42, 43)         # D1, or whole multiples of them
LAGS = range(15, 136)
MANY = 0.05                    # D2: share of edges at first order above which it is called close to first order
OLD_LAGS = range(15, 80)       # D2r and D0c: where the strongest period is looked for
UP = 1.0                       # D2r: orders above the end of D2
OLD, LESS = (21, 22), 0.5      # D1: the old periods must have less than half of the strongest correlation


def correlation(level):
    """{lag: correlation of the change of the residual} over the second half, as in the tool of ruling 79 but up to three times 43."""
    change = np.diff(level)[len(level) // 2:]
    x = change - change.mean()
    return {k: float((x[:-k] * x[k:]).sum() / (x * x).sum()) for k in LAGS}


def period_moved(level):
    """(hit, strongest lag, its correlation, correlation at 21 and 22)"""
    same = correlation(level)
    best = max(same, key=same.get)
    moved = any(best == n * p for p in PERIODS for n in (1, 2, 3))
    old = [same[k] for k in OLD]
    return moved and same[best] > 0 and max(old) < LESS * same[best], best, same[best], old


def falls(level, start, of_c0w):
    """(hit, drop, drop of C0w), counted like stage A: from the first step of the uniform start to the highest of the last 500 steps."""
    drop, before = stage_a_judge.drop_from(level, start), stage_a_judge.drop_from(of_c0w, start)
    return bool(np.all(np.isfinite(level)) and drop >= ORDERS and drop >= before + GAIN), drop, before


def old_period(level):
    """(the strongest period is 21 or 22 or 2 or 3 times that, the period)"""
    same = {k: v for k, v in correlation(level).items() if k in OLD_LAGS}
    best = max(same, key=same.get)
    return bool(same[best] > 0 and any(best == n * p for p in OLD for n in (1, 2, 3))), best


def end_of(level):
    return level[-stage_a_judge.TAIL:].mean()


def stalls(level, start, of_c0w):
    """(hit, period): does not pass what D2 has to pass, and beats at the period of the counter (D0c). No number is no hit."""
    if not np.all(np.isfinite(level)):
        return False, None
    beats, best = old_period(level)
    return bool(beats and not falls(level, start, of_c0w)[0]), best


def stalls_again(level, start, of_c0w, of_d2):
    """(hit, period): stalls, and stands at least 1 order above the end of D2 (ruling 82)."""
    hit, best = stalls(level, start, of_c0w)
    return bool(hit and end_of(level) >= end_of(of_d2) + UP), best


def compared(level, of_c0w):
    """'same' over all 200 steps, 'same at first' over the first 20 only, or 'different'."""
    if len(level) != 200 or not np.all(np.isfinite(level)):
        return 'different', float('nan')
    apart = np.abs(level - of_c0w[:len(level)])
    return 'same' if apart.max() <= SAME else 'same at first' if apart[:EARLY].max() <= SAME else 'different', apart.max()


def same_program(work, stage_a):
    """The worse of D0 and D0p."""
    of_c0w = stage_a_judge.residuals(f'{stage_a}/C0w')
    found = []
    for name in ('D0', 'D0p'):
        verdict, apart = compared(stage_a_judge.residuals(f'{work}/{name}'), of_c0w)
        found.append(verdict)
        print(f'{name}: {verdict}, at most {apart:.1e} orders from the original program')
    return max(found, key=('same', 'same at first', 'different').index)


def control(work, stage_a):
    """D0c: the patched program without variables from the solution of C0w has to stall as before."""
    of_c0w, start = stage_a_judge.residuals(f'{stage_a}/C0w'), stage_a_judge.residuals(f'{stage_a}/A1w')[0]
    level = stage_a_judge.residuals(f'{work}/D0c')
    hit, best = stalls(level, start, of_c0w)
    print(f'D0c: {"stalls as before" if hit else "does NOT stall as before"}, period {best}, mean of the last 500 steps {end_of(level):.2f}')
    return hit


def edges_of(mesh):
    """Number of edges of a mesh of tetrahedra in SU2 format."""
    with open(mesh) as f:
        count = next(int(q.split('=')[1]) for q in f if q.startswith('NELEM'))
        cells = np.array([next(f).split()[:5] for _ in range(count)], dtype=np.int64)
    if not np.all(cells[:, 0] == 10):
        raise ValueError(f'{mesh}: not all cells are tetrahedra')
    pairs = np.concatenate([np.sort(cells[:, [i, j]], axis=1) for i in range(1, 5) for j in range(i + 1, 5)])
    return len(np.unique(pairs[:, 0] * (cells.max() + 1) + pairs[:, 1]))


def report(work, stage_a):
    read = lambda folder: stage_a_judge.residuals(folder)
    of_c0w, start = read(f'{stage_a}/C0w'), read(f'{stage_a}/A1w')[0]
    one, best, strength, old = period_moved(read(f'{work}/D1'))
    two, drop, before = falls(read(f'{work}/D2'), start, of_c0w)
    d2, d2r = read(f'{work}/D2'), read(f'{work}/D2r')
    three, again = stalls_again(d2r, start, of_c0w, d2)
    print(f'D1  {"hit" if one else "MISS"}: strongest period {best} ({strength:.2f}); at 21 and 22: {old[0]:.2f}, {old[1]:.2f}')
    print(f'D2  {"hit" if two else "MISS"}: drop {drop:.2f} orders, C0w {before:.2f}')
    print(f'D2r {"hit" if three else "MISS"}: period {again}, mean of the last 500 steps {end_of(d2r):.2f}, D2 {end_of(d2):.2f}, C0w {end_of(of_c0w):.2f} (for information)')
    if os.path.exists(f'{work}/D0c/done'):
        print('the program is not the original one to rounding: the control is D0c, not D0')
    edges = edges_of(f'{stage_a}/wide.su2')
    for name in ('D1', 'D2', 'D2r'):
        counts = np.loadtxt(f'{work}/{name}/edges.csv', delimiter=',')
        most = counts[-500:, 2].max()
        print(f'{name}: edges at first order, last 500 steps {counts[-500:, 2].min():.0f} to {most:.0f} of {edges:.0f} ({100 * most / edges:.2f} %)')
        if name == 'D2' and most > MANY * edges:
            print('D2 is close to a first-order calculation: not a method for stage B as it stands')
    places = np.loadtxt(f'{work}/D2/edges_last.csv', delimiter=',', ndmin=2)
    if len(places):
        print(f'D2: {len(places)} edges, between {places[:, 1:].min(axis=0).round(2)} and {places[:, 1:].max(axis=0).round(2)}; list in edges_last.csv')
    print('CAUSE CONFIRMED' if one and two and three else 'cause not confirmed: the line of three-dimensional runs is closed')


def rehearse():
    random = np.random.default_rng(1)
    good = True

    def expect(name, holds):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name)

    def saw(period, steps, low=-7.0, jump=1.5, noise=0.05):
        phase = np.arange(steps) % period
        return low + jump * np.exp(-phase / 4.0) + noise * random.normal(size=steps)

    stalled = saw(22, 4000)
    for p in PERIODS:
        expect(f'jumps every {p} steps: moved', period_moved(saw(p, 2000))[0])
    for p in (20, 21, 22, 23, 30, 40, 44):
        expect(f'jumps every {p} steps: not moved', not period_moved(saw(p, 2000))[0])
    expect('noise only: not moved', not period_moved(random.normal(size=2000))[0])
    down = np.maximum(-1.0 - np.arange(4000) / 300.0, -12.0)
    expect('falls to -12: passes', falls(down, -1.0, stalled)[0])
    expect('stalls like C0w: does not pass', not falls(saw(22, 4000), -1.0, stalled)[0])
    expect('4 orders but less than 1 more than C0w: does not pass', not falls(np.full(4000, -6.0), -1.0, stalled)[0])
    expect('not a number: does not pass', not falls(np.full(4000, np.nan), -1.0, stalled)[0])
    again = lambda level: stalls_again(level, -1.0, stalled, down)[0]
    expect('back at the level of C0w, period 22: stalls again', again(saw(22, 2000)))
    expect('1 order below C0w, period 22: stalls again', again(saw(22, 2000, low=-8.0)))
    expect('period 21: stalls again', again(saw(21, 2000)))
    expect('the level of C0w, period 30: no hit', not again(saw(30, 2000)))
    expect('rises slowly without a period: no hit', not again(np.linspace(-12.0, -7.0, 2000) + 0.05 * random.normal(size=2000)))
    expect('stays down: does not stall again', not again(-12.0 + 0.05 * random.normal(size=2000)))
    expect('less than 1 order above D2: no hit', not again(saw(22, 2000, low=-11.8, jump=0.5)))
    expect('not a number: no hit', not again(np.full(2000, np.nan)))
    exact = stalled[:200]
    late = exact + np.where(np.arange(200) < 50, 0.0, 1e-3)
    early = exact + np.where(np.arange(200) < 10, 0.0, 1e-3)
    expect('D0 equal: goes on without D0c', compared(exact, stalled)[0] == 'same')
    expect('D0 differs after step 20: D0c', compared(late, stalled)[0] == 'same at first')
    expect('D0 differs before step 20: stop', compared(early, stalled)[0] == 'different')
    expect('D0 too short: stop', compared(exact[:150], stalled)[0] == 'different')
    expect('D0c stalls with period 22: goes on', stalls(saw(22, 2000), -1.0, stalled)[0])
    expect('D0c falls: stop', not stalls(down[2000:] + 0.05 * random.normal(size=2000), -1.0, stalled)[0])
    expect('D0c stalls with period 30: stop', not stalls(saw(30, 2000), -1.0, stalled)[0])
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(rehearse()) if sys.argv[1] == '--rehearse' else report(*sys.argv[1:3])
