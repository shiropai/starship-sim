"""Frozen-limiter segment (ruling 55, addition 6): LIMITER_ITER= 0 computes the limiter once from the restart and keeps it.
One uninterrupted segment of up to 1,200 steps per state, CFL limit 5; an interrupted one starts again from its start file.
usage: freeze.py WORKDIR SOURCE>TARGET...   e.g. 'm10c@30.17+cfl>m10c@30.17+frz1200'. WORKDIR/STOP ends everything."""
import os, shutil, subprocess, sys, time
SU2 = os.path.expanduser('~/Desktop/starship-sim/tools/su2/bin/SU2_CFD')
HERE = os.path.dirname(os.path.abspath(__file__))
STEPS, MEMORY, MAX_JOBS, MAX_MEMORY = 1200, {'c': 1.5, 'm': 3.0, 'f': 6.6}, 4, 14.0
work = os.path.abspath(sys.argv[1])
queue = [a.split('>') for a in sys.argv[2:]]
size = lambda target: MEMORY[target.split('@')[0][-1]]


def start(source, target):
    folder = f'{work}/{target}'
    os.makedirs(folder, exist_ok=True)
    if not os.path.exists(f'{folder}/solution.dat'):
        shutil.copy(f'{work}/{source}/restart.dat', f'{folder}/solution.dat')  # SU2 only reads it; an interrupted segment starts here again
    for f in os.listdir(folder):
        if f.startswith('history_'):
            os.rename(f'{folder}/{f}', f'{folder}/interrupted_{f}')
    mesh, alpha = target.split('+')[0].split('@')
    text = open(f'{HERE}/euler.cfg').read().replace('( 0.5, 1.1, 0.5, 20.0 )', '( 0.5, 1.1, 0.5, 5.0 )')
    text += '\n'.join(['LIMITER_ITER= 0', f'AOA= {alpha}', f'ITER= {STEPS}', 'RESTART_SOL= YES', 'SOLUTION_FILENAME= solution.dat',
                       'RESTART_FILENAME= restart.dat', 'SURFACE_FILENAME= surface', f'CONV_FILENAME= history_0_{int(time.time())}',
                       f'MESH_FILENAME= {work}/{mesh}.su2', ''])
    open(f'{folder}/run.cfg', 'w').write(text)
    log = open(f'{folder}/run.log', 'w')
    print(time.strftime('%H:%M:%S'), 'start', target, 'from', source, flush=True)
    return subprocess.Popen([SU2, 'run.cfg'], cwd=folder, stdout=log, stderr=log)


queue = [q for q in queue if not os.path.exists(f'{work}/{q[1]}/done')]
running = {}
while queue or running:
    if os.path.exists(f'{work}/STOP'):
        for p in running.values():
            p.terminate()
        sys.exit('stopped by the STOP file')
    for t, p in list(running.items()):
        if p.poll() is not None:
            del running[t]
            if p.returncode == 0:
                open(f'{work}/{t}/done', 'w').close()
            print(time.strftime('%H:%M:%S'), 'done' if p.returncode == 0 else f'FAILED {p.returncode}', t, flush=True)
    while queue and len(running) < MAX_JOBS and sum(map(size, running)) + size(queue[0][1]) <= MAX_MEMORY:
        s, t = queue.pop(0)
        running[t] = start(s, t)
    time.sleep(3)
print('all done', flush=True)
