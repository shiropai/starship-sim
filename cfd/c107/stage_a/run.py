"""Runs cases of stage A (cases.py), resumable. usage: run.py WORKDIR CASE...   e.g. A0 A0b A1; A1r needs the finished A1.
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


def chunks_done(folder):
    return len([q for q in os.listdir(folder) if q.startswith('done_')])


def total_chunks(name):
    return 1 if name in cases.TIME_STEPS else cases.STEPS // cases.CHUNK


def start(work, name):
    folder = f'{work}/{name}'
    os.makedirs(folder, exist_ok=True)
    k = chunks_done(folder)
    first_solution = f'{work}/{name[:-1]}/restart.dat' if name.endswith('r') and k == 0 else f'{folder}/restart.dat'
    if name.endswith('r') and k == 0 and not os.path.exists(first_solution):
        sys.exit(f'{name} needs the finished solution of {name[:-1]}')
    resume = os.path.exists(first_solution) and name not in cases.TIME_STEPS
    if resume:
        shutil.copy(first_solution, f'{folder}/solution.dat')
    extra = {'MESH_FILENAME': f'{os.path.abspath(work)}/{cases.mesh_of(name)}.su2', 'RESTART_SOL': 'YES' if resume else 'NO',
             'SOLUTION_FILENAME': 'solution.dat', 'RESTART_FILENAME': 'restart.dat', 'CONV_FILENAME': f'history_{k}'}
    if name in cases.TIME_STEPS:
        extra = {**extra, 'OUTPUT_WRT_FREQ': '100, 100', 'HISTORY_WRT_FREQ_INNER': '1'}
    with open(f'{HERE}/base.cfg') as f:
        text = cases.config(f.read(), name, cases.CHUNK, extra)
    with open(f'{folder}/run.cfg', 'w') as f:
        f.write(text)
    log = open(f'{folder}/run.log', 'a')
    one_core = {**os.environ, 'OMP_NUM_THREADS': '1'}
    print(time.strftime('%H:%M:%S'), 'start', name, 'part', k, flush=True)
    return subprocess.Popen(['nice', '-n', '15', SU2, 'run.cfg'], cwd=folder, stdout=log, stderr=log, env=one_core), k


def used_hours(work, add=0.0):
    path = f'{work}/hours'
    before = float(open(path).read()) if os.path.exists(path) else 0.0
    if add:
        with open(path, 'w') as f:
            f.write(str(before + add))
    return before + add


def stop_all(running, why):
    for p, _ in running.values():
        p.terminate()
    sys.exit(why)


def main(work, names):
    if not os.path.exists(f'{work}/TOLD'):
        sys.exit('Nicholas has not been told yet: no file TOLD')
    if any(n in cases.TIME_STEPS for n in names):
        sys.exit('A5 needs its verdict written down and committed first (ruling 62)')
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
        for n, (p, k) in list(running.items()):
            if p.poll() is None:
                continue
            del running[n]
            if p.returncode:
                failed.append(n)
                print(time.strftime('%H:%M:%S'), 'FAILED', n, p.returncode, flush=True)
                continue
            open(f'{work}/{n}/done_{k}', 'w').close()
            if k + 1 < total_chunks(n):
                queue.insert(0, n)
        while queue and len(running) < MAX_JOBS and sum(memory(work, n) for n in [*running, queue[0]]) <= MAX_MEMORY:
            n = queue.pop(0)
            if os.path.isdir(f'{work}/{n}') and chunks_done(f'{work}/{n}') >= total_chunks(n):
                continue
            running[n] = start(work, n)
        time.sleep(3)
    print('all done; failed:', failed or 'none', f'; {used_hours(work):.2f} hours used', flush=True)


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2:])
