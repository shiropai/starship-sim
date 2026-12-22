"""Write the D-47 digitized STS-5 TPS and structure temperatures and the STS-5
trajectory as YAML (data/reference/tps_validation/).

Usage:
  python -I tools/c132_digitize_gong1987.py <19880002647.pdf> > gong1987.json
  python -I tools/c132_digitize_yaml.py gong1987.json data/reference/tps_validation

Writes sts5_trajectory_fig2.yaml, sts5_ws328_v07t9705_fig17b.yaml,
sts5_ws328_v07t9704_fig17f.yaml, sts5_fs877_v09t9201_fig20a.yaml and
sts5_ws134_v09t9205_fig22a.yaml. Standard library only. The page images are
not committed; the digitizer checks the PDF's SHA-256 before rendering.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = ['c132_digitize_common.py', 'c132_digitize_gong1987.py', 'c132_digitize_yaml.py']
READ_DATE = '2026-12-14'

SOURCE = """source:
  id: gong1987
  title: "Comparison of Flight-Measured and Calculated Temperatures on the Space Shuttle Orbiter"
  author: "Leslie Gong; William L. Ko; Robert D. Quinn; W. Lance Richards"
  publisher: "NASA Ames Research Center, Dryden Flight Research Facility, Edwards, California"
  report: "NASA TM-88278"
  date: "1987-11"
  url: "https://ntrs.nasa.gov/api/citations/19880002647/downloads/19880002647.pdf"
  ntrs_id: "19880002647"
  sha256: "{sha}"
  bytes: {nbytes}
  read_date: "{d}"
  page_offset_note: "printed page n is PDF page n+2"
"""

HEATING = """heating_condition:
  flight: "STS-5 entry, measured (report fig. 2; digitized in sts5_trajectory_fig2.yaml)"
  statements:
    - {{ text: "t = 0 s is the start of entry, defined at an altitude of 400 000 ft; total entry time 1821 s (touchdown)", page: 3, pdf_page: 5 }}
    - {{ text: "external heating rates from the thin-skin program THEOSKN, run on the measured trajectory", page: 6, pdf_page: 8 }}
{flow}    - {{ text: "external surface emissivity 0.85 for HRSI tiles, 0.80 for LRSI tiles and FRSI; TPS modelled at 80 % and 100 % of its thickness", page: 5, pdf_page: 7 }}
    - {{ text: "the report's calculated curves (SPAR, plotted beside the markers) are not digitized here", page: {fig_page}, pdf_page: {fig_pdf} }}
"""

FLOW_WING = """    - { text: "wing lower surfaces (WS134, WS240, WS328): laminar heating up to t = 1160 s, turbulent from 1160 s to the end of the flight; laminar from the Blasius skin friction with Pr^-0.6 and Eckert's reference enthalpy, turbulent with the van Driest transformation and a Reynolds analogy factor of 1.1", page: 6, pdf_page: 8 }
"""
FLOW_FS877 = """    - { text: "FS877: transition from laminar to turbulent heating assumed at t = 1100 s; lower fuselage and glove leading edge laminar heating from infinite swept cylinder theory with Fay-Riddell and Lees; lower glove heating increased by 20 percent (wind-tunnel results)", page: 6, pdf_page: 8 }
"""

FLOW_GLOVE = """    - { text: "the text does not say whether the WS134 lower glove took the wing or the glove heating method above; the structure under the TPS was computed with SPAR from the TPS heating", page: 6, pdf_page: 8 }
"""

RULE = ('per axis: calibration max abs residual + max(2 px, |A - B| px along that axis) / (px per unit). '
        'A = outline fit maximizing dark on the outline, B = the same minus half the dark on rings just inside '
        'and outside; the value is B. A bound on reading the figure, not a standard deviation, and not the '
        'thermocouple or trajectory error, which the report does not give.')
RULE_SIDE = ('altitude and velocity: the angle-of-attack-axis bound of the marker (rule above) times the slope of '
             'the side-axis line, plus that line\'s max abs residual.')


def sha(path):
    return hashlib.sha256(open(path, 'rb').read()).hexdigest()


def flow(xs):
    return '[' + ', '.join(xs) + ']'


def f(x, n):
    return f'{x:.{n}f}'


def px(p):
    return flow([f(float(v), 2) for v in p])


def capture(page, axes, fits, extra_rule=None):
    lines = ['capture:',
             f'  pdf_page: {page}',
             f'  render: "pdftoppm -r 600 -f {page} -l {page} -gray"',
             f'  axes: "{axes}"',
             f'  fits: "{fits}"',
             f'  uncertainty_rule: "{RULE}"']
    if extra_rule:
        lines.append(f'  uncertainty_rule_side_axes: "{extra_rule}"')
    lines += ['  original_figure_committed: false', '  scripts:']
    lines += [f'    - {{ path: tools/{s}, sha256: {sha(os.path.join(HERE, s))} }}' for s in SCRIPTS]
    return '\n'.join(lines) + '\n'


def calibration(cal, names):
    r, s = cal['max_residual'], cal['px_per_unit']
    out = ['calibration:',
           f'  max_abs_residual: {{ {names[0]}: {f(r[0], 4)}, {names[1]}: {f(r[1], 4)} }}',
           f'  px_per_unit: {{ {names[0]}: {f(s[0], 4)}, {names[1]}: {f(s[1], 4)} }}',
           f'  ticks_not_found: {json.dumps(cal["ticks_not_found"])}',
           f'  columns: [col_px, row_px, {names[0]}, {names[1]}]',
           '  points:']
    out += ['    - ' + flow([f(p[0], 2), f(p[1], 2), repr(p[2]), repr(p[3])]) for p in cal['points']]
    return '\n'.join(out) + '\n'


def excluded(items):
    out = ['excluded:',
           '  # no value is given; reason overlap = outline overlaps a neighbour, touch = ring outside the outline over',
           '  # 25 % dark, ambiguous_shape = fig. 2 shape not readable (see tools/c132_digitize_gong1987.py)']
    for m in items:
        if 'page_B' in m:
            why = 'overlap' if 'overlaps' in m else 'touch'
            out.append(f"  - {{ reason: {why}, kind: {m['kind']}, page_B: {px(m['page_B'])}, size_B_px: {m['size_B']}, "
                       f"outside_dark: {f(m['outside_dark'], 3)} }}")
        else:
            extra = f", vertex_probes: {m['vertex_probes']}" if 'vertex_probes' in m else ''
            out.append(f"  - {{ reason: ambiguous_shape, seed_px: {px(m['seed'])}, edge_ratio: {f(m['edge_ratio'], 3)}{extra} }}")
    return '\n'.join(out) + '\n'


def head(lines):
    return ''.join(f'# {x}\n' if x else '#\n' for x in lines) + \
        '# D-47 (C132). Digitized 2026-12-14 by Duet; regenerate with the commands in\n' \
        '# tools/c132_digitize_yaml.py. The page image is not committed.\n'


TEMP = {
    'fig17b': dict(
        file='sts5_ws328_v07t9705_fig17b.yaml', number='17(b)', flow=FLOW_WING,
        caption='Comparisons of calculated and measured TPS lower surface temperatures, WS328. (b) Lower surface, bay 1, part 2 of 2.',
        location='WS328 (wing station 328), lower surface, bay 1, TPS outer surface; locations in report fig. 16 (p. 36, PDF page 38)',
        quantity='TPS surface temperature, flight measurement V07T9705',
        y=(0, 2000),
        notes=['"The measured peak temperature at this location is 1840 F" (p. 8, PDF page 10)',
               'the dip in the measured temperatures from t = 1500 to 2000 s is due to forced convective cooling, not in the calculations (p. 8)'],
        text=['STS-5, Gong et al. (1987, NASA TM-88278), fig. 17(b) (p. 37, PDF page 39,',
              'upper plot): measured TPS lower surface temperature at WS328, bay 1,',
              'V07T9705 (open circles). y: temperature, deg F; x: time from entry',
              'interface (400 000 ft), s. The SPAR curve (JLOC525) is not digitized.']),
    'fig17f': dict(
        file='sts5_ws328_v07t9704_fig17f.yaml', number='17(f)', flow=FLOW_WING,
        caption='Comparisons of calculated and measured TPS lower surface temperatures, WS328. (f) Lower surface, bay 3, part 2 of 3.',
        location='WS328 (wing station 328), lower surface, bay 3, TPS outer surface; locations in report fig. 16 (p. 36, PDF page 38)',
        quantity='TPS surface temperature, flight measurement V07T9704',
        y=(0, 2000),
        notes=['"The measured data are in fair agreement with the calculated temperatures and attained a value of 1400 F" (p. 9, PDF page 11)'],
        text=['STS-5, Gong et al. (1987, NASA TM-88278), fig. 17(f) (p. 39, PDF page 41,',
              'upper plot): measured TPS lower surface temperature at WS328, bay 3,',
              'V07T9704 (open circles). y: temperature, deg F; x: time from entry',
              'interface (400 000 ft), s. The SPAR curve (JLOC241) is not digitized.',
              'Most circles on the peak plateau touch each other and are excluded.']),
    'fig20a': dict(
        file='sts5_fs877_v09t9201_fig20a.yaml', number='20(a)', flow=FLOW_FS877,
        caption='Comparisons of calculated and measured TPS surface temperatures, FS877. (a) Lower glove.',
        location='FS877 (fuselage station 877), lower glove, TPS outer surface; locations in report fig. 19 (p. 42, PDF page 44)',
        quantity='TPS surface temperature, flight measurement V09T9201',
        y=(0, 2000),
        notes=['"Figure 20(a) shows a peak temperature of 1720 F for V09T9201 located on the lower glove" (p. 9, PDF page 11)',
               'the WS134 discussion gives 1710 F for the same measurement and plots it in fig. 11(a) (p. 7, PDF page 9)'],
        text=['STS-5, Gong et al. (1987, NASA TM-88278), fig. 20(a) (p. 43, PDF page 45,',
              'upper plot): measured TPS surface temperature on the lower glove at FS877,',
              'V09T9201 (open circles). y: temperature, deg F; x: time from entry',
              'interface (400 000 ft), s. The SPAR curve (JLOC181, 193) is not',
              'digitized. Most circles on the peak plateau touch each other and are',
              'excluded.']),
    'fig22a': dict(
        file='sts5_ws134_v09t9205_fig22a.yaml', number='22(a)', flow=FLOW_WING + FLOW_GLOVE,
        caption='Comparisons of calculated and measured aluminum structural temperatures, WS134. (a) Lower glove.',
        location='WS134 (wing station 134), lower glove, aluminium structure under the TPS; locations in report fig. 10 (p. 22, PDF page 24)',
        quantity='aluminium structural temperature, flight measurement V09T9205',
        y=(-50, 150),
        notes=['"The measured temperatures appear to agree with the calculated values up to touchdown, assuming 100-percent TPS thickness" (p. 10, PDF page 12)',
               'all measured structural data deviate from the calculations from t = 1800 s, attributed to internal forced convective cooling by outside air (p. 10)'],
        text=['STS-5, Gong et al. (1987, NASA TM-88278), fig. 22(a) (p. 47, PDF page 49,',
              'upper plot): measured aluminium structural temperature on the lower glove',
              'at WS134, V09T9205 (open circles). y: temperature, deg F (axis from',
              '-50); x: time from entry interface (400 000 ft), s. The two SPAR curves',
              '(80 % and 100 % TPS thickness) are not digitized. Many circles touch',
              'their neighbours and are excluded.']),
}

AXES_TEMP = ('tools/c132_digitize_gong1987.py: the temperature axis and the time axis fitted as straight lines; '
             'calibration points are their crossing (the labelled lower-left values) and the centres of the labelled '
             'ticks where they leave their axis; affine map by least squares')
FITS = ('open-circle template (FFT correlation) over the plot box, score above 0.6, one peak per 18 px, legend box '
        'masked; outline fits A and B moved +-6 px; overlapping or touching markers excluded')


def temperature(d, key):
    g, t = d[key], TEMP[key]
    rows = ['marker_columns: [t_s, temperature_F, u_t_s, u_temperature_F, page_A, page_B, size_A_px, size_B_px]', 'markers:']
    for m in g['markers']:
        rows.append('  - ' + flow([f(m['t_s'], 2), f(m['temperature_F'], 1), f(m['u_t_s'], 2), f(m['u_temperature_F'], 2),
                                   px(m['page_A']), px(m['page_B']), str(m['size_A']), str(m['size_B'])]))
    fig = [f'figure:',
           f'  number: "{t["number"]}"',
           f'  caption: "{t["caption"]}"',
           f'  page: {g["report_page"]}',
           f'  pdf_page: {g["page"]}',
           f'  measurement: {g["measurement"]}',
           f'  location: "{t["location"]}"',
           f'  quantity: "{t["quantity"]}"',
           '  units: { t_s: "s from entry interface (400 000 ft)", temperature_F: "deg F" }',
           f'  axes: {{ x: {{ name: t_s, min: 0, max: 3000 }}, y: {{ name: temperature_F, min: {t["y"][0]}, max: {t["y"][1]} }} }}',
           '  report_statements:']
    fig += [f'    - "{n.replace(chr(34), chr(39))}"' for n in t['notes']]
    heat = HEATING.format(flow=t['flow'], fig_page=g['report_page'], fig_pdf=g['page'])
    return (head(t['text']) + SRC + '\n'.join(fig) + '\n' + heat + capture(g['page'], AXES_TEMP, FITS)
            + calibration(g['calibration'], ('t_s', 'temperature_F')) + '\n'.join(rows) + '\n'
            + excluded(g['excluded_overlapping']))


def trajectory(d):
    g = d['fig2']
    rows = ['marker_columns: [series, t_s, value, u_t_s, u_value, page_A, page_B, size_A_px, size_B_px]', 'markers:']
    dec = {'altitude': 0, 'velocity': 0, 'angle_of_attack': 2}
    ex = []
    for name in ('altitude', 'velocity', 'angle_of_attack'):
        for m in g[name]['markers']:
            rows.append('  - ' + flow([name, f(m['t_s'], 2), f(m['value'], dec[name]), f(m['u_t_s'], 2), f(m['u_value'], dec[name]),
                                       px(m['page_A']), px(m['page_B']), str(m['size_A']), str(m['size_B'])]))
        ex += g[name]['excluded_overlapping']
    ex += g['excluded_ambiguous_shape']
    side = ['side_axes:',
            '  # value = k0 + k1 * (angle-of-attack value that the affine map gives at the marker)',
            '  columns: [axis_col_px, tick_row_px, angle_of_attack_equivalent, printed_value]']
    for name, unit in (('altitude', 'ft'), ('velocity', 'ft/sec')):
        s = g['side_axes'][name]
        side += [f'  {name}:',
                 f'    units: "{unit}"',
                 f'    k1: {s["map"][0]!r}',
                 f'    k0: {s["map"][1]!r}',
                 f'    max_abs_residual: {f(s["max_residual"], 3)}',
                 '    ticks:']
        side += ['      - ' + flow([f(t[0], 2), f(t[1], 2), f(t[2], 4), repr(t[3])]) for t in s['ticks']]
    text = ['STS-5, Gong et al. (1987, NASA TM-88278), fig. 2 (p. 17, PDF page 19):',
            '"STS-5 reentry trajectory", flight data markers: altitude (circles, ft,',
            'axis 0 to 5 x 10^5), velocity (squares, ft/sec, axis 0 to 5 x 10^4) and',
            'angle of attack (diamonds, deg, 0 to 50) against reentry time, s (t = 0',
            'at 400 000 ft). The nominal curves are not digitized. The three value',
            'axes stand side by side with ticks at the same heights; the map is',
            'fitted on the angle-of-attack axis and carried to the other two by a',
            'straight line per axis (side_axes). Where the series cross and the',
            'markers pile up (t < 1100 s for most of the plot) most markers are',
            'excluded; the trajectory there is not covered.']
    fig = """figure:
  number: "2"
  caption: "STS-5 reentry trajectory."
  page: {p}
  pdf_page: {pp}
  quantity: "STS-5 flight data: altitude, relative velocity and angle of attack"
  units: {{ t_s: "s from entry interface (400 000 ft); axis label: Reentry time, sec", altitude: "ft", velocity: "ft/sec", angle_of_attack: "deg" }}
  axes: {{ x: {{ name: t_s, min: 0, max: 2000 }}, y: {{ name: angle_of_attack, min: 0, max: 50 }}, altitude: {{ min: 0, max: 500000 }}, velocity: {{ min: 0, max: 50000 }} }}
  report_statements:
    - "t = 0 s is the start of entry at an altitude of 400 000 ft; total entry time 1821 s (p. 3, PDF page 5)"
    - "the measured velocity and altitude were somewhat lower than the nominal values (p. 3)"
""".format(p=g['report_page'], pp=g['page'])
    axes = ('tools/c132_digitize_gong1987.py: the angle-of-attack axis and the time axis fitted as straight lines; '
            'calibration points are their crossing and the labelled ticks (1600 s left out, covered by a square); '
            'affine map by least squares; altitude and velocity from their own tick centres (side_axes)')
    fits = ('circle, square and diamond templates; peaks within 12 px merged; shape from the ratio of the stroke ends '
            'along the diagonals and the axes, circles checked for diamond vertices; overlapping, touching and '
            'ambiguous markers excluded')
    return (head(text) + SRC + fig + capture(g['page'], axes, fits, RULE_SIDE)
            + calibration(g['calibration'], ('t_s', 'angle_of_attack')) + '\n'.join(side) + '\n'
            + '\n'.join(rows) + '\n' + excluded(ex))


SRC = ''


def main(jpath, outdir):
    global SRC
    d = json.load(open(jpath))
    SRC = SOURCE.format(sha=d['pdf_sha256'], nbytes=2371833, d=READ_DATE)
    out = {'sts5_trajectory_fig2.yaml': trajectory(d)}
    for k, t in TEMP.items():
        out[t['file']] = temperature(d, k)
    for name, text in out.items():
        open(os.path.join(outdir, name), 'w').write(text)


if __name__ == '__main__':
    main(*sys.argv[1:3])
