"""Write the D-46 digitized FIRE II and Apollo 4 figures as YAML
(data/reference/c108_validation/).

Usage:
  python -I tools/c108_digitize_fire2.py   <19720063676.pdf> > fire2.json
  python -I tools/c108_digitize_apollo4.py <19720016296.pdf> > apollo4.json
  python -I tools/c108_digitize_yaml.py fire2.json apollo4.json data/reference/c108_validation

Writes fire2_fig5.yaml, fire2_fig15.yaml, apollo4_lg_fig10.yaml and
apollo4_lg_fig14a.yaml. Standard library only. The page images are not
committed; the scripts check the PDF's SHA-256 before rendering.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = ['c108_digitize_common.py', 'c108_digitize_fire2.py', 'c108_digitize_apollo4.py', 'c108_digitize_yaml.py']
READ_DATE = '2026-12-14'

CAUCHON = """source:
  id: cauchon1967
  title: "Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per Second"
  author: "Dona L. Cauchon"
  publisher: "NASA Langley Research Center"
  report: "NASA TM X-1402"
  date: "1967-07"
  url: "https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf"
  ntrs_id: "19720063676"
  sha256: "96eddf79832c703902ed53b006ab87700c180c994cd658f50e53d0d2fd96991b"
  bytes: 5129264
  read_date: "{d}"
  page_offset_note: "printed page n is PDF page n+3"
""".format(d=READ_DATE)

LEE = """source:
  id: lee_goodrich1972
  title: "The Aerothermodynamic Environment of the Apollo Command Module During Superorbital Entry"
  author: "Dorothy B. Lee; Winston D. Goodrich"
  publisher: "NASA Manned Spacecraft Center"
  report: "NASA TN D-6792 (MSC S-267)"
  date: "1972-04"
  url: "https://ntrs.nasa.gov/api/citations/19720016296/downloads/19720016296.pdf"
  ntrs_id: "19720016296"
  sha256: "cfbfed79152b5eb1fdea4b91d7428dfb851ed433d9f00dfc4e8a21c8ba3b1e94"
  bytes: 9943168
  read_date: "{d}"
  page_offset_note: "printed page n is PDF page n+10"
""".format(d=READ_DATE)

RULE_CURVE = ('measured axis: calibration max abs residual + max(2 px, |A - B| px) / (px per unit); '
              'sampling axis: calibration max abs residual. A = centre of the dark run at the sampled column '
              '(row), B = straight line through the run centres of the +-12 neighbouring columns (rows) at it; '
              'the value is B. A bound, not a standard deviation.')
RULE_MARKER = ('per axis: calibration max abs residual + max(2 px, |A - B| px along that axis) / (px per unit). '
               'A = ring fit maximizing dark on the outline, B = the same minus dark on rings just inside and '
               'outside; the value is B. A bound, not a standard deviation.')


def sha(path):
    return hashlib.sha256(open(path, 'rb').read()).hexdigest()


def flow(xs):
    return '[' + ', '.join(xs) + ']'


def f(x, n):
    return f'{x:.{n}f}'


def px(p):
    return flow([f(float(v), 2) for v in p])


def capture(pdf_page, render, axes, fits, rule):
    lines = ['capture:',
             f'  pdf_page: {pdf_page}',
             f'  render: "{render}"',
             f'  axes: "{axes}"',
             f'  fits: "{fits}"',
             f'  uncertainty_rule: "{rule}"',
             '  original_figure_committed: false',
             '  scripts:']
    lines += [f'    - {{ path: tools/{s}, sha256: {sha(os.path.join(HERE, s))} }}' for s in SCRIPTS]
    return '\n'.join(lines) + '\n'


def cal_lines(indent, cal, names):
    sp = ' ' * indent
    r, s = cal['max_residual'], cal['px_per_unit']
    out = [f'{sp}max_abs_residual: {{ {names[0]}: {f(r[0], 6)}, {names[1]}: {f(r[1], 6)} }}',
           f'{sp}px_per_unit: {{ {names[0]}: {f(s[0], 4)}, {names[1]}: {f(s[1], 4)} }}',
           f'{sp}columns: [col_px, row_px, {names[0]}, {names[1]}]',
           f'{sp}points:']
    out += [f'{sp}  - ' + flow([f(p[0], 2), f(p[1], 2), repr(p[2]), repr(p[3])]) for p in cal['points']]
    return out


def blocks(cal, names):
    out = ['calibration:']
    for k in sorted(cal):
        out.append(f'  {k}:')
        out += cal_lines(4, cal[k], names)
    return '\n'.join(out) + '\n'


def curve_rows(curves, vdec):
    out = ['curve_columns: [curve, block, t_s, value, u_t_s, u_value, page_A, page_B]', 'curves:']
    for c in curves:
        for p in c['points']:
            out.append('  - ' + flow([c['id'], c['block'], f(p['t_s'], 3), f(p['value'], vdec), f(p['u_t_s'], 3),
                                      f(p['u_value'], vdec), px(p['page_A']), px(p['page_B'])]))
    return '\n'.join(out) + '\n'


def curve_meta(curves, extra):
    out = ['tracks:']
    for c in curves:
        out.append(f"  - {{ curve: {c['id']}, block: {c['block']}, sampled_along: {c['sampled']}, "
                   f"seed_px: {px(c['seed'])}, note: \"{extra[c['id']]}\" }}")
    return '\n'.join(out) + '\n'


def fire2_fig5(d):
    g = d['fig5']
    head = """# FIRE II (Cauchon 1967, NASA TM X-1402), Fig. 5 (p. 57, PDF page 60): "Fire II
# experimental forebody heating rates." Printed sideways. y: radiative heating
# rate, W/cm^2, log scale 10^-1..10^3; x: elapsed time from launch, s,
# 1627..1653. Legend: stagnation radiometer (0.2 um < lambda < 4.0 um), solid;
# offset radiometer (same band), dashed; integrated spectral scans (circles,
# 0.3-0.6090 um; squares, 0.3-0.5575 um). Digitized: the solid stagnation
# radiometer curve in the three data periods. Not digitized: the dashed offset
# radiometer curve and the spectral-scan symbols.
# `value` is log10 of the heating rate in W/cm^2 (q = 10^value).
# D-46 (C108). Digitized 2026-12-14 by Duet; regenerate with the commands in
# tools/c108_digitize_yaml.py. The page image is not committed.
"""
    body = CAUCHON + f"""figure:
  number: "5"
  caption: "Fire II experimental forebody heating rates."
  page: {g['report_page']}
  pdf_page: {g['page']}
  quantity: "stagnation radiometer radiative heating rate, 0.2-4.0 um band"
  units: {{ t_s: "s from launch", value: "log10(W/cm^2)" }}
  axes: {{ x: {{ name: t_s, min: 1627, max: 1653 }}, y: {{ name: value, min: -1, max: 3 }} }}
"""
    cap = capture(g['page'], 'pdftoppm -r 600 -f 60 -l 60 -gray',
                  'tools/c108_digitize_fire2.py: the scan is warped, so each data period has its own affine map fitted (least squares) to the intersections of the grid lines that bracket it (every 2 s, every decade); each line a straight-line fit to dark-run centres',
                  'tracked with track_heavy (runs of heavy line width only, longer runs skipped as grid lines); P1 and P3 sampled at fixed log10 q (the curve is steep), P2 at fixed time',
                  RULE_CURVE)
    meta = curve_meta(g['curves'], {
        'P1': 'data period 1 rise, log10 q -0.9..1.45 every 0.05',
        'P2': 'data period 2, short trace near 1642.5-1642.9 s, every 0.05 s',
        'P3': 'data period 3, short trace near 1648.2-1648.5 s, log10 q 1.30..1.48 every 0.02'})
    return head + body + cap + blocks(g['calibration'], ('t_s', 'value')) + meta + curve_rows(g['curves'], 4)


def fire2_fig15(d):
    g = d['fig15']
    head = """# FIRE II (Cauchon 1967, NASA TM X-1402), Fig. 15 (p. 67, PDF page 70):
# "Method for estimation of vacuum-ultraviolet radiation (lambda < 0.2 um) from
# Fire II calorimeter and radiometer experimental results." y: stagnation
# heating rates, W/cm^2 (axis printed 0..15 x 10^2); x: elapsed time from
# launch, s, 1627..1655. Digitized: the heavy line labelled "Fire II
# calorimeter heating rate, q_c + alpha q_r (from calorimeter data)" in the
# three data periods. Left out: 1635.5-1636.6 s, where the short heavy segment
# labelled "q_c (theoretical) + alpha q_r (lambda > 0.2 um), (from radiometer
# data)" lies on it, and the dashed and thin theory curves. The text (p. 32)
# gives the calorimeter measurements as those of ref. 12 (not read; see
# original_reference).
# D-46 (C108). Digitized 2026-12-14 by Duet; regenerate with the commands in
# tools/c108_digitize_yaml.py. The page image is not committed.
"""
    body = CAUCHON + f"""figure:
  number: "15"
  caption: "Method for estimation of vacuum-ultraviolet radiation (lambda < 0.2 um) from Fire II calorimeter and radiometer experimental results."
  page: {g['report_page']}
  pdf_page: {g['page']}
  quantity: "total stagnation heating rate absorbed by the calorimeter, q_c + alpha q_r (from calorimeter data)"
  units: {{ t_s: "s from launch", value: "W/cm^2" }}
  axes: {{ x: {{ name: t_s, min: 1627, max: 1655 }}, y: {{ name: value, min: 0, max: 1500 }} }}
  excluded_time_s: [1635.5, 1636.6]
  original_reference:
    citation: "Cauchon (1967) ref. 12, the Fire II calorimeter results cited on p. 32"
    status: primary_cited_not_yet_read
"""
    cap = capture(g['page'], 'pdftoppm -r 600 -f 70 -l 70 -gray',
                  'tools/c108_digitize_fire2.py: one affine map per data period, fitted (least squares) to the intersections of the grid lines that bracket it (every 1 s, every 50 W/cm^2); each line a straight-line fit to dark-run centres',
                  'tracked with track_heavy (runs 9..80 px, longer runs skipped as grid lines); sampled at fixed times n+0.25 and n+0.75 s (P2 every 0.25 s), off the whole-second grid lines',
                  RULE_CURVE)
    meta = curve_meta(g['curves'], {
        'P1a': 'data period 1, before the excluded segment',
        'P1b': 'data period 1, after the excluded segment',
        'P2': 'data period 2, around the peak',
        'P3': 'data period 3, falling'})
    return head + body + cap + blocks(g['calibration'], ('t_s', 'value')) + meta + curve_rows(g['curves'], 1)


def apollo4_fig14a(d):
    g = d['fig14a']
    rows = ['marker_columns: [t_s, q_btu_ft2_s, u_t_s, u_q, page_A, page_B, radius_A_px, radius_B_px]', 'markers:']
    for m in g['markers']:
        rows.append('  - ' + flow([f(m['t_s'], 2), f(m['q_btu_ft2_s'], 2), f(m['u_t_s'], 2), f(m['u_q'], 2),
                                   px(m['page_A']), px(m['page_B']), str(m['radius_A']), str(m['radius_B'])]))
    rows.append('excluded_overlapping:')
    rows.append('  # circles whose fitted outlines touch a neighbour (centre distance < sum of radii + 4 px); no value is given')
    for m in g['excluded_overlapping']:
        rows.append(f"  - {{ page_B: {px(m['page_B'])}, radius_B_px: {m['radius_B']} }}")
    head = """# Apollo 4 (spacecraft 017), Lee & Goodrich (1972, NASA TN D-6792),
# Fig. 14(a) (p. 39, PDF page 49): "Heating rates calculated from wafer
# calorimeter temperature measurements on spacecraft 017. (a) Yc = -0.48 in.,
# Zc = 0.48 in., S/R = 0.004" (stagnation region). y: heating rate,
# Btu/ft^2-sec; x: time from launch, s. Digitized: the open circles (flight
# heating rates calculated from the wafer temperatures). Not digitized: the theory
# curves. Text (p. 8): the wafer calorimeters had no preflight calibration;
# rates come from an empirical fit to postflight ground tests, with losses and
# uncertainties "as much as 70 percent of the total measurements for the low
# heating rates and generally 40 to 50 percent of the total for the high
# heating rates". That uncertainty is the report's and is not in u below,
# which bounds only the reading of the figure.
# The circles drawn on the zero line sit a little below it (q down to -0.2
# Btu/ft^2-sec); they are given as read.
# D-46 (C108). Digitized 2026-12-14 by Duet; regenerate with the commands in
# tools/c108_digitize_yaml.py. The page image is not committed.
"""
    body = LEE + f"""figure:
  number: "14(a)"
  caption: "Heating rates calculated from wafer calorimeter temperature measurements on spacecraft 017. (a) Yc = -0.48 in., Zc = 0.48 in., S/R = 0.004."
  page: {g['report_page']}
  pdf_page: {g['page']}
  quantity: "total (convective + radiative) heating rate from wafer calorimeter temperatures, flight"
  units: {{ t_s: "s from launch (axis label: Time, sec)", q_btu_ft2_s: "Btu/ft^2-sec" }}
  axes: {{ x: {{ name: t_s, min: 29960, max: 30080 }}, y: {{ name: q_btu_ft2_s, min: 0, max: 380 }} }}
  report_measurement_uncertainty: "losses and uncertainties up to 70 % (low rates), generally 40-50 % (high rates); p. 8"
"""
    cap = capture(g['page'], 'pdftoppm -r 600 -f 49 -l 49 -gray',
                  'tools/c108_digitize_apollo4.py: the vertical grid lines 29 970..30 040 s every 10 s and the horizontal ones 0..160 Btu/ft^2-sec every 20, each a straight-line fit to dark-run centres; their intersections fit the affine map (least squares). The left frame line (29 960 s) leans against the grid and is not used.',
                  'circles seeded by eye; ring templates (outer radius 21..30 px, 6 px wide) moved +-14 px with the grid lines masked (columns and rows over 60 % dark in a 161 px window)',
                  RULE_MARKER)
    cal = ['calibration:'] + cal_lines(2, g['calibration'], ('t_s', 'q_btu_ft2_s'))
    return head + body + cap + '\n'.join(cal) + '\n' + '\n'.join(rows) + '\n'


def apollo4_fig10(d):
    g = d['fig10']
    rows = ['edge_columns: [edge, t_s, value, u_t_s, u_value, page_A, page_B]', 'edges:']
    for side in ('upper', 'lower'):
        for p in g['band'][side]:
            rows.append('  - ' + flow([side, f(p['t_s'], 3), f(p['value'], 2), f(p['u_t_s'], 3), f(p['u_value'], 2),
                                       px(p['page_A']), px(p['page_B'])]))
    head = """# Apollo 4 (spacecraft 017), Lee & Goodrich (1972, NASA TN D-6792), Fig. 10
# (p. 31, PDF page 41): "Radiative heating rates measured at the stagnation
# point of spacecraft 017 compared with theoretical predictions." Printed upside
# down; pixel coordinates below are on the page turned 180 degrees. y: heating
# rate, Btu/ft^2-sec; x: time from launch, s. The flight data are drawn as a
# hatched band; its upper and lower edges are digitized. Not digitized: the
# theory curves (heavy lines), which were masked out.
# Text (pp. 6-7): the stagnation radiometer (9 deg view angle) measured only
# visible and infrared intensities, converted to heating rates with the ratio
# of theoretical heating rate to theoretical intensity; the dip at peak heating
# and the drift after 30 050 s are attributed to the radiometer (ablation
# products in the cavity, body temperature), not to the flow.
# D-46 (C108). Digitized 2026-12-14 by Duet; regenerate with the commands in
# tools/c108_digitize_yaml.py. The page image is not committed.
"""
    body = LEE + f"""figure:
  number: "10"
  caption: "Radiative heating rates measured at the stagnation point of spacecraft 017 compared with theoretical predictions."
  page: {g['report_page']}
  pdf_page: {g['page']}
  rotated: "{g['rotated']}"
  quantity: "stagnation-point radiative heating rate from the radiometer (visible and infrared), flight data band"
  units: {{ t_s: "s (axis label: Entry time, sec; the clock of Ried Table I, from launch)", value: "Btu/ft^2-sec" }}
  axes: {{ x: {{ name: t_s, min: 29990, max: 30090 }}, y: {{ name: value, min: 0, max: 120 }} }}
  report_caveats:
    - "dip at peak heating and drift after 30 050 s attributed to the radiometer (pp. 6-7)"
    - "Radiative measurements are presented in this report for completeness of data presentation only. (p. 6)"
"""
    cap = capture(g['page'], 'pdftoppm -r 600 -f 41 -l 41 -gray, then turned 180 degrees',
                  'tools/c108_digitize_apollo4.py: the two axis lines (straight-line fits), their corner (29 990 s, 0) and the tick marks on each axis (each over 90 % dark 6..30 px off the axis; ticks hidden by the band are left out), intersected with their axis; affine map by least squares',
                  'per column (every 1 s from 30 001 s): the outermost dark runs of the hatching cluster (runs at most 60 px apart); an edge is dropped where its run is longer than 30 px, touches a heavy stroke (opening with an 11 x 11 box), or lies within 8 px of the axis',
                  RULE_CURVE)
    cal = ['calibration:'] + cal_lines(2, g['calibration'], ('t_s', 'value'))
    return head + body + cap + '\n'.join(cal) + '\n' + '\n'.join(rows) + '\n'


def main(jf, ja, outdir):
    fire2, apollo = json.load(open(jf)), json.load(open(ja))
    out = {'fire2_fig5.yaml': fire2_fig5(fire2), 'fire2_fig15.yaml': fire2_fig15(fire2),
           'apollo4_lg_fig14a.yaml': apollo4_fig14a(apollo), 'apollo4_lg_fig10.yaml': apollo4_fig10(apollo)}
    for name, text in out.items():
        open(os.path.join(outdir, name), 'w').write(text)


if __name__ == '__main__':
    main(*sys.argv[1:4])
