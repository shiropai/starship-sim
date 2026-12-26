"""Write the D-89 digitized NASA TR R-6 Figs. 8(b)-(e) as YAML (data/reference/c127_tr_r6/).

Usage:
  python3 -I tools/c127_digitize_tr_r6.py <19980228067.pdf> > trr6_fig8.json
  python3 -I tools/c127_digitize_yaml.py trr6_fig8.json data/reference/c127_tr_r6

Writes fig8b_mj150.yaml, fig8c_mj200.yaml, fig8d_mj250.yaml and fig8e_mj300.yaml.
Standard library only. The page images are not committed; the digitizer checks the
PDF's SHA-256 before it takes the images out.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = ['c127_digitize_common.py', 'c127_digitize_tr_r6.py', 'c127_digitize_yaml.py']
READ_DATE = '2026-12-18'
SHA = '90ff299747ab1d6bc88367961fc08790b02861127002b2a299bf51683db1da7e'
FILES = {'b': 'fig8b_mj150.yaml', 'c': 'fig8c_mj200.yaml', 'd': 'fig8d_mj250.yaml', 'e': 'fig8e_mj300.yaml'}
SUB = {'b': '(b) M_j = 1.50.', 'c': '(c) M_j = 2.00.', 'd': '(d) M_j = 2.50.', 'e': '(e) M_j = 3.00.'}
CAPTION = ('Effects of jet pressure ratio and nozzle divergence angle upon nondimensional distance along jet axis '
           'from plane of jet exit to focal point of intersecting shock pattern or to Riemann wave.')

SOURCE = """source:
  id: trr6
  title: "Experimental and Theoretical Studies of Axisymmetric Free Jets"
  author: "Eugene S. Love; Carl E. Grigsby; Louise P. Lee; Mildred J. Woodling"
  publisher: "NASA Langley Research Center, Langley Field, Va."
  report: "NASA Technical Report R-6"
  date: "1959"
  url: "https://ntrs.nasa.gov/api/citations/19980228067/downloads/19980228067.pdf"
  ntrs_id: "19980228067"
  sha256: "{sha}"
  bytes: {nbytes}
  read_date: "{d}"
  page_offset_note: "printed page n is PDF page n+6"
  errata_note: "the errata sheet (issued 2-10-61, PDF page 3) corrects the keys of figs. 20 and 23 only; nothing in fig. 8"
"""

STATEMENTS = """report_statements:
  - {{ text: "Figure 8 presents the nondimensional distance from the plane of the jet exit, measured along the jet axis, to the focal point of the intersecting shock pattern or to the Riemann wave. This distance l/d_j increases with increasing p_j/p_inf and M_j as would be expected. There is a tendency for l/d_j to decrease as theta_N increases for a given value of p_j/p_inf.", page: 6, pdf_page: 12 }}
  - {{ text: "legend of the figure: open symbols - to Riemann wave; semiopen symbols - to focal point of intersecting shock pattern; theta_N, deg: circle 0, square 5, diamond 10, triangle 15, right triangle 20; faired curve for theta_N = 0 deg", page: {page}, pdf_page: {pdf_page} }}
test_conditions:
  M_j_design: {mj}
  theta_N_deg: [0, 5, 10, 15, 20]
  statements:
    - {{ text: "Twenty-one steel nozzles of identical external geometry; sixteen conically divergent nozzles with exit (divergence) angles theta_N of 5, 10, 15 and 20 deg for each of the exit Mach numbers 1.50, 2.00, 2.50 and 3.00; four contoured nozzles for the same Mach numbers giving theta_N = 0 deg (essentially isentropic, parallel flow at the exit); all nozzles designed with gamma_j = 1.400", page: 3, pdf_page: 9 }}
    - {{ text: "the jets were supplied by the dry-air system of the Langley 9-inch supersonic tunnel (storage pressure at most 500 lb/sq in.); the nozzles exhausted to atmospheric pressure, and for the higher M_j and p_j/p_inf the tunnel was used as a vacuum box", page: 4, pdf_page: 10 }}
    - {{ text: "the conically divergent nozzles were machined within 0.001 inch and not calibrated; of the four calibrated theta_N = 0 deg nozzles, the M_j = 2.50 nozzle was within +-0.01 of its design value and the others had a maximum Mach number deviation of about -0.04", page: 4, pdf_page: 10 }}
  scatter_statement:
    quote: "Within the accuracy of the measurements there was no apparent difference in the data from these sources. In general, however, the accuracy of all measurements from any source tended to decrease slightly as p_j/p_inf increased as a result of the decrease in definition caused by the increased turbulence surrounding the jet."
    page: 5
    pdf_page: 11
    context: "said of the M_j = 1.00 data (shadowgraphs, schlierens, repeat tests, enlargements) in the wavelength section; the report gives no numerical scatter for fig. 8"
gamma_not_1_4:
  status: "【找不到】"
  finding: "no measured Riemann-wave (Mach disk) location for a jet with gamma_j other than 1.4 in TR R-6; the experiments are air jets (gamma_j = 1.40) and the effects of gamma_j are given by calculation only"
  pages_checked:
    - {{ what: "all nozzles designed with gamma_j = 1.400; dry-air supply", page: 3, pdf_page: 9 }}
    - {{ what: "'experimental and theoretical results for air jets (gamma_j = 1.40)'; 'significant effects of gamma upon boundary shape have been shown theoretically'; helium named only as a gas sometimes used in jet-noise studies", page: 14, pdf_page: 20 }}
    - {{ what: "a simulation example with M_j = 2.37, gamma = 1.405 (calculation)", page: 17, pdf_page: 23 }}
    - {{ what: "shock inclination calculated for gamma = 1.115 to 1.667 (fig. 64)", page: 20, pdf_page: 26 }}
    - {{ what: "fig. 13: calculated effect of gamma_j on the initial inclination of the jet boundary", page: 93, pdf_page: 99 }}
    - {{ what: "fig. 15: calculated effect of gamma on the maximum turning angle", page: 102, pdf_page: 108 }}
    - {{ what: "fig. 18: calculated effect of theta_N and gamma_j on the jet boundary shape", page: 106, pdf_page: 112 }}
    - {{ what: "figs. 48 to 51: calculated Prandtl-Meyer angle, static to stagnation pressure ratio, base-pressure correction and area ratio for several gamma (pages 229 to 232)", page: 229, pdf_page: 235 }}
"""

LABELS = """labels:
  - "【推導】 every value is read from the printed figure by the scripts named under capture; the kind of each marker (hence theta_N) was assigned by eye from enlarged crops"
  - "【推導】 all kept markers were judged open symbols (distance to the Riemann wave) by eye; no half-filled interior was seen; inside_dark is the dark fraction inside the fitted outline and counts grid lines and the curve, so it does not separate open from semiopen"
  - "【推導】 the stacked-symbol boxes (clusters) are drawn by eye in data units; the markers inside them are not digitized except those listed with the note 'in stack'"
  - "【推導】 the faired theta_N = 0 deg curve is the report's own fairing, sampled where it is not hidden by markers, grid crossings or the stacks"
"""


def flow(v):
    if isinstance(v, (list, tuple)):
        return '[' + ', '.join(flow(x) for x in v) + ']'
    if isinstance(v, str):
        return json.dumps(v, ensure_ascii=False)
    if isinstance(v, bool):
        return 'true' if v else 'false'
    return repr(v) if isinstance(v, float) else str(v)


def write_panel(name, p, nbytes, shas):
    fig = p['figure']
    o = [f"# NASA TR R-6 (Love, Grigsby, Lee & Woodling, 1959), fig. {fig} (report p. {p['page']}, PDF page",
         f"# {p['pdf_page']}): distance l/d_j from the jet exit plane along the axis to the Riemann wave",
         f"# (Mach disk) or to the focal point of the intersecting shock pattern, against p_j/p_inf,",
         f"# M_j = {p['M_j']:.2f}, theta_N = 0 to 20 deg, air (gamma_j = 1.400). D-89 (C127), digitized",
         f"# {READ_DATE} by Duet; regenerate with the commands in tools/c127_digitize_yaml.py.",
         '# The page image is not committed.']
    o.append(SOURCE.format(sha=SHA, nbytes=nbytes, d=READ_DATE).rstrip())
    o.append('figure:')
    o.append(f'  number: "{fig}"')
    o.append(f'  caption: {flow(CAPTION + " " + SUB[name])}')
    o.append(f"  page: {p['page']}")
    o.append(f"  pdf_page: {p['pdf_page']}")
    o.append(f"  printed_sideways: {flow(p['rotate_cw'])}")
    o.append('  quantity: "l/d_j, distance from the plane of the jet exit along the jet axis to the Riemann wave (open symbols) or to the focal point of the intersecting shock pattern (semiopen symbols), in nozzle exit diameters"')
    o.append('  units: { pj_over_pinf: "jet exit static pressure / ambient pressure (-)", l_over_dj: "nozzle exit diameters (-)" }')
    xmax = p['calibration']['points'][-1][2]
    o.append(f'  axes: {{ x: {{ name: pj_over_pinf, min: 0, max: {xmax:g} }}, y: {{ name: l_over_dj, min: 0, max: 12 }} }}')
    o.append('  legend_theta_N_deg: { circle: 0, square: 5, diamond: 10, tri: 15, rtri: 20 }')
    o.append(STATEMENTS.format(page=p['page'], pdf_page=p['pdf_page'], mj=f"{p['M_j']:.2f}").rstrip())
    o.append(LABELS.rstrip())
    c = p['calibration']
    o.append('capture:')
    o.append(f"  pdf_page: {p['pdf_page']}")
    o.append(f'  extract: "pdfimages -f {p["pdf_page"]} -l {p["pdf_page"]} (the page\'s own bilevel 300 dpi scan, no resampling)' +
             ('; turned 90 deg clockwise' if p['rotate_cw'] else '') + '"')
    o.append('  grid: "every printed grid line fitted as a straight line from dark-run centres sampled every 4 px between the crossing lines (one robust pass, 2 px); calibration points are the crossings of the fitted lines; affine map pixel -> data by least squares"')
    o.append('  markers: "kind and seed pixel by eye (tools/c127_digitize_tr_r6.py CONFIG); fit A moves the centre within +-6 px to where the legend symbol outline covers the most dark pixels (the value); fit B maximizes the same score minus half the dark fraction inside the outline"')
    o.append(f'  curve: "followed from the start points listed under curve; no sample within 3 px of a crossing grid line, on a run within 3.5 px of a grid line alongside, within {p["curve_disc_px"]} px of a marker (kept or excluded) or inside a cluster box"')
    o.append('  uncertainty_rule: "per axis: calibration max abs residual + 2 px / (px per unit), 2 px = half a printed stroke (1.5 px) + the 0.5 px search step; for a marker max(2 px, |A - B| px along that axis) in place of the 2 px. A bound on reading the figure, not a standard deviation, and not the measurement error, which the report states only in words (test_conditions.scatter_statement)"')
    o.append('  original_figure_committed: false')
    o.append('  scripts:')
    for s in SCRIPTS:
        o.append(f'    - {{ path: tools/{s}, sha256: {shas[s]} }}')
    o.append('calibration:')
    o.append(f"  max_abs_residual: {{ pj_over_pinf: {c['max_abs_residual'][0]}, l_over_dj: {c['max_abs_residual'][1]} }}")
    o.append(f"  px_per_unit: {{ pj_over_pinf: {c['px_per_unit'][0]}, l_over_dj: {c['px_per_unit'][1]} }}")
    o.append(f"  line_fit_max_px: {{ vertical: {c['line_fit_max_px'][0]}, horizontal: {c['line_fit_max_px'][1]} }}")
    o.append(f"  line_samples: {{ vertical: {c['line_samples'][0]}, horizontal: {c['line_samples'][1]} }}")
    o.append('  columns: [col_px, row_px, pj_over_pinf, l_over_dj]')
    o.append('  points:')
    for q in c['points']:
        o.append(f'    - [{q[0]:.2f}, {q[1]:.2f}, {q[2]:g}, {q[3]:g}]')
    o.append('legend_boxes_px: { ' + ', '.join(f'{k}: {flow(v)}' for k, v in p['legend_boxes'].items()) + ' }')
    o.append('markers:')
    for m in p['markers']:
        o.append(f"  - {{ id: \"{m['id']}\", kind: {m['kind']}, theta_N_deg: {m['theta_N_deg']}, symbol: open, "
                 f"pj_over_pinf: {m['pj_over_pinf']}, l_over_dj: {m['l_over_dj']}, "
                 f"u_pj_over_pinf: {m['u_pj_over_pinf']}, u_l_over_dj: {m['u_l_over_dj']}, "
                 f"px: {flow(m['px'])}, px_B: {flow(m['px_B'])}, seed_px: {flow(m['seed_px'])}, "
                 f"outline_score: {m['outline_score']}, inside_dark: {m['inside_dark']}, note: {flow(m['note'])} }}")
    o.append('excluded:' + (' []' if not p['excluded'] else ''))
    for x in p['excluded']:
        o.append(f"  - {{ id: \"{x['id']}\", seed_px: {flow(x['seed'])}, reason: {x['reason']}, note: {flow(x['note'])} }}")
    o.append('clusters:')
    for x in p['clusters']:
        o.append(f"  - {{ pj_over_pinf: {flow(x['pj_over_pinf'])}, l_over_dj: {flow(x['l_over_dj'])}, note: {flow(x['note'])} }}")
    cu = p['curve']
    o.append('curve:')
    o.append('  what: "faired curve for theta_N = 0 deg, as printed"')
    o.append(f"  uncertainty: {{ pj_over_pinf: {p['uncertainty'][0]}, l_over_dj: {p['uncertainty'][1]} }}")
    o.append(f"  disc_px: {p['curve_disc_px']}")
    o.append('  starts:')
    for s in p['curve_starts']:
        o.append(f"    - {{ px: {flow(s['start'])}, direction: {flow(s['dir'])} }}")
    o.append(f'  samples_n: {len(cu)}')
    o.append('  columns: [pj_over_pinf, l_over_dj, col_px, row_px]')
    o.append('  samples:')
    for q in cu:
        o.append(f'    - [{q[0]}, {q[1]}, {q[2]:.2f}, {q[3]:.2f}]')
    return '\n'.join(o) + '\n'


def main():
    data = json.load(open(sys.argv[1]))
    outdir = sys.argv[2]
    shas = {s: hashlib.sha256(open(os.path.join(HERE, s), 'rb').read()).hexdigest() for s in SCRIPTS}
    for name, p in data['panels'].items():
        with open(os.path.join(outdir, FILES[name]), 'w') as f:
            f.write(write_panel(name, p, data['pdf_bytes'], shas))


if __name__ == '__main__':
    main()
