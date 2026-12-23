"""Checks the transcribed tables of C107 set J (NASA CR-134423) against the relations between their own columns.

CN, CLM and XCP/L must agree to the printed digits. CL and CD were entered in the source with three digits and do not
follow CN and CA exactly, so they only guard against reading errors larger than LIFT_DRAG_SLACK.

Usage: python3 tools/c107_check_shuttle_140ab.py   (exits 1 if a row does not fit)
"""
import math
import os
import sys

PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/shuttle_140ab_tables.txt')
MOMENT_LENGTH_OVER_BODY, FORWARD_CG = 474.8 / 1290.3, 0.65
LIFT_DRAG_SLACK = 0.002  # plus half a digit of CN, which has two decimals from 1.0 upwards


def read_tables(path=PATH):
    """List of (dataset, run, pdf page, elevon, body flap, RN/L, rows); a row is mach, alpha, time, CN, CLM, XCP/L, CL, CD, CA."""
    runs = []
    with open(path) as lines:
        for line in lines:
            if line.startswith('#') or not line.strip():
                continue
            fields = line.split()
            if fields[0] == 'R':
                runs.append((fields[1], int(fields[2]), int(fields[3]), *map(float, fields[4:7]), []))
            else:
                runs[-1][-1].append(tuple(map(float, fields)))
    return runs


def misfit(row):
    """Largest residual of the three relations, each divided by what the printed digits allow."""
    _, alpha, _, cn, clm, xcp, cl, cd, ca = row
    c, s = math.cos(math.radians(alpha)), math.sin(math.radians(alpha))
    cn_half_digit = 0.005 if cn >= 1.0 else 0.0005
    clm_half_digit = 5e-5 if abs(clm) >= 0.01 else 5e-6
    lift = abs(cn * c - ca * s - cl) / (LIFT_DRAG_SLACK + cn_half_digit * c)
    drag = abs(cn * s + ca * c - cd) / (LIFT_DRAG_SLACK + cn_half_digit * s)
    arm = MOMENT_LENGTH_OVER_BODY / cn
    allowed = 1e-5 + arm * (clm_half_digit + abs(clm) * cn_half_digit / cn)
    return max(lift, drag, abs(FORWARD_CG - clm * arm - xcp) / allowed)


if __name__ == '__main__':
    checked = [(run[0], run[1], row, misfit(row)) for run in read_tables() for row in run[-1]]
    bad = [item for item in checked if item[3] > 1.0]
    print(f'{len(checked)} rows, {len(bad)} do not fit')
    for dataset, run, row, value in bad:
        print(dataset, run, row, round(value, 2))
    sys.exit(1 if bad else 0)
