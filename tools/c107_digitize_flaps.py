"""C107 part 2a: measured coefficients at several flap angles (sets E, F and H of
docs/findings/C107_coefficient_tables_method.md). Totals or increments as printed;
increments between angles are formed by the comparison, not here.

Usage: python3 -I tools/c107_digitize_flaps.py <folder with <ntrs id>.pdf>
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c107_digitize_common import DARK_BELOW, calibrate, lines, load, read_marker, seeds  # noqa: E402

SOURCES = {
    'E': dict(ntrs='19630002677', sha256='e96ca14763454c080f2bec358e4b39fe6af71110fd4b9452b2f93d799919eb69'),
    'F': dict(ntrs='19720022344', sha256='e270bdc113896e2e224c69661c41fc8057686d9b6a0474661cbdcc7f1587e08c'),
}
WING = dict(source='E', pdf_page=27, page=26, figure='6')
CONE = dict(source='E', turn=-1, figure='17')
FIGURES = {
    'E6a': dict(WING, cols=lines(739, 109.8, 11, 40, 5), rows=lines(1231, -109.8, 5, -0.1, 0.05), at=(1100, 1000), win=5),
    'E6b': dict(WING, cols=lines(736, 109.9, 11, 40, 5), rows=lines(1888, -110, 5, -0.1, 0.05), at=(1750, 1000), win=5),
    'E6c': dict(WING, cols=lines(734, 110, 11, 40, 5), rows=lines(2552, -110.7, 5, -0.1, 0.05), at=(2400, 1000), win=5),
    'E17b': dict(CONE, pdf_page=38, page=37, cols=lines(1619, 137.7, 7, -5, 5), rows=lines(1585, -137.7, 11, -0.1, 0.1), at=(1000, 1950), win=4),
    'E17c': dict(CONE, pdf_page=39, page=38, cols=lines(671, 137.9, 7, -5, 5), rows=lines(1683, -137.4, 11, -0.1, 0.1), at=(900, 1350), win=4),
    'E17d': dict(CONE, pdf_page=39, page=38, cols=lines(1640, 137.7, 7, -5, 5), rows=lines(1678, -137.4, 11, -0.1, 0.1), at=(900, 1950), win=4),
    'F9': dict(source='F', pdf_page=29, page=27, figure='9', cols=lines(548, 124.35, 12, 0, 5), rows=lines(2430, -62.13, 33, -0.2, 0.1), at=(1900, 1280), win=4),
    'F11': dict(source='F', pdf_page=35, page=33, figure='11', cols=lines(526, 124.45, 12, 0, 5), rows=lines(2360, -61.94, 33, -0.2, 0.1), at=(1900, 1280), win=4),
}
CIRCLE, SQUARE, DIAMOND, TRIANGLE = ('circle', 11), ('square', 10), ('diamond', 13), ('triangle', (11, 19))
SMALL_CIRCLE, SMALL_SQUARE, SMALL_TRIANGLE = ('circle', 9), ('square', 8), ('triangle', (9, 16))
WHOLE, F_CA, F_CM, G_CA = (1, 0), (0.1, -0.22), (0.05, -0.11), (0.1, -0.24)
TOP, MIDDLE, LOW = (900, 430), (900, 1000), (900, 1420)
# (figure, coefficient, flap angle, marker, origin, zoom, [slope, offset] from the printed left axis, starting pixels)
SERIES = [
    ('E6a', 'Cm', 0, ('circle', 16), (720, 770), 1, WHOLE, '128,184 240,168 349,154 459,154 570,150 679,163 787,196 897,211 1006,228'),
    ('E6b', 'Cm', -45, ('square', 14), (720, 770), 1, WHOLE, '125,857 236,849 345,849 456,834 566,818 675,831 786,860 895,884 1005,902 1115,927'),
    ('E6c', 'Cm', -90, ('diamond', 19), (720, 770), 1, WHOLE, '123,1583 235,1582 347,1583 456,1562 566,1548 675,1565 785,1594 895,1617 1005,1643 1117,1666'),
    ('E17b', 'CL', 0, SMALL_CIRCLE, (650, 180), 1, WHOLE, '1519,1074 1656,985 1796,905'),
    ('E17b', 'CD', 0, SMALL_SQUARE, (650, 180), 1, WHOLE, '1521,505 1659,416 1798,314'),
    ('E17b', 'Cm', 0, SMALL_TRIANGLE, (650, 180), 1, (0.5, -0.4), '1522,277'),
    ('E17c', 'CL', -20, SMALL_CIRCLE, (650, 180), 1, WHOLE, '583,1188 719,1114 856,1042'),
    ('E17c', 'CD', -20, SMALL_SQUARE, (650, 180), 1, WHOLE, '576,592 713,525 849,428'),
    ('E17c', 'Cm', -20, SMALL_TRIANGLE, (650, 180), 1, (0.5, -0.4), '572,346'),
    ('E17d', 'CL', -40, SMALL_CIRCLE, (650, 180), 1, WHOLE, '1536,1216 1674,1131 1810,1057'),
    ('E17d', 'CD', -40, SMALL_SQUARE, (650, 180), 1, WHOLE, '1527,591 1666,523 1802,437'),
    ('E17d', 'Cm', -40, SMALL_TRIANGLE, (650, 180), 1, (0.5, -0.4), '1535,292'),
    ('F9', 'CA', -20, CIRCLE, TOP, 2, F_CA, '48,432 197,439 297,443 794,460 1292,509 1540,538 1788,573 1977,602'),
    ('F9', 'CA', -10, SQUARE, TOP, 2, F_CA, '53,452 202,463 302,470 798,478 1294,510 1545,522 1793,538'),
    ('F9', 'CA', 0, DIAMOND, TOP, 2, F_CA, '48,324 198,305 298,296 795,222 1292,183 1540,169 1788,167 1979,180'),
    ('F9', 'CA', 10, TRIANGLE, TOP, 2, F_CA, '52,294 202,271 299,254 797,164 1294,94 1544,77 1791,79 1987,90'),
    ('F9', 'Cm', -20, CIRCLE, TOP, 2, F_CM, '48,768 198,741 297,727 794,722 1292,803 1540,860 1788,914 1977,948'),
    ('F9', 'Cm', -10, SQUARE, TOP, 2, F_CM, '53,826 202,822 302,821 799,860 1296,996 1545,1082 1792,1173'),
    ('F9', 'Cm', 0, DIAMOND, TOP, 2, F_CM, '48,1080 197,1100 296,1129 794,1294 1292,1488 1539,1561 1786,1631 1976,1646'),
    ('F9', 'Cm', 10, TRIANGLE, MIDDLE, 2, F_CM, '51,57 200,108 299,139 796,325 1293,517 1541,598 1788,652 1982,659'),
    ('F9', 'CN', -20, CIRCLE, LOW, 2, WHOLE, '45,1529 193,1461 293,1404 790,1081 1288,709 1537,527 1784,338 1972,206'),
    ('F9', 'CN', -10, SQUARE, LOW, 2, WHOLE, '46,1529 196,1462 295,1406 792,1081 1290,709 1541,491 1789,316'),
    ('F9', 'CN', 0, DIAMOND, LOW, 2, WHOLE, '44,1487 192,1411 293,1353 790,1006 1288,625 1537,434 1785,239 1976,110'),
    ('F9', 'CN', 10, TRIANGLE, LOW, 2, WHOLE, '44,1481 192,1406 293,1348 790,1002 1288,616 1537,422 1790,100 1983,100'),
    ('F11', 'CA', -10, CIRCLE, (850, 370), 2, G_CA, '90,549 239,540 338,537 834,529 1331,536 1582,551 1829,570 2024,577'),
    ('F11', 'CA', 0, SQUARE, (850, 370), 2, G_CA, '340,421 834,327 1332,251 1581,226 1829,210'),
    ('F11', 'Cm', -10, CIRCLE, (850, 370), 2, F_CM, '92,831 241,798 340,785 836,798 1336,934 1587,1017 1832,1106 2027,1117'),
    ('F11', 'Cm', 0, SQUARE, (850, 370), 2, F_CM, '342,1102 838,1239 1338,1443 1587,1539 1836,1613'),
    ('F11', 'CN', -10, CIRCLE, (850, 1340), 2, WHOLE, '102,1538 252,1467 352,1415 847,1090 1345,720 1593,539 1840,346 2034,98'),
    ('F11', 'CN', 0, SQUARE, (850, 1340), 2, WHOLE, '353,1373 848,1039 1345,663 1594,474 1842,290'),
]


def read_all(folder):
    pages = {}
    for key, f in FIGURES.items():
        grey = load(folder, SOURCES[f['source']], f['pdf_page'], f.get('turn', 0))
        im = grey < DARK_BELOW
        pages[key] = (grey, im, calibrate(im, f['cols'], f['rows'], *f['at']))
    out = []
    for figure, name, angle, (kind, size), origin, zoom, (slope, offset), text in SERIES:
        _, im, cal = pages[figure]
        for col, row in seeds(text):
            m = read_marker(im, cal, kind, origin[0] + col / zoom, origin[1] + row / zoom, size, FIGURES[figure]['win'])
            out.append(dict(set=FIGURES[figure]['source'], figure=figure, case=angle, coefficient=name, alpha=m['x'], alpha_error=m['dx'],
                            value=slope * m['y'] + offset, value_error=slope * m['dy'], px=m['px'], score=m['score'], kind=kind, size=size))
    return pages, out


if __name__ == '__main__':
    _, points = read_all(sys.argv[1])
    print(json.dumps(points, indent=0))
