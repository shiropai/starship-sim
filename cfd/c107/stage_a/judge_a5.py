"""Verdict of the time-accurate cases A5a and A5b (docs/findings/C107_3d_plan.md, section 11; rulings 72 and 76). Written before any run.
usage: judge_a5.py WORKDIR      reads A5a and A5b      judge_a5.py test      made-up signals only
Three answers: 'oscillates', 'steady', 'cannot tell' (then the 3-D line is closed as "cause not found"). Times in D/V.
Every threshold below is the project's own number; none has a source."""
import csv
import sys

import numpy as np

import cases

FORCES = ('CFx', 'CFz', 'CMy')
DISCARD = 20.0                    # start-up from the stalled solution, never looked at for the verdict
C0W_STOOD = -6.37                 # mean density residual of the last 500 steps of C0w (results.txt)
INNER_DROP = 2.0                  # a time step is solved: 2 orders below its first inner iteration, or 2 orders below where C0w stood
INNER_LEVEL = C0W_STOOD - INNER_DROP
UNSOLVED = 0.05                   # largest share of unsolved time steps
FLOOR = 1e-3                      # of the mean: smaller amplitudes and drifts count as none
SAME_AMPLITUDE, SAME_FREQUENCY = 0.20, 0.10
PERIODS = 5                       # fewest periods in each half of the window
PEAK = 0.5                        # share of the variance within the peak


def read(path):
    """(values of the last inner iteration of every time step, first and last density residual of every time step)"""
    with open(path) as f:
        rows = list(csv.reader(f))
    head = [c.strip().strip('"') for c in rows[0]]
    steps = {}
    for q in rows[1:]:
        if len(q) == len(head):
            steps.setdefault(int(q[head.index('Time_Iter')]), []).append(q)
    ordered = [steps[k] for k in sorted(steps)]
    pick = lambda q, name: float(q[head.index(name)])
    return {n: np.array([pick(s[-1], n) for s in ordered]) for n in FORCES}, np.array([[pick(s[0], 'rms[Rho]'), pick(s[-1], 'rms[Rho]')] for s in ordered])


def unsolved(residuals):
    """Share of time steps that reached neither the drop nor the level; a residual that is no number counts as unsolved."""
    first, last = residuals.T
    return float(np.mean(~((first - last >= INNER_DROP) | (last <= INNER_LEVEL))))


def by_level_only(residuals):
    """Share of time steps that count as solved only because they lie below INNER_LEVEL (ruling 73, section 5)."""
    first, last = residuals.T
    return float(np.mean((first - last < INNER_DROP) & (last <= INNER_LEVEL)))


def describe(signal, step):
    """Mean, amplitude (root 2 times the standard deviation about a straight line), main frequency and the share of the variance in its peak."""
    t = np.arange(len(signal)) * step
    rest = signal - np.polyval(np.polyfit(t, signal, 1), t)
    power = np.abs(np.fft.rfft(rest * np.hanning(len(rest)), 8 * len(rest)))**2
    frequency = np.fft.rfftfreq(8 * len(rest), step)
    top = int(np.argmax(power))
    near = np.abs(frequency - frequency[top]) <= 2 / (len(rest) * step)
    share = float(power[near].sum() / power.sum()) if power.sum() > 0 else 0.0
    return {'mean': float(signal.mean()), 'amplitude': float(np.sqrt(2) * rest.std()), 'frequency': float(frequency[top]), 'peak': share}


def halves(signal, step):
    kept = signal[round(DISCARD / step):]
    middle = len(kept) // 2
    return [describe(kept[:middle], step), describe(kept[middle:], step)]


def close(a, b, share):
    return abs(a - b) <= share * max(abs(a), abs(b))


def one_run(signal, step):
    """('oscillates' | 'steady' | why not)"""
    first, second = halves(signal, step)
    floor = FLOOR * abs(second['mean'])
    if max(first['amplitude'], second['amplitude']) < floor:
        return ('steady' if abs(first['mean'] - second['mean']) < floor else 'still drifting'), second
    if min(first['amplitude'], second['amplitude']) < floor or not close(first['amplitude'], second['amplitude'], SAME_AMPLITUDE):
        return 'amplitude still changing', second
    if abs(first['mean'] - second['mean']) > max(floor, SAME_AMPLITUDE * second['amplitude']):
        return 'mean still changing', second
    if min(first['peak'], second['peak']) < PEAK:
        return 'no single frequency', second
    if second['frequency'] * (len(signal) * step - DISCARD) / 2 < PERIODS or not close(first['frequency'], second['frequency'], SAME_FREQUENCY):
        return 'frequency not settled', second
    return 'oscillates', second


def verdict(runs):
    """`runs`: {name: (forces, residuals, step)} of the two time steps. (answer, reasons)"""
    reasons = [f'{n}: {100 * unsolved(r):.1f} % of the time steps not solved' for n, (_, r, _) in runs.items() if unsolved(r) > UNSOLVED]
    if any(not np.all(np.isfinite(q)) for f, _, _ in runs.values() for q in f.values()):
        reasons.append('a force is no number')
    if any(len(next(iter(f.values()))) * step < cases.TIME_SPAN * 0.999 for f, _, step in runs.values()):
        reasons.append('a run is shorter than the planned time')
    if reasons:
        return 'cannot tell', reasons
    found = {c: [one_run(f[c], step) for f, _, step in runs.values()] for c in FORCES}
    states = {c: [q[0] for q in v] for c, v in found.items()}
    listed = [f'{c}: {s}' for c, s in states.items()]
    if all(s == ['steady', 'steady'] for s in states.values()):
        agree = all(abs(a['mean'] - b['mean']) < FLOOR * abs(b['mean']) for (_, a), (_, b) in found.values())
        return ('steady' if agree else 'cannot tell'), listed + ([] if agree else ['the two time steps end at different values'])
    if any(s not in ('steady', 'oscillates') for v in states.values() for s in v) or any(len(set(v)) > 1 for v in states.values()):
        return 'cannot tell', listed
    for c, ((state, a), (_, b)) in found.items():
        if state == 'oscillates' and not (close(a['amplitude'], b['amplitude'], SAME_AMPLITUDE) and close(a['frequency'], b['frequency'], SAME_FREQUENCY)):
            return 'cannot tell', listed + [f'{c}: amplitude or frequency depends on the time step']
    return 'oscillates', listed


def made_up(shape, solved=True, span=None):
    """Two runs of one signal; `shape(t, step, rng)` is added to 1."""
    runs = {}
    for k, (name, step) in enumerate(cases.TIME_STEPS.items()):
        t = np.arange(round((span or cases.TIME_SPAN) / step)) * step
        signal = 1 + shape(t, step, np.random.default_rng(72 + k))
        runs[name] = ({c: signal for c in FORCES}, np.tile([-4.0, -6.5 if solved else -5.0], (len(t), 1)), step)
    return runs


def test():
    decay = lambda t: 0.05 * np.exp(-t / 4)
    wave = lambda t, a=0.01, f=0.5: a * np.sin(2 * np.pi * f * t)
    expected = [
        ('sine and decay', 'oscillates', made_up(lambda t, s, r: decay(t) + wave(t))),
        ('sine, decay and a little noise', 'oscillates', made_up(lambda t, s, r: decay(t) + wave(t) + r.normal(0, 0.001, len(t)))),
        ('decay alone', 'steady', made_up(lambda t, s, r: decay(t))),
        ('slow decay', 'cannot tell', made_up(lambda t, s, r: 0.05 * np.exp(-t / 40))),
        ('noise alone', 'cannot tell', made_up(lambda t, s, r: r.normal(0, 0.01, len(t)))),
        ('noise below the floor', 'steady', made_up(lambda t, s, r: r.normal(0, 0.0003, len(t)))),
        ('sine that dies out slowly', 'cannot tell', made_up(lambda t, s, r: wave(t, 0.03) * np.exp(-t / 20))),
        ('amplitude follows the time step', 'cannot tell', made_up(lambda t, s, r: wave(t, 0.2 * s))),
        ('frequency follows the time step', 'cannot tell', made_up(lambda t, s, r: wave(t, 0.01, 0.05 / s))),
        ('too few periods', 'cannot tell', made_up(lambda t, s, r: wave(t, 0.01, 0.15))),
        ('steady at two different values', 'cannot tell', made_up(lambda t, s, r: decay(t) + 0.1 * s)),
        ('sine, time steps not solved', 'cannot tell', made_up(lambda t, s, r: wave(t), solved=False)),
        ('sine, run cut short', 'cannot tell', made_up(lambda t, s, r: wave(t), span=30.0)),
    ]
    bad = 0
    mixed = np.array([[-4.0, -6.5], [-7.8, -8.4], [-4.0, -5.0], [-5.0, -8.0], [-7.0, -7.7]])   # the last one lies below the old level only
    good = by_level_only(mixed) == 0.2 and unsolved(mixed) == 0.4
    bad += not good
    print('ok  ' if good else 'FAIL', 'one of five time steps solved by the level only, two not solved')
    for name, answer, runs in expected:
        got, why = verdict(runs)
        bad += got != answer
        print('ok  ' if got == answer else 'FAIL', f'{name}: {got}', '' if got == answer else why)
    sys.exit(bad)


if __name__ == '__main__':
    if sys.argv[1] == 'test':
        test()
    found = {n: (*read(cases.time_history(f'{sys.argv[1]}/{n}')), step) for n, step in cases.TIME_STEPS.items()}
    for case, (_, left, _) in found.items():
        print(f'{case}: {100 * unsolved(left):.1f} % of the time steps not solved, {100 * by_level_only(left):.1f} % solved only by lying below 10^{INNER_LEVEL:.2f}')
    answer, why = verdict(found)
    if answer == 'steady':
        answer = f'steady, which means only: nothing above the floor of {100 * FLOOR:.1f} %'
    print(answer, *why, sep='\n   ')
