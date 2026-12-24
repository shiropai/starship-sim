"""Runs cases of stage A (cases.py), each in one go; a finished case is not run again. usage: run.py WORKDIR CASE...   e.g. A0 A0b A1; A1r needs the finished A1.
Limits of ruling 61: 4 programs of one core, 8 GB, 6 hours of wall clock over all calls, low priority. A file WORKDIR/STOP ends everything.
Nicholas is told before the first run; the file WORKDIR/TOLD must hold the date and time of that.
A5 (ruling 76) needs the file WORKDIR/A5_HOURS: the hours he agreed to for A5 alone, which then replace the limit of 6 hours in all."""
import os
import shutil
import signal
import subprocess
import sys
import time

import cases

HERE = os.path.dirname(os.path.abspath(__file__))
SU2 = os.path.expanduser('~/Desktop/starship-sim/tools/su2/bin/SU2_CFD')
MAX_JOBS, MAX_MEMORY, MAX_HOURS = 4, 8.0, 6.0
PATIENCE = 5.0       # seconds between asking a solver to stop and ending it
TRIAL_STEPS = 100    # of A5b: then its total time is worked out from its speed (ruling 76)
GB_PER_ELEMENT = 1.67 / 839476   # measured 2026-12-23, first timing run
SAFETY = 1.5


def elements(mesh):
    with open(mesh) as f:
        return next(int(q.split('=')[1]) for q in f if q.startswith('NELEM'))


def memory(work, name):
    return SAFETY * GB_PER_ELEMENT * elements(f'{work}/{cases.mesh_of(name)}.su2')


def finished(folder):
    return os.path.exists(f'{folder}/done')


def start(work, name):
    """Always from the first step: a broken-off run is put aside, never continued (ruling 67)."""
    folder = f'{work}/{name}'
    if os.path.isdir(folder):
        os.rename(folder, f'{folder}_broken_off_{time.strftime("%m%d_%H%M%S")}')
    os.makedirs(folder)
    follows = cases.start_of(name)
    if follows:
        if not finished(f'{work}/{follows}'):
            sys.exit(f'{name} needs the finished solution of {follows}')
        for copy in ([f'solution_{i:05d}.dat' for i in range(cases.HISTORY)] if name in cases.TIME_STEPS else ['solution.dat']):
            shutil.copy(f'{work}/{follows}/restart.dat', f'{folder}/{copy}')
    extra = {'MESH_FILENAME': f'{os.path.abspath(work)}/{cases.mesh_of(name)}.su2', 'RESTART_SOL': 'YES' if follows else 'NO',
             'SOLUTION_FILENAME': 'solution.dat', 'RESTART_FILENAME': 'restart.dat', 'CONV_FILENAME': 'history_0'}
    if name in cases.TIME_STEPS:
        extra = {**extra, 'OUTPUT_WRT_FREQ': '100, 100', 'HISTORY_WRT_FREQ_INNER': '1'}
    with open(f'{HERE}/base.cfg') as f:
        text = cases.config(f.read(), name, cases.STEPS, extra)
    with open(f'{folder}/run.cfg', 'w') as f:
        f.write(text)
    log = open(f'{folder}/run.log', 'w')
    one_core = {**os.environ, 'OMP_NUM_THREADS': '1'}
    print(time.strftime('%H:%M:%S'), 'start', name, flush=True)
    return subprocess.Popen(['nice', '-n', '15', SU2, 'run.cfg'], cwd=folder, stdout=log, stderr=log, env=one_core)


def used_hours(work, add=0.0):
    path = f'{work}/hours'
    before = float(open(path).read()) if os.path.exists(path) else 0.0
    if add:
        with open(path, 'w') as f:
            f.write(str(before + add))
    return before + add


def time_steps_done(path):
    """Number of whole time steps in the history of a time-accurate run."""
    if not os.path.exists(path):
        return 0
    with open(path) as f:
        last = f.read().splitlines()[1:]
    numbers = [int(q.split(',')[0]) for q in last if q.count(',') > 1]
    return numbers[-1] - numbers[0] if numbers else 0


def too_slow(done, hours, planned, agreed):
    """True once the trial steps are done and the whole run would take longer than agreed."""
    return done >= TRIAL_STEPS and hours * planned / done > agreed


def agreed_hours(work):
    path = f'{work}/A5_HOURS'
    if not os.path.exists(path):
        sys.exit('A5 waits for the word of Nicholas on its hours: no file A5_HOURS (ruling 76)')
    return float(open(path).read())


def stop_all(work, running, why):
    """Ends every solver and waits until it is gone: SU2 may ignore the first signal (seen 2026-12-24)."""
    asked = time.time()
    for p in running.values():
        p.terminate()
    end = asked + PATIENCE
    for p in running.values():
        try:
            p.wait(max(end - time.time(), 0.1))
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
    used_hours(work, (time.time() - asked) / 3600)
    sys.exit(why)


def main(work, names):
    if not os.path.exists(f'{work}/TOLD'):
        sys.exit('Nicholas has not been told yet: no file TOLD')
    agreed, limit = None, MAX_HOURS
    if any(n in cases.TIME_STEPS for n in names):
        if set(names) - set(cases.TIME_STEPS):
            sys.exit('A5 runs on its own')
        agreed = agreed_hours(work)
        limit = used_hours(work) + agreed
    queue, running, failed = list(names), {}, []
    last = time.time()
    signal.signal(signal.SIGTERM, lambda *_: sys.exit('ended by a signal'))
    try:
        watch(work, queue, running, failed, agreed, limit, last)
    finally:
        left = [p for p in running.values() if p.poll() is None]
        for p in left:
            p.kill()
            p.wait()


def watch(work, queue, running, failed, agreed, limit, last):
    spent, checked = 0.0, False
    while queue or running:
        now = time.time()
        spent += (now - last) / 3600 if running else 0.0
        hours = used_hours(work, (now - last) / 3600 if running else 0.0)
        last = now
        if os.path.exists(f'{work}/STOP'):
            stop_all(work, running, 'stopped by the STOP file')
        if hours > limit:
            stop_all(work, running, f'{limit:.2f} hours used up')
        if 'A5b' in running and not checked:
            done, planned = time_steps_done(cases.time_history(f'{work}/A5b')), round(cases.TIME_SPAN / cases.TIME_STEPS['A5b'])
            if too_slow(done, spent, planned, agreed):
                stop_all(work, running, f'A5b would take {spent * planned / done:.1f} hours, agreed {agreed}')
            if done >= TRIAL_STEPS:
                checked = True
                print(f'A5b: {done} time steps in {spent:.2f} hours, {spent * planned / done:.1f} hours in all', flush=True)
        for n, p in list(running.items()):
            if p.poll() is None:
                continue
            del running[n]
            if p.returncode:
                failed.append(n)
                print(time.strftime('%H:%M:%S'), 'FAILED', n, p.returncode, flush=True)
                continue
            open(f'{work}/{n}/done', 'w').close()
            print(time.strftime('%H:%M:%S'), 'finished', n, flush=True)
        while queue and len(running) < MAX_JOBS and sum(memory(work, n) for n in [*running, queue[0]]) <= MAX_MEMORY:
            n = queue.pop(0)
            if finished(f'{work}/{n}'):
                continue
            running[n] = start(work, n)
        time.sleep(3)
    print('all done; failed:', failed or 'none', f'; {used_hours(work):.2f} hours used', flush=True)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:])
