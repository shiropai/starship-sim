"""Checks of the stage A tools on made-up data; nothing is solved. Exits 1 on a failure."""
import subprocess
import sys
import tempfile
import time

import numpy as np

import cases
import far_boundary
import judge
import judge_a5
import mesh
import run

BAD = []


def check(name, good):
    print('ok ' if good else 'BAD', name)
    if not good:
        BAD.append(name)


steps = np.arange(4000)
check('a clean drop of 5 orders passes', judge.converged(-1.7 - np.minimum(steps / 500, 5.0))[0])
check('a stall after 2.4 orders fails', not judge.converged(-1.7 - np.minimum(steps / 500, 2.4))[0])
check('a residual that comes back up fails', not judge.converged(-1.7 - np.minimum(steps / 500, 5.0) + np.maximum(steps - 3500, 0) / 400)[0])
check('nan fails', not judge.converged(np.where(steps > 3000, np.nan, -5.0))[0])
check('back to A0 and still at -6.7 counts as converged', judge.converged(np.full(2000, -6.7), start=-1.7)[0])
check('back to A0 and up to a stall at -4.1 does not', not judge.converged(np.minimum(-6.7 + np.arange(2000) / 300, -4.1), start=-1.7)[0])
square = np.array([[3.0, 0, 0], [3, 1, 0], [3, 1, 1], [3, 0, 1]])
faces = np.array([[0, 1, 2], [0, 2, 3]])
fast = np.array([[2.0, 0, 0]] * 4)
area, mach, _ = judge.normal_mach(square, fast, np.ones(4), faces)
check('outlet at Mach 2, area 1', abs(area.sum() - 1) < 1e-12 and np.allclose(mach, 2))
_, mach, _ = judge.normal_mach(square, np.array([[2.0, 0, 0], [0.4, 0, 3], [2, 0, 0], [2, 0, 0]]), np.ones(4), faces)
check('one slow corner marks its face only', abs(mach[0] - 0.4) < 1e-12 and abs(mach[1] - 2) < 1e-12)
_, mach, _ = judge.normal_mach(square, np.array([[-0.2, 0, 0]] * 4), np.ones(4), faces)
check('flow back in counts as slow', np.all(mach < 0))
falling = -1.7 - steps / 800
check('still falling at 5 orders', judge.state(falling) == 'falls on')
check('3.4 orders and level is no convergence', judge.state(-1.7 - np.minimum(steps / 500, 3.4)) == 'reached, but stalled')
check('level after 6.5 orders is far enough down', judge.state(-1.7 - np.minimum(steps / 500, 6.5)) == 'falls on')
check('2.4 orders is a stall', judge.state(-1.7 - np.minimum(steps / 500, 2.4)) == 'stalled')
a0 = -1.7 - np.minimum(steps / 500, 3.2)
check('0.8 orders more than A0 is no cause', not judge.is_cause(-1.7 - np.minimum(steps / 500, 4.0), a0))
check('1.5 orders more than A0 is one', judge.is_cause(-1.7 - np.minimum(steps / 500, 4.7), a0))
check('2.9 orders is no cause whatever A0 did', not judge.is_cause(-1.7 - np.minimum(steps / 500, 2.9), -1.7 - np.minimum(steps / 500, 1.0)))
check('back within half an order', judge.back_at(np.full(2000, -5.3), a0) and not judge.back_at(np.full(2000, -5.6), a0))
base = 'MUSCL_FLOW= YES\nSLOPE_LIMITER_FLOW= VENKATAKRISHNAN_WANG\n'
check('A1 replaces its line', 'MUSCL_FLOW= NO' in cases.config(base, 'A1', 500, {}) and 'MUSCL_FLOW= YES' not in cases.config(base, 'A1', 500, {}))
check('A1r goes back to the settings of A0', 'MUSCL_FLOW= YES' in cases.config(base, 'A1r', 500, {}))
check('second meshes', cases.mesh_of('A3s2') == 'cut_s2' and cases.mesh_of('A0s2') == 'near_s2' and cases.mesh_of('A1') == 'near')
check('time steps halve', cases.settings('A5a', 0)['TIME_ITER'] == '502' and cases.settings('A5b', 0)['TIME_ITER'] == '1002' and cases.start_of('A5b') == 'C0w')
check('A5: the wide mesh', cases.mesh_of('A5a') == 'wide' and cases.mesh_of('A5b') == 'wide')
check('A5: a time step at -7.7 without the drop is not solved, at -8.4 it is', judge_a5.unsolved(np.array([[-7.0, -7.7]])) == 1.0 and judge_a5.unsolved(np.array([[-7.8, -8.4]])) == 0.0)
check('A5: 100 of 1000 steps in .5 h are too slow for 4.5 h, in .4 h not', run.too_slow(100, 0.5, 1000, 4.5) and not run.too_slow(100, 0.4, 1000, 4.5))
check('A5: nothing is said before 100 steps', not run.too_slow(99, 3.0, 1000, 4.5))
check('A5: the history file has the name SU2 gives it', cases.time_history('A5b') == 'A5b/history_0_00002.csv')
DEAF = "import signal, time; signal.signal(signal.SIGTERM, signal.SIG_IGN); print('up', flush=True); time.sleep(60)"
deaf = {i: subprocess.Popen([sys.executable, '-c', DEAF], stdout=subprocess.PIPE) for i in range(2)}
for p in deaf.values():
    p.stdout.readline()
run.PATIENCE, said, began = 1.0, None, time.time()
with tempfile.TemporaryDirectory() as work:
    try:
        run.stop_all(work, deaf, 'enough')
    except SystemExit as e:
        said = str(e)
    counted = run.used_hours(work) * 3600
check('stop: two programs that ignore the first signal are ended, and the time is counted', said == 'enough' and all(p.poll() is not None for p in deaf.values()) and 1.0 <= counted <= time.time() - began)
of_c0, first = -1.7 - np.minimum(steps / 500, 2.9), -1.7
check('C: 4 orders pass', judge.passes(-5.7 - 0 * steps, first, of_c0, first))
check('C: 3.4 orders are not 1 more than 2.9', not judge.passes(-5.1 - 0 * steps, first, of_c0, first))
check('C: 2.95 orders fail even beside a worse C0', not judge.passes(-4.65 - 0 * steps, first, -3.2 - 0 * steps, first))
check('C: one bad step in the last 500 fails', not judge.passes(np.where(steps == 3900, -4.0, -6.0), first, of_c0, first))
check('C: nan fails', not judge.passes(np.where(steps > 3000, np.nan, -6.0), first, of_c0, first))
check('C: starts', cases.start_of('C1') == 'C0' and cases.start_of('C3') == 'A1' and cases.start_of('C4s2') == 'A1s2' and cases.start_of('A1r') == 'A1' and cases.start_of('A1f') is None)
check('C: meshes', cases.mesh_of('C3f') == 'fine' and cases.mesh_of('C3s2') == 'near_s2' and cases.mesh_of('C3') == 'near')
text = cases.config(base + 'CFL_ADAPT= YES\nCFL_NUMBER= 2.0\n', 'C5f', 4000, {})
check('C: second order, CFL number fixed at 2', 'MUSCL_FLOW= YES' in text and 'CFL_ADAPT= NO' in text and 'CFL_ADAPT= YES' not in text and 'VAN_ALBADA_EDGE' in text)
check('wide: names', cases.bare('C3w') == 'C3' and cases.mesh_of('C3w') == 'wide' and cases.mesh_of('C4ws2') == 'wide_s2' and cases.mesh_of('A1wf') == 'wide_fine')
check('wide: starts', cases.start_of('C0w') == 'A1w' and cases.start_of('C3ws2') == 'A1ws2' and cases.start_of('A1w') is None)
check('wide: C0w at 3.1 and level is no cause', not judge.of_domain(-4.8 - 0 * steps, first))
check('wide: C0w at 5 and falling is', judge.of_domain(-1.7 - steps / 800, first))
check('wide: C0w at 6.5 and level is', judge.of_domain(-8.2 - 0 * steps, first))
check('wide: C0w falling but only 2.9 down is not', not judge.of_domain(-1.7 - steps * 2.9 / 3500, first))
free = {'Mach': np.array([6.0, 6.05, 6.07, 6.0]), 'Pressure': np.array([1000.0, 1009.0, 1000.0, 985.0])}
check('far boundary: 0.9 % is unchanged, 1.2 and 1.5 % are changed', far_boundary.changed(free).tolist() == [False, False, True, True])
check('wide: the side moves in the box and in both outlets', mesh.geometry(3, side=7.5).count('7.5') == 3)
sys.exit(1 if BAD else 0)
