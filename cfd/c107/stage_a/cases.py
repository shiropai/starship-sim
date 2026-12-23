"""The cases of stage A: mesh, and the lines that differ from base.cfg. A name ending in r starts from the converged solution of the
case without r and goes on with the settings of A0; a name ending in s2 uses the second mesh."""
STEPS = 4000   # in one go: a restart sets the CFL number back and the residual jumps (ruling 67)
SPEED = 6.0 * (1.4 * 287.058 * 60.0) ** 0.5   # free stream [m/s]
DIAMETER = 1.0
TIME_SPAN = 50.0       # [D/V], ruling 61
INNER = 40             # inner iterations of each time step, fixed

CHANGE = {
    'A0': {}, 'A0b': {}, 'A3': {}, 'A4': {},
    'A1': {'MUSCL_FLOW': 'NO'},
    'A2': {'SLOPE_LIMITER_FLOW': 'VAN_ALBADA_EDGE'},
    'A2n': {'SLOPE_LIMITER_FLOW': 'NONE'},      # aside: may simply blow up, which is no answer
    'A8a': {'CFL_NUMBER': '5.0', 'CFL_ADAPT': 'NO'}, 'A8b': {'CFL_NUMBER': '2.0', 'CFL_ADAPT': 'NO'},   # ruling 67
    'A7': {'LINEAR_SOLVER_ERROR': '1E-3', 'LINEAR_SOLVER_ITER': '20'},
}
MESH = {'A0b': 'far', 'A3': 'cut', 'A4': 'fine'}
TIME_STEPS = {'A5a': 0.1, 'A5b': 0.05}          # [D/V]


def mesh_of(name):
    second = name.endswith('s2')
    return MESH.get(name.removesuffix('s2'), 'near') + ('_s2' if second else '')


def settings(name, step_count):
    """Lines that replace those of base.cfg for `name`."""
    if name in TIME_STEPS:
        count = round(TIME_SPAN / TIME_STEPS[name])
        return {'TIME_DOMAIN': 'YES', 'TIME_MARCHING': 'DUAL_TIME_STEPPING-2ND_ORDER', 'TIME_ITER': str(count), 'INNER_ITER': str(INNER),
                'TIME_STEP': f'{TIME_STEPS[name] * DIAMETER / SPEED:.8e}', 'MAX_TIME': f'{TIME_SPAN * DIAMETER / SPEED * 1.01:.8e}'}
    if name.endswith('r') or name.endswith('s2'):
        return {'ITER': str(step_count)}
    return {**CHANGE[name], 'ITER': str(step_count)}


def config(base, name, step_count, extra):
    lines = {**settings(name, step_count), **extra}
    kept = [q for q in base.splitlines() if q.split('=')[0].strip() not in lines]
    return '\n'.join(kept + [f'{k}= {v}' for k, v in lines.items()]) + '\n'
