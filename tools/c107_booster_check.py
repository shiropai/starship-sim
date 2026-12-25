"""Checks of c107_booster.py and c107_booster_shapes.py that need no measurement.

    python3 tools/c107_booster_check.py
"""
import math
import sys

import c107_ascent_formula as formula
import c107_booster as booster
import c107_booster_shapes as shapes

GOOD = True


def check(name, holds, detail=''):
    global GOOD
    GOOD &= bool(holds)
    print('ok ' if holds else 'BAD', name, detail)


def near(a, b, part):
    return abs(a - b) <= part * abs(b)


# body
for group, model in shapes.MODELS.items():
    check(f'{group}: the largest section is the one of the area ratio', near(model['body']['base'] / model['area'], model['area_ratio'], 0.005), round(model['area_ratio'], 3))
check('W and X are one shape', near(shapes.W['body']['plan'] / shapes.W['area'], shapes.X['body']['plan'] / shapes.X['area'], 0.005))
b = shapes.BOOSTER
check('a plain cylinder has its first term at the engine end', b['x_potential'] == 0.0 and near(b['base'], b['area'], 1e-6))
check('and its side force in the middle', near(b['x_plan'], 36.0, 1e-3))
small = math.radians(0.01)
cn, x = formula.body_loads(b, 2.0, 0.01, 3e7)['low']
check('slope at zero is 2 per radian on the section', near(cn / small, 2.0, 0.01), round(cn / small, 3))
stub = {'body': b, 'reynolds': {2.0: 3e7}}
check('equation 2.12 as printed is the same for a plain cylinder', all(near(x, y, 1e-9) for x, y in zip(booster.printed(stub, 2.0, 20.0)['high'], booster.body(stub, 2.0, 20.0)['high'])))
check('and smaller for the skirt', booster.printed(shapes.V, 1.96, 20.0)['high'][0] < 0.95 * booster.body(shapes.V, 1.96, 20.0)['high'][0])

# error of a report without a statement
mirror = [{'mach': 2.0, 'angle': a, 'cn': 0.05 * a + 0.03} for a in range(-10, 31, 2)]
check('an offset of .03 is found from both sides of 180 deg, times sqrt 2', near(booster.lopsided(mirror)[0], 0.03 * math.sqrt(2), 1e-6))
check('and from one side only', near(booster.lopsided([p for p in mirror if p['angle'] > 0])[0], 0.03, 1e-6))

# axial force
flow = {g: [{'mach': 2.0, 'angle': 0.0, 'ca': -1.6 * shapes.MODELS[g]['area_ratio']}] for g in 'WX'}
low, main, top = booster.axial(flow)[2.0]
check('drag that goes with the area gives one value', near(low, 1.6, 1e-9) and near(main, 1.6, 1e-9))
check('forgetting the area would be 1.8 to 2.1 times as much', 1.8 < top / main < 2.1, round(top / main, 2))
low, main, top = booster.axial({'V': [{'mach': 0.5, 'angle': 0.0, 'ca': -2.0}]})[0.5]
error = 0.25 / (2.5 * shapes.V['area'])
check('V at Mach .5: the stated +-.20 goes outwards at both ends', near(error, 0.20, 0.01) and near(low, (2.0 - error) / shapes.V['area_ratio'], 1e-9) and near(top, 2.0 + error, 1e-9))

# grid fin
area = booster.frame_area
check('square: 2.19 b^2 (.590 b is its mapped circle)', near(area(1.0, 1.0), 2 * math.pi * 0.590**2, 0.003), round(area(1.0, 1.0), 4))
for ratio, known in ((0.1, 2.23), (0.2, 1.98), (0.5, 1.70), (2.0, 1.36), (5.0, 1.21), (10.0, 1.14)):   # [common table of added mass, from memory; 2 decimals]
    k = (area(1.0, ratio) - ratio) / (math.pi * (ratio / 2)**2)
    check(f'rectangle of height / width {ratio:g}', near(k, known, 0.01), f'{k:.3f}, {known}')
main = shapes.BOOSTER_FINS['main']
for mach, value in ((1.2, 2.24), (1.5, 1.73), (2.0, 1.47), (2.5, 1.36)):
    check(f'frame factor at Mach {mach}', near(booster.frame_factor(main, mach), value, 0.005), round(booster.frame_factor(main, mach), 3))
for name, mach, value in (('G2', 1.2, 2.03), ('G2', 2.0, 1.39), ('G3', 2.5, 1.30)):
    check(f'{name}: frame factor at Mach {mach}', near(booster.frame_factor(shapes.FINS[name], mach), value, 0.005), round(booster.frame_factor(shapes.FINS[name], mach), 3))
slope = booster.lattice(main, 0.01, with_body=False) / small
check('slope of one fin without the body is .42 per radian', near(slope, 0.42, 0.01), round(slope, 3))
g1 = shapes.FINS['G1']
check('G1: .9 b h at full scale is the 3,030 square inches of the text', near(0.9 * g1['width'] * g1['height'] / 0.06**2, 3030.0, 0.002))
wide = {**main, 'inner': 1e6, 'outer': 1e6}
check('no upwash far from the body', near(booster.upwash(wide), 1.0, 1e-6))
check('deflection adds to the angle', near(booster.lattice(main, 0.0, 10.0), booster.lattice(main, 10.0, 0.0, with_body=False), 1e-12))


def points(group, mach, k, angles, with_body=True, deflection=0.0):
    fin = shapes.FINS[group]
    return [{'mach': mach, 'alpha': float(a), 'deflection': deflection, 'cn': k * booster.lattice(fin, a, deflection, with_body)} for a in angles]


saved, shapes.FIN_FORCE_ERROR = shapes.FIN_FORCE_ERROR, {}
for with_body in (True, False):
    cells, broken, _ = booster.fin_station('G2', points('G2', 2.0, 0.9, range(1, 31), with_body), with_body)
    low, high = cells[2.0, (15.0, 30.0)]['k']
    check(f'k comes back, upwash {with_body}', near(low, 0.9, 1e-9) and near(high, 0.9 / shapes.FINS['G2']['share'], 1e-9) and not broken)
shapes.FIN_FORCE_ERROR = saved
# worked by hand in ruling 77 from the stated error alone: k directly, 15 to 30 deg
for k, wanted in ((0.7, {0.5: (0.0, 1.77), 0.8: (0.25, 1.35), 1.2: (0.38, 1.20), 2.0: (0.42, 1.15)}), (1.0, {0.5: (0.20, 2.12), 0.8: (0.55, 1.70), 1.2: (0.68, 1.56), 2.0: (0.72, 1.47)})):
    for mach, (low, high) in wanted.items():
        found = booster.fin_station('G2', points('G2', mach, k, range(15, 31, 5)) + points('G2', mach, k, range(5, 21, 5), deflection=10.0), True)[0].get((mach, (15.0, 30.0)))
        top = booster.frame_factor(main, mach)
        got = (max(found['k'][0], 0.0), min(found['k'][1], top)) if found else (0.0, top)
        check(f'G2 at Mach {mach}, k = {k}', all(abs(x - y) < 0.06 for x, y in zip(got, (low, high))), f'{got[0]:.2f} to {got[1]:.2f}, by hand {low} to {high}')
cells, _, notes = booster.fin_station('G2', points('G2', 0.5, 0.9, range(0, 5)), True)
check('0 to 5 deg stays 0 to the frame factor and its cut ends are counted', not cells and notes[0.5, (0.0, 5.0)]['below 0'] == 4 and notes[0.5, (0.0, 5.0)]['above the frame factor'] >= 3, notes[0.5, (0.0, 5.0)])
check('the point without incidence is only listed', len(notes['at zero']) == 1)
_, broken, _ = booster.fin_station('G1', points('G1', 0.9, 3.0, range(2, 15)), True)
check('a k above the frame factor is reported', len(broken) == 13)

part = (5.0, 15.0)
cell = lambda low, high: {'k': (low, high), 'part': (low / 2, high / 2)}
table = {(m, part): cell(0.6 + 0.1 * i, 1.0 + 0.1 * i) for i, m in enumerate((0.5, 0.8, 0.9, 1.2, 2.0, 2.5))}
top = lambda mach: booster.frame_factor(main, mach)
least, most = (lambda m, at: booster.moved(table[m, part], top(at))[0]), (lambda m, at: booster.moved(table[m, part], top(at))[1])
check('between two stations: least and most of both', booster.fin_range(table, 1.5, 10.0) == (min(least(1.2, 1.5), least(2.0, 1.5)), min(top(1.5), max(most(1.2, 1.5), most(2.0, 1.5))), True))
missing = {key: v for key, v in table.items() if key[0] != 0.5}
check('a side without a station: 0 to the frame factor', booster.fin_range(missing, 0.6, 10.0) == (0.0, top(0.6), False))
check('outside the Mach numbers and beyond 30 deg too', not booster.fin_range(table, 3.0, 10.0)[2] and not booster.fin_range(table, 1.5, 31.0)[2])
low, plain_low = booster.fin_range(table, 1.1, 10.0, dip=0.5)[0], booster.fin_range(table, 1.1, 10.0)[0]
check('the dip lowers the least k between Mach .8 and 1.6 only', low <= 0.5 * plain_low + 1e-12 and booster.fin_range(table, 1.8, 10.0, dip=0.5) == booster.fin_range(table, 1.8, 10.0))

print('all ok' if GOOD else 'NOT ok')
sys.exit(0 if GOOD else 1)
