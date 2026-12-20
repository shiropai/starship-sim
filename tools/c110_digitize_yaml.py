"""Write the D-45 digitized SP-106 figures as YAML (data/reference/slosh/).

Usage:
  python -I tools/c110_digitize_fig222.py <sp106.pdf> > fig222.json
  python -I tools/c110_digitize_fig42.py  <sp106.pdf> > fig42.json
  python -I tools/c110_digitize_yaml.py fig222.json fig42.json data/reference/slosh

Writes sp106_fig2_22.yaml and sp106_fig4_2.yaml. Reads sp106_table4_1.yaml
(hand transcription) from the same directory to list, for the record, the
Fig. 4.2 markers and Miles-curve points that fall outside the comparison
tolerances fixed before the comparison was run (see the files' comments);
tests/lint/slosh_reference.test.ts recomputes those lists from the data.
Needs pyyaml (tools/requirements.txt) only to read the table.
"""
import hashlib
import json
import math
import os
import sys

import yaml

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = ['c110_digitize_common.py', 'c110_digitize_fig222.py', 'c110_digitize_fig42.py', 'c110_digitize_yaml.py']
SOURCE = """source:
  id: SP106_1966
  title: "The Dynamic Behavior of Liquids in Moving Containers, with Applications to Space Vehicle Technology"
  publisher: "NASA, Scientific and Technical Information Division (prepared by Southwest Research Institute, contract NASr-94(07))"
  editor: "H. Norman Abramson"
  report: "NASA SP-106"
  date: "1966"
  ntrs_id: "19670006555"
  url: https://ntrs.nasa.gov/api/citations/19670006555/downloads/19670006555.pdf
  read_date: "2026-12-14"
"""
RULE = ('per axis: calibration max abs residual + max(2 px, |fit A - fit B|) / (px per unit); '
        'for triangles the gamma term adds size/4 px, the distance between the centroid (the value) '
        'and the middle of the bounding box. A bound, not a standard deviation.')


def sha(path):
    return hashlib.sha256(open(path, 'rb').read()).hexdigest()


def capture(pdf_page, render, axes, fits):
    lines = ['capture:',
             '  pdf_sha256: ac8a780f9faf95b89f5a36a2e657b0e6f0b3554ad1b9b2a897ca5b6132c9bd88',
             '  pdf_bytes: 40830259',
             f'  pdf_page: {pdf_page}',
             f'  render: "{render}"',
             f'  axes: "{axes}"',
             f'  fits: "{fits}"',
             f'  uncertainty_rule: "{RULE}"',
             '  original_figure_committed: false',
             '  scripts:']
    lines += [f'    - {{ path: tools/{s}, sha256: {sha(os.path.join(HERE, s))} }}' for s in SCRIPTS]
    return '\n'.join(lines) + '\n'


def flow(xs):
    return '[' + ', '.join(xs) + ']'


def f(x, n):
    return f'{x:.{n}f}'


def cal_block(points, resid, scale, names):
    out = ['calibration:',
           f'  max_abs_residual: {{ {names[0]}: {f(resid[0], 5)}, {names[1]}: {f(resid[1], 6)} }}',
           f'  px_per_unit: {{ {names[0]}: {f(scale[0], 2)}, {names[1]}: {f(scale[1], 2)} }}',
           f'  columns: [label, {names[0]}, {names[1]}, col_px, row_px]',
           '  points:']
    for p in points:
        out.append('    - ' + flow([str(p[0]), repr(p[1]), repr(p[2]), f(p[3], 2), f(p[4], 2)]))
    return '\n'.join(out) + '\n'


def fig222(d):
    resid = (d['calibration_max_abs_residual']['h_over_a'], d['calibration_max_abs_residual']['lambda1'])
    scale = (d['px_per_unit']['h_over_a'], d['px_per_unit']['lambda1'])
    pts = [['grid', p[0], p[1], p[2], p[3]] for p in d['calibration_points']]
    rows = []
    for r in d['dots']:
        rows.append('  - ' + flow([r['id'], f(r['h_over_a'], 4), f(r['lambda1'], 4), f(r['u_h_over_a'], 4), f(r['u_lambda1'], 4),
                                   flow([f(v, 2) for v in r['fit_a_px']]), flow([f(v, 2) for v in r['fit_b_px']]), str(r['radius_px'])]))
    head = """# NASA SP-106 (1966), Fig. 2.22 (book p. 47, PDF page 54): "Experimentally
# determined natural frequency of a fluid in a circular cylindrical tank with
# a spherical bottom (ref. 2.43)". y: lambda_1 = omega_1 sqrt(a/g) (a tank
# radius), 1.00..1.50; x: h/a, liquid depth measured from the lowest point of
# the bottom over a, 0..1.8. The inset draws a hemispherical bottom of radius
# a. Text p. 47: "Figure 2.22 shows experimentally determined values of liquid
# natural frequency versus liquid depth in a cylindrical tank with a spherical
# bottom (ref. 2.43)." 12 filled dots joined by a faired line; the dots are
# digitized, the line is not.
# D-45 (C110). Digitized 2026-12-14 by Duet with the scripts listed below;
# regenerate with the commands in tools/c110_digitize_yaml.py. The page image
# is not committed.
"""
    body = SOURCE + """figure:
  number: "2.22"
  caption: "Experimentally determined natural frequency of a fluid in a circular cylindrical tank with a spherical bottom (ref. 2.43)"
  book_page: 47
  pdf_page: 54
  axes: { x: { name: h_over_a, min: 0.0, max: 1.8 }, y: { name: lambda1, min: 1.0, max: 1.5 } }
  original_reference:
    citation: "G. N. Mikishev and N. Ya. Dorozhkin, An Experimental Investigation of Free Oscillations of a Liquid in Containers (in Russian), Izv. Akad. Nauk SSSR, Otd. Tekh. Nauk, Mekh. i Mashinostr., No. 4, pp. 48-53, July/Aug. 1961; English translation by D. Kana, Southwest Research Institute, 30 June 1963 (SP-106 ref. 2.43, p. 67)"
    status: primary_cited_not_yet_read
  liquid_and_size: "not stated in SP-106 (in ref. 2.43, not read)"
"""
    cap = capture(54, 'pdftoppm -r 600 -f 54 -l 54 -gray (5121 x 6612 px)',
                  'tools/c110_digitize_fig222.py: the 10 vertical grid lines (h/a 0..1.8, frame included) and 3 horizontal ones (lambda 1.00, 1.25, 1.50), each a straight line through its dark-run centres; their 30 intersections fit the affine map (least squares)',
                  'filled dots found where a 19 x 19 px box is >= 97 % dark; fit B: filled-disc template (radius 19..23 px) maximizing dark inside minus dark in a ring outside; fit A: centroid of the dark pixels within the fitted radius + 1 px. The value is fit B.')
    return head + body + cap + cal_block(pts, resid, scale, ('h_over_a', 'lambda1')) + \
        'columns: [id, h_over_a, lambda1, u_h_over_a, u_lambda1, fit_a_px, fit_b_px, radius_px]\nrows:\n' + '\n'.join(rows) + '\n'


def half_unit(s):
    dec = len(s.split('.')[1]) if '.' in s else 0
    return 0.5 * 10 ** -dec


TABLE_ROW = {  # marker id -> (method, index in table 4.1 list); nearest z/R and order on the page
    'R253a': ('ring_force', 2), 'R253b': ('ring_force', 1), 'R253c': ('ring_force', 0),
    'D253a': ('drive_force', 2), 'D253b': ('drive_force', 1), 'D253c': ('drive_force', 0),
    'W253a': ('wave_amplitude_response', 1), 'W253b': ('wave_amplitude_response', 0),
    'R505a': ('ring_force', 4), 'R505b': ('ring_force', 3), 'R505c': ('ring_force', 2), 'R505d': ('ring_force', 1), 'R505e': ('ring_force', 0),
    'D505a': ('drive_force', 4), 'D505b': ('drive_force', 3), 'D505c': ('drive_force', 2), 'D505d': ('drive_force', 1), 'D505e': ('drive_force', 0),
    'W505a': ('wave_amplitude_response', 1), 'W505b': ('wave_amplitude_response', 0),
}


def fig42(d, table):
    cal = d['calibration']
    resid, scale = cal['max_residual'], cal['px_per_unit']
    rows, outside = [], []
    for m in d['markers']:
        method, idx = TABLE_ROW[m['id']]
        tz, tg = table['groups'][f"{m['ds_over_R']:.3f}"][method][idx]
        z, g = round(m['z_over_R'], 4), round(m['gamma'], 5)
        uz, ug = round(m['u_z_over_R'], 4), round(m['u_gamma'], 5)
        if abs(z - float(tz)) > uz + half_unit(tz) or abs(g - float(tg)) > ug + half_unit(tg):
            outside.append(m['id'])
        rows.append('  - ' + flow([m['id'], m['kind'], f(m['ds_over_R'], 3), method, str(idx), f(z, 4), f(g, 5), f(uz, 4), f(ug, 5),
                                   flow([f(v, 2) for v in m['fit_a_px']]), flow([f(v, 2) for v in m['fit_b_px']]), str(m['size_px'])]))
    crows, cout = [], []
    for c in d['curves']:
        for p in c['points']:
            z, g, ug = round(p['z_over_R'], 4), round(p['gamma'], 5), round(p['u_gamma'], 5)
            pid = f"{c['id']}@{p['col_px']}"
            if abs(g - c['printed_coefficient'] * math.sqrt(z)) > ug:
                cout.append(pid)
            crows.append('  - ' + flow([c['id'], f(c['printed_coefficient'], 3), f(c['printed_ds_over_R'], 3), str(p['col_px']),
                                        f(p['row_a_px'], 2), f(p['row_b_px'], 2), f(z, 4), f(g, 5), f(ug, 5)]))
    head = """# NASA SP-106 (1966), Fig. 4.2 (book p. 109, PDF page 115): "Damping ratios
# for an annular ring in a cylindrical tank as obtained by various methods
# (ref. 4.6)". y: damping ratio gamma, 0..0.07; x: wave-amplitude ratio z/R,
# 0..0.25. Ring position (h - ds)/R = 2.11, ring area (0.235)(pi R^2), test
# liquid water (legend). Markers: anchor-force decay (circle), wave-amplitude
# decay (diamond), wave-amplitude response (half circle), ring force (square),
# drive force (triangle). Curves: Miles, gamma = 0.10 sqrt(z/R) with ds/R =
# 0.253; gamma = 0.080 sqrt(z/R), labelled ds/R = 0.253; gamma = 0.032
# sqrt(z/R) with ds/R = 0.505. Table 4.1 (p. 108, sp106_table4_1.yaml) prints
# the plotted data.
# Digitized: the 20 markers at z/R >= 0.10 (clear of each other and of the
# curves) and the three curves at fixed z/R away from labels and arrows. The
# cluster at z/R < 0.06 overlaps and is not digitized: Table 4.1 prints it.
# D-45 (C110). Digitized 2026-12-14 by Duet with the scripts listed below;
# regenerate with the commands in tools/c110_digitize_yaml.py. The page image
# is not committed.
#
# Comparisons fixed before they were run (working notes, 2026-12-14):
#  markers vs Table 4.1: |digitized - printed| <= u + half a unit of the
#    printed last digit, on both axes;
#  curves vs the printed label: |traced gamma - c sqrt(traced z/R)| <= u_gamma.
# Outcome, recorded below and recomputed by the test: {nm} of {tm} markers and
# {nc} of {tc} curve points fall outside. See `findings`.
""".format(nm=len(outside), tm=len(rows), nc=len(cout), tc=len(crows))
    body = SOURCE + """figure:
  number: "4.2"
  caption: "Damping ratios for an annular ring in a cylindrical tank as obtained by various methods (ref. 4.6)"
  book_page: 109
  pdf_page: 115
  axes: { x: { name: z_over_R, min: 0.0, max: 0.25 }, y: { name: gamma, min: 0.0, max: 0.07 } }
  conditions: "(h - ds)/R = 2.11; ring area 0.235 pi R^2; water (legend); R = 15.1 cm (Table 4.1 heading)"
  original_reference:
    citation: "J. P. O'Neill, Final Report on an Experimental Investigation of Sloshing, STL/TR-59-0000-09960, Space Technology Laboratories, Inc., March 1960, DDC AD-238107 (SP-106 ref. 4.6, p. 141)"
    status: primary_cited_not_yet_read
miles_equation:
  number: "4.16"
  book_page: 123
  pdf_page: 129
  text: "gamma = 2.83 exp(-4.6 ds/R) C1^(3/2) (z/R)^(1/2), C1 the ring area over the tank area"
  c1: 0.235
miles_labels:
  # As printed on the figure: curve id, coefficient, ds/R.
  columns: [curve, coefficient, ds_over_R]
  rows:
    - [M010, "0.10", "0.253"]
    - [M080, "0.080", "0.253"]
    - [M032, "0.032", "0.505"]
"""
    cap = capture(115, 'pdftoppm -r 600 -f 115 -l 115 -gray (5121 x 6612 px)',
                  'tools/c110_digitize_fig42.py: the four frame lines (straight-line fits to dark-run centres) and the ticks on all four sides (z/R every 0.05, gamma every 0.01), each tick centre intersected with its frame line; 4 corners + 20 ticks fit the affine map (least squares). The scan is not quite affine (the left frame leans 11 px over the plot height, the right one 2 px), which the residual carries.',
                  'markers: seeds placed by eye, then outline templates (square half-size 16..22 px, triangle circumradius 21..28 px, half circle 16..22 px) moved +-10 px in 0.5 px steps; fit A maximizes dark on the outline, fit B dark on the outline minus dark on a ring 6..9 px inside. The value is fit B. Curves: followed column by column from a seed at z/R = 0.20 read by eye; at each sampled column fit A is the dark-run centre, fit B a straight line through the run centres of the 12 neighbouring columns (+-12 px), evaluated at the column; the value is fit B.')
    calpts = [[p[0], p[1], p[2], p[3], p[4]] for p in cal['points']]
    cfits = []
    for c in d['curves']:
        zs = [p['z_over_R'] for p in c['points']]
        gs = [p['gamma'] for p in c['points']]
        cfits.append(sum(g * math.sqrt(z) for z, g in zip(zs, gs)) / sum(zs))
    cf = ', '.join(f(x, 4) for x in cfits)
    findings = f"""findings:
  # Recomputed by the test from the rows above and sp106_table4_1.yaml.
  markers_outside_table_tolerance: {flow(outside)}
  curve_points_outside_label_tolerance: {flow(cout)}
  notes:
    - "W253b (the lower half circle at z/R 0.23) sits at gamma 0.0409; Table 4.1 prints 0.040 (tolerance 0.00068). The upper one, 0.0425, matches 0.042. If the half circle's reference point were its flat base, not the middle of its outline, both 0.253 values would match and both 0.505 values (0.023, 0.024) would still be within 0.00068 of the base; SP-106 does not say which point of the symbol is the datum. Left as recorded, the tolerance is not changed after the fact."
    - "[推導] Least squares of the traced points on c sqrt(z/R) (`curve_fit` above) gives c = {cf}, against the labels 0.10, 0.080, 0.032. Eq. (4.16) with C1 = 0.235 gives 0.1007 at ds/R = 0.253 and 0.0316 at 0.505: the curves labelled 0.10 and 0.032 look drawn from those unrounded values, the labels rounded (found after the comparison above was run; not a pass condition)."
    - "The curve labelled 0.080 sqrt(z/R), ds/R = 0.253, is not eq. (4.16) at any ds/R in Table 4.1 (eq. 4.16 gives 0.080 at ds/R = 0.30). SP-106 does not explain it."
"""
    fits = [f"    - {flow([c['id'], f(c['printed_coefficient'], 3), f(x, 4)])}" for c, x in zip(d['curves'], cfits)]
    curve_fit = 'curve_fit:\n  columns: [curve, printed_coefficient, least_squares_coefficient]\n  rows:\n' + '\n'.join(fits) + '\n'
    return (head + body + cap + cal_block(calpts, resid, scale, ('z_over_R', 'gamma')) +
            'marker_columns: [id, kind, ds_over_R, table41_method, table41_index, z_over_R, gamma, u_z_over_R, u_gamma, fit_a_px, fit_b_px, size_px]\nmarkers:\n' + '\n'.join(rows) + '\n' +
            'curve_columns: [curve, printed_coefficient, printed_ds_over_R, col_px, row_a_px, row_b_px, z_over_R, gamma, u_gamma]\ncurves:\n' + '\n'.join(crows) + '\n' +
            curve_fit + findings)


def main(j222, j42, outdir):
    table = yaml.safe_load(open(os.path.join(outdir, 'sp106_table4_1.yaml')))
    open(os.path.join(outdir, 'sp106_fig2_22.yaml'), 'w').write(fig222(json.load(open(j222))))
    open(os.path.join(outdir, 'sp106_fig4_2.yaml'), 'w').write(fig42(json.load(open(j42)), table))


if __name__ == '__main__':
    main(*sys.argv[1:4])
