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
check('equation 2.12 as printed is the same for a plain cylinder', near(booster.printed(stub, 2.0, 20.0)['high'], booster.body(stub, 2.0, 20.0)['high'][0], 1e-9))
check('and smaller for the skirt', booster.printed(shapes.V, 2.0, 20.0)['high'] < 0.95 * booster.body(shapes.V, 1.96, 20.0)['high'][0])

# error of a report without a statement
mirror = [{'mach': 2.0, 'angle': a, 'cn': 0.05 * a + 0.03} for a in range(-10, 31, 2)]
check('an offset of .03 is found from both sides of 180 deg', near(booster.lopsided(mirror), 0.03, 1e-6))
check('and from one side only', near(booster.lopsided([p for p in mirror if p['angle'] > 0]), 0.03, 1e-6))

# axial force
flow = {g: [{'mach': 2.0, 'angle': 0.0, 'ca': -1.6 * shapes.MODELS[g]['area_ratio']}] for g in 'VWX'}
low, main, top = booster.axial(flow)[2.0]
check('drag that goes with the area gives one value', near(low, 1.6, 1e-9) and near(main, 1.6, 1e-9))
check('forgetting the area would be 1.8 to 2.1 times as much', 1.8 < top / main < 2.1, round(top / main, 2))

# grid fin
area = booster.frame_area
check('square: 2.19 b^2 (.590 b is its mapped circle)', near(area(1.0, 1.0), 2 * math.pi * 0.590**2, 0.003), round(area(1.0, 1.0), 4))
for ratio, known in ((0.1, 2.23), (0.2, 1.98), (0.5, 1.70), (2.0, 1.36), (5.0, 1.21), (10.0, 1.14)):   # [common table of added mass, from memory; 2 decimals]
    k = (area(1.0, ratio) - ratio) / (math.pi * (ratio / 2)**2)
    check(f'rectangle of height / width {ratio:g}', near(k, known, 0.01), f'{k:.3f}, {known}')
main = shapes.BOOSTER_FINS['main']
for mach, value in ((1.2, 2.18), (1.5, 1.70), (2.0, 1.45), (2.5, 1.34)):
    check(f'frame factor at Mach {mach}', near(booster.frame_factor(main, mach), value, 0.005), round(booster.frame_factor(main, mach), 3))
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


for with_body in (True, False):
    stations, broken = booster.fin_station('G2', points('G2', 2.0, 0.9, range(1, 31), with_body), with_body)
    low, high = stations[2.0, (15.0, 30.0)]
    check(f'k comes back, upwash {with_body}', near(low, 0.9, 1e-9) and near(high, 0.9 / shapes.FINS['G2']['share'], 1e-9) and not broken)
stations, _ = booster.fin_station('G2', points('G2', 0.5, 0.9, range(1, 31)), True)
check('the stated error of G2 leaves no clear point at Mach .5 for k = .9', not stations, f'4 errors = {4 * shapes.FIN_FORCE_ERROR["G2", 0.5]:.2f}, largest force {0.9 * booster.lattice(shapes.FINS["G2"], 30.0):.2f}')
_, broken = booster.fin_station('G1', points('G1', 0.9, 3.0, range(2, 15)), True)
check('a k above the frame factor is reported', len(broken) == 13)

part = (5.0, 15.0)
table = {(m, part): (0.6 + 0.1 * i, 1.0 + 0.1 * i) for i, m in enumerate((0.8, 0.9, 1.2, 2.0, 2.5))}
check('between two stations: least and most of both', booster.fin_range(table, 1.5, 10.0) == (table[1.2, part][0], table[2.0, part][1], True))
check('a side without a station: 0 to the frame factor', booster.fin_range(table, 0.6, 10.0) == (0.0, booster.frame_factor(main, 0.6), False))
check('outside the Mach numbers and beyond 30 deg too', not booster.fin_range(table, 3.0, 10.0)[2] and not booster.fin_range(table, 1.5, 31.0)[2])
check('the dip lowers the least k between Mach .8 and 1.6 only', booster.fin_range(table, 1.1, 10.0, dip=0.5)[0] == 0.5 * 0.6 and booster.fin_range(table, 1.8, 10.0, dip=0.5)[0] == table[1.2, part][0])

print('all ok' if GOOD else 'NOT ok')
sys.exit(0 if GOOD else 1)
