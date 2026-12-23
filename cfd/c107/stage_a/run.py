"""Runs cases of stage A (cases.py), each in one go; a finished case is not run again. usage: run.py WORKDIR CASE...   e.g. A0 A0b A1; A1r needs the finished A1.
Limits of ruling 61: 4 programs of one core, 8 GB, 6 hours of wall clock over all calls, low priority. A file WORKDIR/STOP ends everything.
Nicholas is told before the first run; the file WORKDIR/TOLD must hold the date and time of that."""
import os
import shutil
import subprocess
import sys
import time

import cases

HERE = os.path.dirname(os.path.abspath(__file__))
SU2 = os.path.expanduser('~/Desktop/starship-sim/tools/su2/bin/SU2_CFD')
MAX_JOBS, MAX_MEMORY, MAX_HOURS = 4, 8.0, 6.0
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


def stop_all(running, why):
    for p in running.values():
        p.terminate()
    sys.exit(why)


def main(work, names):
    if not os.path.exists(f'{work}/TOLD'):
        sys.exit('Nicholas has not been told yet: no file TOLD')
    if any(n in cases.TIME_STEPS for n in names):
        sys.exit('A5 waits for the approval of its rules and for the word of Nicholas (ruling 72)')
    queue, running, failed = list(names), {}, []
    last = time.time()
    while queue or running:
        now = time.time()
        hours = used_hours(work, (now - last) / 3600 if running else 0.0)
        last = now
        if os.path.exists(f'{work}/STOP'):
            stop_all(running, 'stopped by the STOP file')
        if hours > MAX_HOURS:
            stop_all(running, f'{MAX_HOURS} hours used up')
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
