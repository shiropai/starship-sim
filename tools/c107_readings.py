"""C107 part 2a: runs the figure readers of sets A to H and writes data/reference/c107/readings_figures.json.

Per figure: source, PDF page, printed page, figure number and the axis fit. Per point: pixel, value and error bound.
Per set: what could not be read. Sets I and J are printed tables and have their own files (shuttle_*_tables.txt).

Usage: python3 -I tools/c107_readings.py <folder with <ntrs id>.pdf>
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import c107_digitize_bodies as bodies  # noqa: E402
import c107_digitize_flaps as flaps  # noqa: E402
import c107_digitize_hl20 as hl20  # noqa: E402
import c107_digitize_lander as lander  # noqa: E402

OUT = os.path.join(HERE, '../data/reference/c107/readings_figures.json')
SIGNIFICANT = 6
UNREADABLE = [
    dict(set='C', figure='17', case='5 deg', coefficient='CD', alpha=40, reason='covered by other symbols'),
]


def rounded(value):
    if isinstance(value, float):
        return float(f'{value:.{SIGNIFICANT}g}')
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    if hasattr(value, 'tolist'):
        return rounded(value.tolist())
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


def place(sources, figure, key):
    source = sources[figure['source']] if 'source' in figure else sources
    return dict(ntrs=source['ntrs'], sha256=source['sha256'], pdf_page=figure['pdf_page'], page=figure['page'], figure=figure['figure'],
                quarter_turns=figure.get('turn', 0), key=key)


def axis_fit(cal):
    """Data = coefficients applied to (column, row, 1); residual is the largest one over all ticks or crossings."""
    return dict(coefficients=cal['coef'], largest_residual=cal['residual'], pixels_per_unit=cal['scale'])


def collect(folder):
    figures, points, unreadable = {}, [], list(UNREADABLE)
    for module in (bodies, flaps):
        pages, read = module.read_all(folder)
        figures.update({k: dict(place(module.SOURCES, module.FIGURES[k], k), axis_fit=axis_fit(pages[k][2])) for k in pages})
        points += read
    maps, read, missing = lander.read_all(folder)
    page = dict(pdf_page=lander.PDF_PAGE, page=lander.PAGE)
    figures.update({k: dict(place(lander.SOURCE, dict(page, figure=k), k), axis_fit=axis_fit(cal)) for k, cal in maps.items()})
    points, unreadable = points + read, unreadable + [dict(m, set='G') for m in missing]
    read, cals = hl20.read_grids(folder)
    figures.update({k: dict(place(hl20.SOURCE, hl20.GRID[k], k), axis_fit=axis_fit(cal)) for k, cal in cals.items()})
    more, missing, fit = hl20.read_figure7(folder)
    for key, name in (('7(a)', 'CN'), ('7(b)', 'Cm')):
        ticks = {axis: dict(slope=v[0], intercept=v[1], largest_residual=v[2]) for axis, v in (('alpha', fit['x']), (name, fit[name]))}
        figures[key] = dict(place(hl20.SOURCE, dict(hl20.FIGURE_7, figure=key), key), axis_fit=ticks)
    return figures, points + read + more, unreadable + [dict(m, set='H') for m in missing]


if __name__ == '__main__':
    figures, points, unreadable = collect(sys.argv[1])
    note = ('Read under ruling 51 before any computed value was compared with these. Errors are bounds of the reading only; '
            'the measurement errors are in docs/findings/C107_coefficient_tables_method.md.')
    head = json.dumps(rounded(dict(note=note, figures=figures, unreadable=unreadable)), indent=1)
    rows = ',\n'.join('  ' + json.dumps(rounded(p)) for p in points)
    with open(OUT, 'w') as f:
        f.write(head[:-2] + ',\n "points": [\n' + rows + '\n ]\n}\n')
    print(len(figures), 'figures,', len(points), 'points,', len(unreadable), 'unreadable')
