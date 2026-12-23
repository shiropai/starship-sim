"""Checks the transcribed tables of C107 set I (NASA CR-128798) against the relations between their own columns.

Usage: python3 tools/c107_check_shuttle_2a.py   (exits 1 if a row does not fit)
"""
import math
import os
import sys

PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/shuttle_2a_tables.txt')
MOMENT_LENGTH_OVER_BODY, FORWARD_CG = 474.81 / 1328.3, 0.66
DIGIT = 1e-5  # five decimals are printed, cut off rather than rounded (the mean pressure centre residual is about -DIGIT)


def read_tables(path=PATH):
    """List of (run, pdf page, mach, elevon, body flap, rows); a row is alpha, CN, CA, CLM, XCP/L, CL, CD."""
    runs = []
    with open(path) as lines:
        for line in lines:
            if line.startswith('#') or not line.strip():
                continue
            fields = line.split()
            if fields[0] == 'R':
                runs.append((fields[1], int(fields[2]), *map(float, fields[3:6]), []))
            else:
                runs[-1][-1].append(tuple(map(float, fields)))
    return runs


def read_reynolds(path=PATH):
    """RN/L printed for each run, millions per foot."""
    with open(path) as lines:
        return {f[1]: float(f[6]) for f in map(str.split, lines) if f and f[0] == 'R'}


def misfit(row):
    """Largest residual of the three relations, each divided by what one unit in the last printed digits allows."""
    alpha, cn, ca, clm, xcp, cl, cd = row
    c, s = math.cos(math.radians(alpha)), math.sin(math.radians(alpha))
    angle = math.radians(0.001)
    lift = abs(cn * c - ca * s - cl) / (DIGIT * (1 + abs(c) + abs(s)) + angle * abs(cd))
    drag = abs(cn * s + ca * c - cd) / (DIGIT * (1 + abs(c) + abs(s)) + angle * abs(cl))
    # Two cut-offs for XCP/L: the printed value and the forward centre of gravity (876.68 in of 1328.3 in) inside it.
    lever = abs(xcp - FORWARD_CG)
    moment = abs((xcp - FORWARD_CG) * cn + clm * MOMENT_LENGTH_OVER_BODY) / (DIGIT * (2 * abs(cn) + lever + MOMENT_LENGTH_OVER_BODY))
    return max(lift, drag, moment)


if __name__ == '__main__':
    checked = [(run[0], row, misfit(row)) for run in read_tables() for row in run[-1]]
    bad = [item for item in checked if item[2] > 1.0]
    print(f'{len(checked)} rows, {len(bad)} do not fit')
    for run, row, value in bad:
        print(run, row, round(value, 2))
    sys.exit(1 if bad else 0)
