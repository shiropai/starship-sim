"""D-56 (C111): read Figs. 23 and 27 of Pruzan et al. 2011 (NTRS 20110013520,
PDF pp. 14 and 16) from the vector drawing, not from pixels.

Usage (outside CI, needs poppler's pdftocairo):
    pdftocairo -svg -f 14 -l 14 20110013520.pdf p14.svg
    pdftocairo -svg -f 16 -l 16 20110013520.pdf p16.svg
    python3 -I orion_fig23_vector.py p14.svg 553.17   # Fig. 23, run 1575 (unswept)
    python3 -I orion_fig23_vector.py p16.svg 552.33   # Fig. 27, run 1613 (swept)

The charts are vector paths. Each chart is the group of paths whose transform
matrix ends in the number given (the page offset of that chart; Fig. 22 on
p. 14 has another one). In that group's own coordinates the script takes
  - the y axis: the black vertical line that starts at the bottom frame;
  - the bottom frame and the zero line: the black horizontal lines that span
    the plot (the lowest is the frame, the other the zero line);
and uses the printed labels: -0.08 at the bottom, 0.00 on the zero line,
x -15 and 15 at the ends of the frame (labels read on renders of both pages;
the top label 0.08 is a check, printed as top_label_check).
The map is linear with no fit. Each series is the polyline (M ... L ...) of
its colour; its vertices are the plotted points (the markers sit on them).
Colours: red F1 (top fin), black F2, blue F3 (bottom fin), green F4 (legend
CZF1..CZF4(mrc)); fins 2 and 4 are the horizontal ones (fin 1 at the top,
numbering clockwise looking upstream, paper p. 13).
"""
import re, sys, json

COLOURS = {
    'rgb(100%, 0%, 0%)': 'F1',
    'rgb(0%, 0%, 0%)': 'F2',
    'rgb(0%, 0%, 100%)': 'F3',
    'rgb(0%, 50.19989%, 0%)': 'F4',
}
LINE = re.compile(r'^M ([-\d.]+) ([-\d.]+) L ([-\d.]+) ([-\d.]+) ?$')


def main(svg_path, matrix_tail):
    s = open(svg_path).read()
    group = []
    for p in re.findall(r'<path([^>]*)/>', s):
        st = re.search(r'stroke="([^"]*)"', p)
        tr = re.search(r'transform="([^"]*)"', p)
        d = re.search(r' d="([^"]*)"', p)
        if st and tr and d and tr.group(1).rstrip(')').endswith(matrix_tail):
            group.append((st.group(1), d.group(1)))
    horiz, vert = [], []
    for st, d in group:
        m = LINE.match(d.strip())
        if st != 'rgb(0%, 0%, 0%)' or not m:
            continue
        x0, y0, x1, y1 = map(float, m.groups())
        if y0 == y1 and abs(x1 - x0) > 300:
            horiz.append((y0, min(x0, x1), max(x0, x1)))
        if x0 == x1 and abs(y1 - y0) > 200:
            vert.append((x0, min(y0, y1), max(y0, y1)))
    horiz.sort()
    (yb, xa, xb), (yz, _, _) = horiz[0], horiz[1]
    xaxis, ybot, ytop = vert[0]
    assert abs(xaxis - xa) < 1e-6 and abs(ybot - yb) < 1e-6

    def to_data(x, y):
        return -15 + 30 * (x - xa) / (xb - xa), 0.08 * (y - yb) / (yz - yb) - 0.08

    out = {}
    for st, d in group:
        name = COLOURS.get(st)
        pts = [tuple(map(float, m)) for m in re.findall(r'[ML] ([-\d.]+) ([-\d.]+)', d)]
        if name and len(pts) > 8 and pts[0][0] < xa + 8 and 'Z' not in d:
            out[name] = [[round(a, 2), round(c, 4)] for a, c in (to_data(x, y) for x, y in pts)]
    print(json.dumps({'frame': [xa, xb, yb, yz, ytop],
                      'top_label_check': round(to_data(xa, ytop)[1], 4), 'series': out}))


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
