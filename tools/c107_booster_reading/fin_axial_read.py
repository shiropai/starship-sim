"""Axial force of grid fins, read for C107 part 2c section 16 (rulings 84, 86). No ratio is formed here.

    python3 fin_axial_read.py PAGE11.svg PAGE12.svg     (pdftocairo -svg of PDF pages 11 and 12 of NTRS 20110013520)

G1: figures 18, 19 and 20 are drawn as vectors: first reading the corners of the curve, second the middle of each symbol; the axes from their
own end ticks. Only the unswept fins, + orientation, abort motors off. G3 (second hand, DERA in ARL-TR-2318, PDF p. 25 and 28): the values of
table 1 where it prints them, else figures 12 and 15 at 400 dpi, first by eye, then the middle of the ring found by the program below.
"""
import json
import re
import sys
from pathlib import Path

import numpy as np

TARGET = Path(__file__).resolve().parents[2] / 'data/reference/c107/booster/fin_axial_points.json'
RED, GREEN = '100%, 0%, 0%', '0%, 100%, 0%'
# figure: page, colour, (y at 0, y at the top, value at the top), (x at both ends, value at both ends), y offset of its frame on the page
FIGURES = {'18': (0, RED, (90.497688, 399.372165, 0.35), (65.042207, 626.161978, 0.5, 2.5), '678.87'),
           '19': (1, RED, (104.993522, 413.62698, 0.30), (63.595968, 634.676136, -15.0, 15.0), '295.92'),
           '20': (1, GREEN, (104.389314, 413.631852, 0.30), (63.595968, 634.676136, -15.0, 15.0), '535.27')}
# G3, by eye on a 400 dpi crop: angle: (body alone, with four grid fins); None: printed in table 1
BY_EYE = {2: (0.1906, 0.4695), 4: (0.1916, 0.4754), 6: (0.1922, 0.4833), 8: (0.1928, 0.4882), 12: (0.1930, None), 14: (None, 0.4782)}
TABLE_1 = {0: (0.1895, 0.4677), 10: (0.1928, 0.4859), 12: (None, 0.4807), 14: (0.1936, None)}
SYMBOL_G3 = 0.0026                  # half the diameter of the ring: 7 px of 2610 px per unit


def numbers(path):
    return np.array([[float(v) for v in pair] for pair in re.findall(r'[ML] (-?[\d.]+) (-?[\d.]+)', path)])


def figure(text, colour, y, x, offset):
    curves, symbols = [], []
    for attributes in re.findall(r'<path ([^>]*)/>', text):
        colours = re.findall(r'(?:fill|stroke)="rgb\(([^)]*)\)"', attributes)
        if not colours or set(colours) != {colour} or offset not in attributes:
            continue
        points = numbers(re.search(r'(?<![a-z-])d="([^"]*)"', attributes).group(1))
        if len(colours) == 2:
            symbols.append(points[:4])
        elif len(points) > 8:
            curves.append(points)
    value = lambda p: (p - y[0]) / (y[1] - y[0]) * y[2]
    across = lambda p: x[2] + (p - x[0]) / (x[1] - x[0]) * (x[3] - x[2])
    # the closed symbols belong to the motors-off curve: take the curve they lie on
    middle = np.array([(s.min(0) + s.max(0)) / 2 for s in symbols])
    curve = min((c for c in curves if len(c) == len(middle)), key=lambda c: np.abs(c - middle).max())
    return [{'at': round(float(across(a[0])), 3), 'first': round(float(value(a[1])), 5), 'second': round(float(value(b[1])), 5)} for a, b in zip(curve, middle)], \
        round(float(np.mean([np.ptp(s[:, 1]) for s in symbols]) / 2 * y[2] / (y[1] - y[0])), 5)


def main(pages):
    texts = [Path(p).read_text() for p in pages]
    g1 = {}
    for name, (page, colour, y, x, offset) in FIGURES.items():
        points, radius = figure(texts[page], colour, y, x, offset)
        g1[name] = {'points': points, 'symbol_radius': radius}
    g3 = []
    for angle in sorted({*BY_EYE, *TABLE_1}):
        pair = [TABLE_1.get(angle, (None, None))[i] or BY_EYE.get(angle, (None, None))[i] for i in (0, 1)]
        g3.append({'alpha': angle, 'body': pair[0], 'with_fins': pair[1], 'printed': [TABLE_1.get(angle, (None, None))[i] is not None for i in (0, 1)]})
    TARGET.write_text(json.dumps({'note': __doc__.split('\n')[0], 'G1': g1, 'G3': {'mach': 2.5, 'symbol_radius': SYMBOL_G3, 'points': g3}}, indent=1) + '\n')


if __name__ == '__main__':
    main(sys.argv[1:])
