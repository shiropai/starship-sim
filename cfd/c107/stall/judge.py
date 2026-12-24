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

SAME = 1e-6                    # orders, D0
ORDERS, GAIN = 4.0, 1.0        # D2: orders below the uniform start, and more than C0w (the ruling asks 4; judge.py of stage A asks 3)
PERIODS = (41, 42, 43)         # D1, or whole multiples of them
LAGS = range(15, 136)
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


def stalls_again(level, start, of_c0w):
    """(hit, mean of the last 500 steps): does not pass what D2 has to pass, and is back within 0.5 orders of C0w (BACK of stage A)."""
    return bool(not falls(level, start, of_c0w)[0] and stage_a_judge.back_at(level, of_c0w)), level[-stage_a_judge.TAIL:].mean()


def same_program(work, stage_a):
    of_c0w = stage_a_judge.residuals(f'{stage_a}/C0w')
    good = True
    for name in ('D0', 'D0p'):
        level = stage_a_judge.residuals(f'{work}/{name}')
        apart = np.abs(level - of_c0w[:len(level)]).max()
        good &= bool(len(level) == 200 and apart <= SAME)
        print(f'{name}: {len(level)} steps, at most {apart:.1e} orders from the original program')
    return good


def report(work, stage_a):
    read = lambda folder: stage_a_judge.residuals(folder)
    of_c0w, start = read(f'{stage_a}/C0w'), read(f'{stage_a}/A1w')[0]
    one, best, strength, old = period_moved(read(f'{work}/D1'))
    two, drop, before = falls(read(f'{work}/D2'), start, of_c0w)
    three, level = stalls_again(read(f'{work}/D2r'), start, of_c0w)
    print(f'D1  {"hit" if one else "MISS"}: strongest period {best} ({strength:.2f}); at 21 and 22: {old[0]:.2f}, {old[1]:.2f}')
    print(f'D2  {"hit" if two else "MISS"}: drop {drop:.2f} orders, C0w {before:.2f}')
    print(f'D2r {"hit" if three else "MISS"}: mean of the last 500 steps {level:.2f}, C0w {of_c0w[-500:].mean():.2f}')
    for name in ('D1', 'D2', 'D2r'):
        counts = np.loadtxt(f'{work}/{name}/edges.csv', delimiter=',')
        print(f'{name}: edges at first order, last 500 steps {counts[-500:, 2].min():.0f} to {counts[-500:, 2].max():.0f}')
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
    expect('back at the level of C0w: stalls again', stalls_again(saw(22, 2000), -1.0, stalled)[0])
    expect('stays down: does not stall again', not stalls_again(np.full(2000, -12.0), -1.0, stalled)[0])
    expect('stalls somewhere else: no hit', not stalls_again(saw(22, 2000, low=-4.0), -1.0, stalled)[0])
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(rehearse()) if sys.argv[1] == '--rehearse' else report(*sys.argv[1:3])
