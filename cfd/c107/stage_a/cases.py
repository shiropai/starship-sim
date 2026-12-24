"""The cases of stage A: mesh, and the lines that differ from base.cfg. A name ending in r starts from the converged solution of the
case without r and goes on with the settings of A0; a name ending in s2 uses the second mesh.
C0 to C5 (ruling 69) are second order with the CFL number fixed at 2 and start from a finished solution (START); the endings s2 and f are the
second and the fine mesh, where the first-order case of the same mesh is run first. A w before those endings is the domain with the
outer side moved out (ruling 74): C3w, C3ws2, C3wf."""
STEPS = 4000   # in one go: a restart sets the CFL number back and the residual jumps (ruling 67)
SPEED = 6.0 * (1.4 * 287.058 * 60.0) ** 0.5   # free stream [m/s]
DIAMETER = 1.0
TIME_SPAN = 50.0       # [D/V], ruling 61
INNER = 80             # most inner iterations of one time step; it ends earlier once the residual is 2 orders down (ruling 72)
HISTORY = 2            # time steps a second-order start needs: both are the solution of C0w

CHANGE = {
    'A0': {}, 'A0b': {}, 'A3': {}, 'A4': {},
    'A1': {'MUSCL_FLOW': 'NO'},
    'A2': {'SLOPE_LIMITER_FLOW': 'VAN_ALBADA_EDGE'},
    'A2n': {'SLOPE_LIMITER_FLOW': 'NONE'},      # aside: may simply blow up, which is no answer
    'A8a': {'CFL_NUMBER': '5.0', 'CFL_ADAPT': 'NO'}, 'A8b': {'CFL_NUMBER': '2.0', 'CFL_ADAPT': 'NO'},   # ruling 67
    'A7': {'LINEAR_SOLVER_ERROR': '1E-3', 'LINEAR_SOLVER_ITER': '20'},
}
C_BASE = {'CFL_NUMBER': '2.0', 'CFL_ADAPT': 'NO'}
CANDIDATES = ('C3', 'C4', 'C5')                # in this order the first one that passes is taken, never by its coefficients
C_CHANGE = {
    'C0': {}, 'C1': {'LIMITER_ITER': '0'},     # C1: the limiter stays as it is after the first step
    'C2': {'SLOPE_LIMITER_FLOW': 'NONE'}, 'C3': {'SLOPE_LIMITER_FLOW': 'NISHIKAWA_R3'},
    'C4': {'NUM_METHOD_GRAD': 'GREEN_GAUSS'}, 'C5': {'SLOPE_LIMITER_FLOW': 'VAN_ALBADA_EDGE'},
}
START = {'C1': 'C0', 'A5a': 'C0w', 'A5b': 'C0w', **{c + e: 'A1' + e for c in ('C0', 'C2', 'C3', 'C4', 'C5') for e in ('', 's2', 'f', 'w', 'ws2', 'wf')}}
MESH = {'A0b': 'far', 'A3': 'cut', 'A4': 'fine', 'A5a': 'wide', 'A5b': 'wide'}   # A5: ruling 76
TIME_STEPS = {'A5a': 0.1, 'A5b': 0.05}          # [D/V]


def bare(name):
    """The case without the ending of its mesh."""
    return name.removesuffix('s2').removesuffix('f').removesuffix('w')


def start_of(name):
    """The finished case this one starts from, or None for the uniform stream."""
    return name[:-1] if name.endswith('r') else START.get(name)


def mesh_of(name):
    ending = name.removeprefix(bare(name))
    if ending.startswith('w'):
        return {'w': 'wide', 'ws2': 'wide_s2', 'wf': 'wide_fine'}[ending]
    if name.endswith('f'):
        return 'fine'
    second = name.endswith('s2')
    return MESH.get(name.removesuffix('s2'), 'near') + ('_s2' if second else '')


def settings(name, step_count):
    """Lines that replace those of base.cfg for `name`."""
    if name in TIME_STEPS:
        count = round(TIME_SPAN / TIME_STEPS[name])
        return {**C_BASE, 'TIME_DOMAIN': 'YES', 'TIME_MARCHING': 'DUAL_TIME_STEPPING-2ND_ORDER', 'TIME_ITER': str(count + HISTORY), 'RESTART_ITER': str(HISTORY), 'INNER_ITER': str(INNER),
                'CONV_FIELD': 'REL_RMS_DENSITY', 'CONV_RESIDUAL_MINVAL': '-2',
                'TIME_STEP': f'{TIME_STEPS[name] * DIAMETER / SPEED:.8e}', 'MAX_TIME': f'{TIME_SPAN * DIAMETER / SPEED * 1.1:.8e}'}
    if name.endswith('r'):
        return {'ITER': str(step_count)}
    change = {**C_BASE, **C_CHANGE[bare(name)]} if bare(name) in C_CHANGE else CHANGE[bare(name)]
    return {**change, 'ITER': str(step_count)}


def config(base, name, step_count, extra):
    lines = {**settings(name, step_count), **extra}
    kept = [q for q in base.splitlines() if q.split('=')[0].strip() not in lines]
    return '\n'.join(kept + [f'{k}= {v}' for k, v in lines.items()]) + '\n'


def time_history(folder):
    """History file of a time-accurate run: SU2 adds the number of the first time step to the name."""
    return f'{folder}/history_0_{HISTORY:05d}.csv'
