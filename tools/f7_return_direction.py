"""Direction of the thrust in the return burn of Flight 7, from the speed and height shown in the official webcast (C135 part 1, section 9;
rules in docs/findings/C135_flight7_direction_method.md, written before the video was read).

    python -I tools/f7_return_direction.py --rehearsal                 made-up flights with a known direction
    python -I tools/f7_return_direction.py read VIDEO CLOCK0 RAW.json  numbers of every frame (CLOCK0: clock reading of frame 0 in s)
    python -I tools/f7_return_direction.py engines VIDEO CLOCK0 OUT.json   burning engines between the return burn and the landing burn
    python -I tools/f7_return_direction.py judge RAW.json OUT.json     the direction, or "cannot be read"

Pitch: angle of the thrust above the horizontal that points back to the launch site. The video stays outside the repository.
"""
import json
import math
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

FPS = 30000 / 1001
BURN = (165.28, 208.33)         # s: 3 -> 12 and 12 -> 3 engines (data/reports/f7_engine_events.json)
ALL_LIT = 152.0                 # s: a moment with all 33 engines lit, for the places of the icons
NEAR, JUMP = 10, 0.5            # ticks on either side, and s, that show a jump of the broadcast
MARGIN = 1.2                    # s: the icons fade that long; left out at both ends
PARTS = {'whole': (0.0, 1.0), 'first half': (0.0, 0.5), 'second half': (0.5, 1.0)}
SPEED_EVERY = 0.5               # s: the shown speeds are averaged over that long
STEP = 0.05                     # s of the integration
ROUNDS, SETTLED = 30, 1e-6      # of the fit; change of the sum of squares at which it ends
WORST = 3.0                     # deg: 1 sigma above which a point is not used (ruling 113)
LEAST_CROSSINGS = 6             # changes of the shown height in a part
HELD = 5                        # frames a height has to be shown on both sides of a change
OUTLIER = 20.0                  # km/h from the median of 15 frames: a misread speed
ROUNDED = 1 / math.sqrt(12)     # sigma of a number shown in whole units
GM, RADIUS = 3.986004418e14, 6.3781370e6
CROPS = {'speed': (110, 40, 360, 910), 'altitude': (110, 40, 360, 945)}     # as tools/webcast_telemetry.py


def digits(path):
    out = subprocess.run(['tesseract', str(path), '-', '--psm', '7', '-c', 'tessedit_char_whitelist=0123456789'], capture_output=True, text=True).stdout.strip()
    return int(out) if out.isdigit() else None


def clock(events, video, clock0, frames):
    """(mission time of every frame, how far the ticks lie from it, places where the broadcast jumps). Correction made after the first reading: this
    section leaves out a second near T+355 s, so one straight line (f7_engine_events.clock_fit) is wrong. The video itself runs evenly: between two
    jumps mission time - video time is constant, the median of the ticks there."""
    _, ticks = events.clock_ticks(video)
    shown = clock0 + 1 + np.r_[0, np.cumsum(np.rint(np.diff(ticks)))]
    ahead, after = shown - ticks, []
    for i in range(NEAR, len(ticks) - NEAR):
        if abs(np.median(ahead[i:i + NEAR]) - np.median(ahead[i - NEAR:i])) > JUMP and (not after or i - after[-1] > NEAR):
            after.append(i)
    # the jump lies where the step between neighbouring ticks is largest
    cuts = [max(range(max(1, i - NEAR), min(len(ticks), i + NEAR)), key=lambda j: abs(ahead[j] - ahead[j - 1])) for i in after]
    seconds, left, times = np.arange(frames) / FPS, [], np.zeros(frames)
    for a, b in zip([0, *cuts], [*cuts, len(ticks)]):
        offset = float(np.median(ahead[a:b]))
        left += list(ahead[a:b] - offset)
        times[seconds >= (ticks[a] if a else 0.0)] = offset
    return times + seconds, {'ticks': len(ticks), 'rms_s': float(np.std(left)), 'most_s': float(np.max(np.abs(left))), 'jumps_at_s': [float(shown[c]) for c in cuts]}


def read(video, clock0):
    """Speed [km/h] and height [km] of every frame, on the mission clock."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import f7_engine_events as events
    with tempfile.TemporaryDirectory() as tmp:
        for name, (w, h, x, y) in CROPS.items():
            (Path(tmp) / name).mkdir()
            subprocess.run(['ffmpeg', '-v', 'error', '-i', video, '-vf', f'crop={w}:{h}:{x}:{y},scale={3 * w}:{3 * h},format=gray,negate', f'{tmp}/{name}/%06d.png'], check=True)
        frames = sorted((Path(tmp) / 'speed').glob('*.png'))
        with ThreadPoolExecutor(8) as pool:
            found = {name: list(pool.map(digits, [Path(tmp) / name / f.name for f in frames])) for name in CROPS}
    times, fit = clock(events, video, clock0, len(frames))
    return {'video': Path(video).name, 'clock': fit, 'columns': 'T s, speed km/h, height km', 'rows': [[round(float(t), 4), v, h] for t, v, h in zip(times, found['speed'], found['altitude'])]}


def engines(video, clock0):
    """Lit booster icons from the video: the changes f7_engine_events finds, and every stretch of a second or more with any icon lit."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import f7_engine_events as events
    stack = events.frames(video, 20, 900, 180, 170)
    times, fit = clock(events, video, clock0, len(stack))
    # all 33 burn until T+155.14 s
    dots = events.centres(stack[int(np.searchsorted(times, ALL_LIT))])
    counts = events.lit_counts(stack, dots)
    burning, i = [], 0
    while i < len(counts):
        j = i
        while j < len(counts) and counts[j] > 0:
            j += 1
        if (j - i) / FPS >= 1.0:
            burning.append({'from_s': times[i], 'to_s': times[j - 1], 'most_lit': int(counts[i:j].max())})
        i = max(j, i + 1)
    return {'video': Path(video).name, 'clock': fit, 'dots': len(dots), 'changes': events.transitions(counts, lambda t: float(np.interp(t * FPS, np.arange(len(times)), times))), 'any lit for a second or more': burning}


def speeds(rows):
    """[(T, m/s)] without misread numbers."""
    known = [(t, v) for t, v, _ in rows if v is not None]
    out = []
    for i, (t, v) in enumerate(known):
        near = [x for _, x in known[max(0, i - 7):i + 8]]
        if abs(v - float(np.median(near))) <= OUTLIER:
            out.append((t, v / 3.6))
    return np.array(out)


def crossings(rows):
    """[(T, km)] at which the shown height changes by one, held HELD frames before and after. A constant offset (rounded or cut off) does not matter."""
    known = [(t, h) for t, _, h in rows if h is not None]
    out = []
    for i in range(HELD, len(known) - HELD + 1):
        before, after = {h for _, h in known[i - HELD:i]}, {h for _, h in known[i:i + HELD]}
        if len(before) == len(after) == 1:
            a, b = before.pop(), after.pop()
            if abs(b - a) == 1:
                out.append(((known[i - 1][0] + known[i][0]) / 2, float(max(a, b))))
    return np.array(out).reshape(-1, 2)


def fly(x, times, turning=False):
    """Height [m] and speed [m/s] at the times, from (height, climb, speed away from the launch site, thrust / mass, its change per s, pitch deg[, deg/s])
    at the first one. Round Earth, no air, the thrust in one vertical plane; the pitch is kept in the horizontal of the start."""
    h, climb, flat, push, more, pitch = x[:6]
    rate = x[6] if turning else 0.0
    start = times[0]

    def change(t, s):
        r = RADIUS + s[0]
        a, p = math.radians(pitch + rate * (t - start)) + s[3], push + more * (t - start)
        return np.array([s[1], p * math.sin(a) - GM / r**2 + s[2]**2 / r, -p * math.cos(a) - s[2] * s[1] / r, -s[2] / r])
    s, t, out = np.array([h, climb, flat, 0.0]), start, [(h, math.hypot(climb, flat))]
    for end in times[1:]:
        n = max(1, math.ceil((end - t) / STEP))
        d = (end - t) / n
        for _ in range(n):
            a = change(t, s)
            b = change(t + d / 2, s + a * d / 2)
            c = change(t + d / 2, s + b * d / 2)
            s, t = s + (a + 2 * b + 2 * c + change(t + d, s + c * d)) * d / 6, t + d
        out.append((s[0], math.hypot(s[1], s[2])))
    return np.array(out)


def averaged(v):
    """[(T, m/s)] averaged over SPEED_EVERY."""
    bins = np.floor((v[:, 0] - v[0, 0]) / SPEED_EVERY)
    return np.array([v[bins == b].mean(axis=0) for b in np.unique(bins)])


def fit(v, h, turning=False):
    """(numbers of `fly`, their covariance, residuals of height and speed) by least squares, or the reason why there is none."""
    if len(h) < LEAST_CROSSINGS or len(v) < 10:
        return 'too few numbers'
    times = np.unique(np.concatenate([v[:, 0], h[:, 0]]))
    at_v, at_h = np.searchsorted(times, v[:, 0]), np.searchsorted(times, h[:, 0])
    # the start: straight lines through the first numbers, thrust level
    climb = (h[2, 1] - h[0, 1]) * 1000 / (h[2, 0] - h[0, 0])
    if v[0, 1] <= abs(climb):
        climb = 0.8 * v[0, 1]
    x = np.array([h[0, 1] * 1000 - climb * (h[0, 0] - times[0]), climb, math.sqrt(v[0, 1]**2 - climb**2), 20.0, 0.0, 0.0] + [0.0] * turning)
    steps = np.array([10.0, 0.1, 0.1, 0.01, 1e-3, 0.05] + [1e-3] * turning)
    # the errors of the two readings: at least what rounding and the frame rate leave, else what the fit leaves
    errors = np.array([abs(climb) * 0.5 / FPS, ROUNDED / 3.6])

    def left(x, errors):
        got = fly(x, times, turning)
        return np.concatenate([(got[at_h, 0] - h[:, 1] * 1000) / errors[0], (got[at_v, 1] - v[:, 1]) / errors[1]])
    for _ in range(3):
        now, damping = left(x, errors), 1e-3
        for _ in range(ROUNDS):
            slope = np.array([(left(x + np.eye(len(x))[i] * steps[i], errors) - left(x - np.eye(len(x))[i] * steps[i], errors)) / (2 * steps[i]) for i in range(len(x))]).T
            normal, before = slope.T @ slope, now @ now
            better = False
            for _ in range(12):
                trial = x - np.linalg.solve(normal + damping * np.diag(np.diag(normal)), slope.T @ now)
                new = left(trial, errors)
                if new @ new <= now @ now:
                    x, now, damping, better = trial, new, damping / 10, True
                    break
                damping *= 10
            if not better or before - now @ now <= SETTLED * before:
                break
        else:
            return 'the fit did not settle'
        parts = now[:len(h)] * errors[0], now[len(h):] * errors[1]
        rms = np.array([math.sqrt(p @ p / max(len(p) - len(x) / 2, 1)) for p in parts])
        found = np.maximum(errors, rms)
        if np.allclose(found, errors, rtol=0.02):
            break
        errors = found
    return x, np.linalg.inv(normal), rms


def judge(rows):
    inside = [r for r in rows if BURN[0] + MARGIN <= r[0] <= BURN[1] - MARGIN]
    v, h = speeds(inside), crossings(inside)
    if len(v) == 0 or len(h) == 0:
        return {'answer': '讀不出來', 'why': 'no numbers', 'parts': {}}
    v, (start, end), parts = averaged(v), (BURN[0] + MARGIN, BURN[1] - MARGIN), {}
    for name, (a, b) in PARTS.items():
        low, high = start + a * (end - start), start + b * (end - start)
        here = [s[(s[:, 0] >= low) & (s[:, 0] <= high)] for s in (v, h)]
        found = fit(*here)
        if isinstance(found, str):
            parts[name] = {'used': False, 'why': found}
            continue
        x, cov, rms = found
        sigma = math.sqrt(cov[5, 5])
        parts[name] = {'from_s': low, 'to_s': high, 'pitch_deg': x[5], 'sigma_deg': sigma, 'used': sigma <= WORST, 'crossings': len(here[1]),
                       'thrust_over_mass_mps2': x[3], 'climb_and_flat_speed_mps': [x[1], x[2]], 'left_height_m': rms[0], 'left_speed_mps': rms[1]}
    whole = parts['whole']
    if not whole['used']:
        return {'answer': '讀不出來', 'why': whole.get('why', f'1 sigma above {WORST} deg'), 'parts': parts}
    out = {'answer': 'read', 'pitch_deg': whole['pitch_deg'], 'sigma_deg': whole['sigma_deg'], 'parts': parts}
    turning = fit(v, h, turning=True)
    if not isinstance(turning, str):
        out['turning_deg_per_s'] = [turning[0][6], math.sqrt(turning[1][6, 6])]
    halves = [parts[n] for n in ('first half', 'second half')]
    if all(p['used'] for p in halves):
        apart = halves[1]['pitch_deg'] - halves[0]['pitch_deg']
        out['halves_apart_deg'] = [apart, math.hypot(*(p['sigma_deg'] for p in halves))]
    seen = [out[k] for k in ('turning_deg_per_s', 'halves_apart_deg') if k in out]
    out['one_direction'] = '不能確定' if not seen else 'no: the direction changes' if any(abs(a) > 3 * s for a, s in seen) else 'nothing speaks against it'
    return out


def made_up(pitch, rate=0.0, noise=0.0, seed=0, thrust=22.0, late=0.0, every=0.0, jitter=0.0):
    """Rows of a flight over a round Earth without air: 12 engines push at `pitch` deg, turning by `rate` deg/s."""
    random = np.random.default_rng(seed)
    # hand-picked start of the size of C112's, not a number of Flight 7
    r, angle, climb, flat, rows = RADIUS + 65e3, 0.0, 850.0, 1050.0, []
    dt, t, shown_at, last = 1 / FPS, BURN[0], -math.inf, None
    while t < BURN[1]:
        speed, height = math.hypot(climb, flat), r - RADIUS
        if t - shown_at >= every:      # the overlay may be renewed less often than the picture
            shown_at, last = t, [round(speed * 3.6 + noise * random.normal()), int((height - climb * (late + jitter * random.normal())) // 1000)]
        rows.append([t, *last])
        a = math.radians(pitch + rate * (t - BURN[0]))
        push = thrust * (1 + 0.006 * (t - BURN[0]))
        climb, flat = climb + dt * (push * math.sin(a) - GM / r**2 + flat**2 / r), flat + dt * (-push * math.cos(a) - flat * climb / r)
        r, t = r + dt * climb, t + dt
    return rows


def rehearsal():
    ok = True
    for name, wanted, given in (
            ('level', 0.0, {}), ('5 deg up', 5.0, {}), ('20 deg up', 20.0, {}), ('10 deg down', -10.0, {}), ('noise of 1 km/h', 5.0, {'noise': 1.0}), ('stronger', 5.0, {'thrust': 32.0}),
            ('renewed 5 times a second', 5.0, {'every': 0.2}), ('renewed once a second', 5.0, {'every': 1.0}), ('height shown 0.2 s late', 5.0, {'late': 0.2})):
        found = judge(made_up(wanted, **given))
        good = found['answer'] == 'read' and abs(found['pitch_deg'] - wanted) <= WORST
        ok &= good
        whole = found['parts']['whole']
        print('ok ' if good else 'NOT', name, {k: round(whole[k], 2) for k in ('pitch_deg', 'sigma_deg', 'left_height_m', 'left_speed_mps') if k in whole}, found.get('one_direction'))
    turned = judge(made_up(0.0, rate=0.3))
    good = turned.get('one_direction', '').startswith('no') and abs(turned['turning_deg_per_s'][0] - 0.3) < 0.1
    print('ok ' if good else 'NOT', 'a turning thrust is seen to turn', turned.get('turning_deg_per_s'))
    noisy = judge(made_up(5.0, every=1.0, jitter=3.0))
    bad = noisy['answer'] == '讀不出來'
    print('ok ' if bad else 'NOT', 'heights three seconds wrong:', noisy['answer'], noisy.get('why'), noisy['parts']['whole'].get('sigma_deg'))
    empty = judge([[t, None, None] for t, _, _ in made_up(5.0)])['answer'] == '讀不出來'
    print('ok ' if empty else 'NOT', 'no numbers')
    return ok and good and bad and empty


def main():
    if sys.argv[1] == '--rehearsal':
        raise SystemExit(not rehearsal())
    if sys.argv[1] in ('read', 'engines'):
        json.dump({'read': read, 'engines': engines}[sys.argv[1]](sys.argv[2], float(sys.argv[3])), open(sys.argv[4], 'x'))
        return
    found = {'label': 'read from the webcast overlay; one vertical plane assumed; not validated', **judge(json.load(open(sys.argv[2]))['rows'])}
    Path(sys.argv[3]).write_text(json.dumps(found, ensure_ascii=False, indent=1) + '\n')
    print({k: v for k, v in found.items() if k != 'parts'})


if __name__ == '__main__':
    main()
