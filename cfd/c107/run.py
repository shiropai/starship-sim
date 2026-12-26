"""Runs the Euler states of set F one after another, resumable. Nothing here reads the wind-tunnel data.
usage: run.py WORKDIR STATE...   STATE = <m10|p10|...><c|m|f>@<alpha>, e.g. p10c@30.17; add +2400 for that many steps instead of 1,200
(continues the same state) +hllc for the HLLC flux instead of AUSM, or +cfl for the one rerun with a
lower CFL limit, 5 instead of 20 (plan section 5); the last two get a folder of their own.
Each state advances in chunks of 600 steps to TOTAL steps; a file WORKDIR/STOP ends everything within seconds, the next call continues
from the last restart file (written every 100 steps)."""
import os, subprocess, sys, time
SU2 = os.path.expanduser('~/Desktop/starship-sim/tools/su2/bin/SU2_CFD')
HERE = os.path.dirname(os.path.abspath(__file__))
CHUNK, TOTAL = 600, 1200
MEMORY = {'c': 1.5, 'm': 3.0, 'f': 6.6}  # GB
MAX_JOBS, MAX_MEMORY = 4, 14.0
work = sys.argv[1]
total = {n.removesuffix('+2400'): 2400 if n.endswith('+2400') else TOTAL for n in sys.argv[2:]}
names = list(total)


def parts(name):
    folder = os.path.join(work, name)
    os.makedirs(folder, exist_ok=True)
    done = [i for i in range(total[name] // CHUNK) if os.path.exists(f'{folder}/done_{i}')]
    return folder, len(done)


def start(name):
    folder, k = parts(name)
    mesh, alpha = name.removesuffix('+hllc').removesuffix('+cfl').split('@')
    resume = os.path.exists(f'{folder}/restart.dat')
    if resume:
        os.replace(f'{folder}/restart.dat', f'{folder}/solution.dat')
    text = open(f'{HERE}/euler.cfg').read()
    if name.endswith('+hllc'):
        text = text.replace('CONV_NUM_METHOD_FLOW= AUSM', 'CONV_NUM_METHOD_FLOW= HLLC')
    if name.endswith('+cfl'):
        text = text.replace('( 0.5, 1.1, 0.5, 20.0 )', '( 0.5, 1.1, 0.5, 5.0 )')
    text += '\n'.join([
        f'AOA= {alpha}', f'ITER= {CHUNK}', f'RESTART_SOL= {"YES" if os.path.exists(f"{folder}/solution.dat") else "NO"}',
        'SOLUTION_FILENAME= solution.dat', 'RESTART_FILENAME= restart.dat', 'SURFACE_FILENAME= surface',
        f'CONV_FILENAME= history_{k}_{int(time.time())}', f'MESH_FILENAME= {os.path.abspath(work)}/{mesh}.su2', ''])
    open(f'{folder}/run.cfg', 'w').write(text)
    log = open(f'{folder}/run.log', 'a')
    print(time.strftime('%H:%M:%S'), 'start', name, 'chunk', k, 'resumed' if resume else '', flush=True)
    return subprocess.Popen([SU2, 'run.cfg'], cwd=folder, stdout=log, stderr=log), k


queue = [n for n in names if parts(n)[1] < total[n] // CHUNK]
running = {}
while queue or running:
    if os.path.exists(f'{work}/STOP'):
        for p, _ in running.values():
            p.terminate()
        sys.exit('stopped by the STOP file')
    for n, (p, k) in list(running.items()):
        if p.poll() is None:
            continue
        del running[n]
        if p.returncode:
            print(time.strftime('%H:%M:%S'), 'FAILED', n, p.returncode, flush=True)
            continue
        open(f'{work}/{n}/done_{k}', 'w').close()
        print(time.strftime('%H:%M:%S'), 'chunk done', n, k, flush=True)
        if parts(n)[1] < total[n] // CHUNK:
            queue.insert(0, n)
    used = sum(MEMORY[n.split('@')[0][-1]] for n in running)
    while queue and len(running) < MAX_JOBS and used + MEMORY[queue[0].split('@')[0][-1]] <= MAX_MEMORY:
        n = queue.pop(0)
        running[n] = start(n)
        used += MEMORY[n.split('@')[0][-1]]
    time.sleep(3)
print('all done', flush=True)
