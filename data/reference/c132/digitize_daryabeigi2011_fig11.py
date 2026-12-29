"""C132 part 1 (Duet D-25, review 2 section 3): read Fig. 11 of Daryabeigi,
Knutson & Cunnington 2011 (NTRS 20110002877, PDF p. 9) from the vector paths
of the PDF itself (the figure is vector, not an image), and write
li900_keff_daryabeigi2011.yaml next to this file.

Usage: python3 -I digitize_daryabeigi2011_fig11.py /path/to/20110002877.pdf
The PDF is not stored in the repository; its SHA-256 is checked below.

Reading rules (D-12, D-45): the axes are calibrated from the tick marks
(least squares over every major tick, residuals reported); each symbol gets
two centre estimates (its bounding-box centre and the mean of its distinct
vertices); the error bar gives the point's own uncertainty (half its length)
and a third estimate of the centre (its midpoint); k_e is the mean of the three; the reading uncertainty
bound is half the spread of those estimates plus the largest tick
residual. Standard library only (re, zlib, hashlib).
"""
import hashlib, re, sys, zlib, os

PDF_SHA256 = '7efb486810e83d68ad24bbd196d743c1da3ec4c18bc3689b30a5ac68910f0b06'
PAGE_OBJ = 64            # the 9th page (Kids of the page tree: 107 1 4 9 13 55 58 61 64 ...)
BOX = (331, 425, 545, 565)  # Fig. 11 in page points (x0, y0, x1, y1)
LEGEND = (395, 517, 403, 542)  # legend symbols (x0, y0, x1, y1), left of every data point
# Legend (top to bottom in the figure): circle 0.001 torr, square 1, up
# triangle 10, down triangle 100; colours as drawn.
SERIES = {(0.0, 0.0, 0.0): 0.001, (0.801, 0.0, 0.0): 1.0, (0.0, 0.801, 0.0): 10.0, (0.375, 0.375, 1.0): 100.0}
X_LABELS = [400, 600, 800, 1000, 1200, 1400]   # T_H (K) at the long x ticks
Y_LABELS = [0.00, 0.02, 0.04, 0.06, 0.08, 0.10, 0.12, 0.14]  # k_e (W/m K) at the y ticks

def objects(b):
    out = {}
    for m in re.finditer(rb'(\d+) 0 obj', b):
        out[int(m.group(1))] = b[m.end():b.find(b'endobj', m.end())]
    return out

def head(o):
    i = o.find(b'stream')
    return o[:i] if i >= 0 else o

def body(o):
    s = o[o.find(b'stream') + 6:o.rfind(b'endstream')]
    s = s[2:] if s[:2] == b'\r\n' else s[1:]
    return zlib.decompressobj().decompress(s) if b'FlateDecode' in head(o) else s

def refs(d, key):
    m = re.search(key + rb'\s*\[([^\]]*)\]', d)
    if m:
        return [int(x) for x in re.findall(rb'(\d+) 0 R', m.group(1))]
    m = re.search(key + rb'\s*(\d+) 0 R', d)
    return [int(m.group(1))] if m else []

TOK = re.compile(rb'/[^\s/\[\]()<>]+|\[|\]|<<|>>|\([^)]*\)|<[0-9A-Fa-f\s]*>|[-+]?\d*\.?\d+(?:[eE][-+]?\d+)?|[A-Za-z\'"*]+')
NUM = re.compile(rb'[-+]?\d*\.?\d+(?:[eE][-+]?\d+)?')

def mul(a, b):
    return [a[0]*b[0]+a[1]*b[2], a[0]*b[1]+a[1]*b[3], a[2]*b[0]+a[3]*b[2], a[2]*b[1]+a[3]*b[3], a[4]*b[0]+a[5]*b[2]+b[4], a[4]*b[1]+a[5]*b[3]+b[5]]

def paths(objs, data, res, ctm, out, depth=0):
    xo = {}
    m = re.search(rb'/XObject\s*<<([^>]*)>>', res)
    if m:
        xo = {k: int(v) for k, v in re.findall(rb'/([^\s/]+)\s+(\d+) 0 R', m.group(1))}
    st, saved, cur = [], [], []
    g = {'ctm': ctm, 'RG': (0.0, 0.0, 0.0)}
    P = lambda x, y: (x*g['ctm'][0]+y*g['ctm'][2]+g['ctm'][4], x*g['ctm'][1]+y*g['ctm'][3]+g['ctm'][5])
    for t in TOK.findall(data):
        if NUM.fullmatch(t):
            st.append(float(t)); continue
        if t.startswith(b'/'):
            st.append(t[1:]); continue
        if t == b'q': saved.append(dict(g))
        elif t == b'Q' and saved: g = saved.pop()
        elif t == b'cm': g['ctm'] = mul(st[-6:], g['ctm'])
        elif t == b'RG': g['RG'] = tuple(st[-3:])
        elif t == b'G': g['RG'] = (st[-1],) * 3
        elif t == b'm': cur.append([P(st[-2], st[-1])])
        elif t in (b'l', b'c', b'v', b'y'): cur[-1].append(P(st[-2], st[-1]))
        elif t == b're':
            x, y, w, h = st[-4:]; cur.append([P(x, y), P(x+w, y), P(x+w, y+h), P(x, y+h), P(x, y)])
        elif t in (b'S', b's'):
            out += [{'pts': c, 'RG': g['RG']} for c in cur]; cur = []
        elif t in (b'f', b'F', b'f*', b'B', b'B*', b'b', b'b*', b'n'):
            cur = []
        elif t == b'Do' and st and isinstance(st[-1], bytes) and st[-1] in xo and depth < 5:
            o = objs[xo[st[-1]]]; d = head(o)
            if b'/Form' in d:
                mm = re.search(rb'/Matrix\s*\[([^\]]*)\]', d)
                mat = [float(x) for x in mm.group(1).split()] if mm else [1, 0, 0, 1, 0, 0]
                rr = refs(d, rb'/Resources')
                paths(objs, body(o), head(objs[rr[0]]) if rr else d, mul(mat, g['ctm']), out, depth + 1)
        if t not in (b'[', b']'):
            st = []
    return out

def fit(pos, val):
    n = len(pos); mx = sum(pos) / n; my = sum(val) / n
    a = sum((p - mx) * (v - my) for p, v in zip(pos, val)) / sum((p - mx) ** 2 for p in pos)
    b = my - a * mx
    return a, b, max(abs(a * p + b - v) for p, v in zip(pos, val)) / abs(a)  # residual in points

def main(pdf):
    raw = open(pdf, 'rb').read()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != PDF_SHA256:
        sys.exit('PDF SHA-256 %s is not the one read (%s)' % (sha, PDF_SHA256))
    objs = objects(raw)
    d = head(objs[PAGE_OBJ]); rr = refs(d, rb'/Resources')
    data = b''.join(body(objs[n]) for n in refs(d, rb'/Contents'))
    allp = paths(objs, data, head(objs[rr[0]]) if rr else d, [1, 0, 0, 1, 0, 0], [])
    box = [p for p in allp if all(BOX[0] <= x <= BOX[2] and BOX[1] <= y <= BOX[3] for x, y in p['pts'])]
    two = lambda p: len(p['pts']) == 2
    black = [p['pts'] for p in box if p['RG'] == (0.0, 0.0, 0.0) and two(p)]
    long_l = [s for s in black if max(abs(s[0][0]-s[1][0]), abs(s[0][1]-s[1][1])) > 50]
    x0 = min(s[0][0] for s in long_l); y0 = min(s[0][1] for s in long_l)
    # x ticks: vertical, starting on the bottom axis; the six longest are the labelled ones.
    xt = sorted((abs(s[0][1]-s[1][1]), s[0][0]) for s in black if abs(s[0][0]-s[1][0]) < 1e-9 and min(s[0][1], s[1][1]) <= y0 + 0.5 and abs(s[0][1]-s[1][1]) < 10)
    xmaj = sorted(x for _, x in xt[-6:])
    # y ticks: horizontal, starting on the left axis.
    ymaj = sorted(s[0][1] for s in black if abs(s[0][1]-s[1][1]) < 1e-9 and min(s[0][0], s[1][0]) <= x0 + 0.5 and abs(s[0][0]-s[1][0]) < 10)
    assert len(xmaj) == 6 and len(ymaj) == 8, (xmaj, ymaj)
    ax, bx, rx = fit(xmaj, X_LABELS)
    ay, by, ry = fit(ymaj, Y_LABELS)
    TX = lambda x: ax * x + bx
    KY = lambda y: ay * y + by
    rows = []
    for col, p_torr in SERIES.items():
        mine = [p['pts'] for p in box if p['RG'] == col and not all(LEGEND[0] <= x <= LEGEND[2] and LEGEND[1] <= y <= LEGEND[3] for x, y in p['pts'])]
        symbols = [s for s in mine if len(s) > 2]
        bars = [s for s in mine if two({'pts': s}) and abs(s[0][0] - s[1][0]) < 1e-9]
        for s in symbols:
            xs = [x for x, _ in s]; ys = [y for _, y in s]
            uniq = list(dict.fromkeys((round(x, 4), round(y, 4)) for x, y in s))
            c_box = ((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2)
            c_vert = (sum(x for x, _ in uniq) / len(uniq), sum(y for _, y in uniq) / len(uniq))
            bar = min(bars, key=lambda b: abs(b[0][0] - c_box[0]))
            lo, hi = sorted([bar[0][1], bar[1][1]])
            y_mid = (lo + hi) / 2
            ests = [KY(c_box[1]), KY(c_vert[1]), KY(y_mid)]
            spread_y = (max(ests) - min(ests)) / 2
            rows.append({
                'p_torr': p_torr,
                't_h_k': TX(c_box[0]),
                't_h_spread_k': abs(TX(c_box[0]) - TX(c_vert[0])) + abs(ax) * rx,
                'k_e': sum(ests) / 3,
                'k_e_box': KY(c_box[1]),
                'k_e_vertex_mean': KY(c_vert[1]),
                'k_e_bar_mid': KY(y_mid),
                'bar_half': (KY(hi) - KY(lo)) / 2,
                'reading_bound': spread_y + abs(ay) * ry,
            })
    rows.sort(key=lambda r: (r['p_torr'], r['t_h_k']))
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, 'li900_keff_daryabeigi2011.yaml'), 'w', encoding='utf-8') as f:
        f.write('# Generated by digitize_daryabeigi2011_fig11.py from the vector paths of\n')
        f.write('# Fig. 11, PDF p. 9, of NTRS 20110002877 (do not edit by hand).\n')
        f.write('source: { id: c132_ntrs_20110002877, url: "https://ntrs.nasa.gov/citations/20110002877", pdf_sha256: "%s", page_pdf: 9, figure: "Fig. 11" }\n' % sha)
        f.write('calibration: { x_ticks_pt: %s, x_labels_k: %s, x_residual_pt: %.4f, y_ticks_pt: %s, y_labels_w_mk: %s, y_residual_pt: %.4f }\n' % ([round(v, 2) for v in xmaj], X_LABELS, rx, [round(v, 2) for v in ymaj], Y_LABELS, ry))
        f.write('units: { t_h: K, k_e: "W/(m K)" }\n')
        f.write('fields: "k_e = mean of the three centre estimates; k_e_box = bounding-box centre of the symbol; k_e_vertex_mean = mean of its distinct vertices; k_e_bar_mid = midpoint of its error bar; bar_half = half the error bar (the point uncertainty); reading_bound = half the spread of the three centre estimates plus the largest tick residual"\n')
        f.write('points:\n')
        for r in rows:
            f.write('  - { p_torr: %g, t_h_k: %.1f, t_h_spread_k: %.1f, k_e: %.5f, k_e_box: %.5f, k_e_vertex_mean: %.5f, k_e_bar_mid: %.5f, bar_half: %.5f, reading_bound: %.5f }\n' % (
                r['p_torr'], r['t_h_k'], r['t_h_spread_k'], r['k_e'], r['k_e_box'], r['k_e_vertex_mean'], r['k_e_bar_mid'], r['bar_half'], r['reading_bound']))
    print('%d points; x tick residual %.4f pt, y tick residual %.4f pt' % (len(rows), rx, ry))

if __name__ == '__main__':
    main(sys.argv[1])
