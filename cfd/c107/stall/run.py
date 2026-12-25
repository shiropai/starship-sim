"""The last check of why the second-order Euler runs stall (ruling 79). usage: run.py WORKDIR STAGE_A_WORKDIR
Builds (build.sh), then D0 and D0p (and D0c if they are equal only at first, ruling 82), D1 with D2, D2r; judge.py is asked after D0 and at the end. Needs the file WORKDIR/AGREED with the words and the
time of Nicholas's agreement. A file WORKDIR/STOP ends everything. MAX_HOURS counts building and solving over all calls; nothing is run twice."""
import os
import shutil
import signal
import subprocess
import sys
import time

import judge

HERE = os.path.dirname(os.path.abspath(__file__))
MAX_HOURS, PATIENCE = 1.5, 5.0
CASES = {   # program, environment, steps, starts from (stage A case or a case here)
    'D0': ('SU2_CFD_plain', {}, 200, 'A1w'), 'D0p': ('SU2_CFD_c107', {}, 200, 'A1w'),
    'D0c': ('SU2_CFD_c107', {}, 2000, 'C0w'), 'D1': ('SU2_CFD_c107', {'C107_HOLD': '41'}, 2000, 'C0w'), 'D2': ('SU2_CFD_c107', {'C107_STAY': '1'}, 4000, 'C0w'),
    'D2r': ('SU2_CFD_c107', {}, 2000, 'D2')}
ROUNDS = (('D1', 'D2'), ('D2r',))       # at most two programs of one core


def config(text, steps):
    """The settings of C0w with another number of steps."""
    lines = ['ITER= ' + str(steps) if q.split('=')[0].strip() == 'ITER' else q for q in text.splitlines()]
    assert sum(q.startswith('ITER=') for q in lines) == 1
    return '\n'.join(lines) + '\n'


def start(work, stage_a, name):
    program, change, steps, follows = CASES[name]
    folder = f'{work}/{name}'
    if os.path.isdir(folder):
        os.rename(folder, f'{folder}_broken_off_{time.strftime("%m%d_%H%M%S")}')
    os.makedirs(folder)
    source = work if follows in CASES else stage_a
    if not os.path.exists(f'{source}/{follows}/done'):
        sys.exit(f'{name} needs the finished solution of {follows}')
    shutil.copy(f'{source}/{follows}/restart.dat', f'{folder}/solution.dat')
    with open(f'{stage_a}/C0w/run.cfg') as f:
        text = config(f.read(), steps)
    with open(f'{folder}/run.cfg', 'w') as f:
        f.write(text)
    clean = {k: v for k, v in os.environ.items() if not k.startswith('C107_')}
    print(time.strftime('%H:%M:%S'), 'start', name, flush=True)
    with open(f'{folder}/run.log', 'w') as log:
        return subprocess.Popen(['nice', '-n', '15', f'{work}/{program}', 'run.cfg'], cwd=folder, stdout=log, stderr=log, env={**clean, **change, 'OMP_NUM_THREADS': '1'})


def used_hours(work, add=0.0):
    path = f'{work}/hours'
    before = float(open(path).read()) if os.path.exists(path) else 0.0
    if add:
        with open(path, 'w') as f:
            f.write(str(before + add))
    return before + add


def end(running):
    if not running:
        return
    for p in running.values():
        if p.poll() is None:
            os.killpg(p.pid, signal.SIGTERM) if p.args[0] == 'zsh' else p.terminate()
    time.sleep(PATIENCE)
    for p in running.values():
        if p.poll() is None:
            os.killpg(p.pid, signal.SIGKILL) if p.args[0] == 'zsh' else p.kill()
            p.wait()


def watch(work, running):
    """Waits for the programs; stops all of them at the STOP file, at the limit of hours or when one of them fails."""
    last = time.time()
    try:
        while any(p.poll() is None for p in running.values()):
            time.sleep(1)
            now = time.time()
            hours, last = used_hours(work, (now - last) / 3600), now
            if os.path.exists(f'{work}/STOP'):
                sys.exit('stopped by the STOP file')
            if hours > MAX_HOURS:
                sys.exit(f'{MAX_HOURS} hours used up: not confirmed, the line is closed (ruling 79)')
        failed = [n for n, p in running.items() if p.returncode]
        if failed:
            sys.exit(f'failed: {failed}')
    finally:
        if any(p.poll() is None for p in running.values()):
            end(running)


def together(work, stage_a, names):
    left = [n for n in names if not os.path.exists(f'{work}/{n}/done')]
    running = {}
    try:
        for n in left:
            running[n] = start(work, stage_a, n)
        watch(work, running)
    finally:
        end({n: p for n, p in running.items() if p.poll() is None})
    for n in left:
        open(f'{work}/{n}/done', 'w').close()


def main(work, stage_a):
    if not os.path.exists(f'{work}/AGREED'):
        sys.exit('waits for the agreement of Nicholas: no file AGREED')
    signal.signal(signal.SIGTERM, lambda *_: sys.exit('ended by a signal'))
    with open(f'{work}/build.log', 'a') as log:
        watch(work, {'build': subprocess.Popen(['zsh', f'{HERE}/build.sh', work], stdout=log, stderr=log, start_new_session=True)})
    together(work, stage_a, ('D0', 'D0p'))
    verdict = judge.same_program(work, stage_a)
    if verdict == 'different':
        sys.exit('D0 differs from the original program within 20 steps: stop and look at the build (rulings 79, 82)')
    if verdict == 'same at first':
        together(work, stage_a, ('D0c',))
        if not judge.control(work, stage_a):
            sys.exit('the control D0c does not stall as C0w did: stop (ruling 82)')
    for names in ROUNDS:
        together(work, stage_a, names)
    judge.report(work, stage_a)
    print(f'{used_hours(work):.2f} hours used', flush=True)


if __name__ == '__main__':
    main(os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]))
