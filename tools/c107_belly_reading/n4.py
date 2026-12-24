"""N4 = DMS-DR-1245, NTRS 19720015249: C_m on pages 29 to 34, C_N on pages 35 to 40. usage, in a scratch folder: n4.py n4.pdf OUT.json
Read are the body alone (N1B7, triangles) and the same body with F2 (diamonds) and F3 (squares)."""
import json
import os
import subprocess
import sys

from t3 import *

SHA = '4e576ab26fc98d6b81b196361e131a7372a6f21723abd08ad4be91a5db58cf35'
MACH = (.596, .897, 1.199, 1.456, 2.740, 4.959)
CASES = {'t': 'N1B7', 'd': 'N1B7F2', 's': 'N1B7F3'}
BODY = [51.1, 53.1, 55.1, 57.1, 59.1, 61.1, 63.1, 65.1, 67.1, 69., 71., 72.3, 74.3, 76.3, 78.3, 80.3, 82.3, 84.3, 86.2, 88.2, 90.1]
FIN = [50.9, 52.8, 54.8, 56.8, 58.8, 60.8, 62.8, 64.8, 66.8, 68.8, 70.4, 72.1, 74.1, 76.1, 78., 80., 82., 84., 86., 88., 89.9]
SHIFT = {.596: (0, 0), .897: (.15, .15), 1.199: (.35, .1), 1.456: (.15, -.1), 2.740: (.1, 0), 4.959: (0, 0)}      # body, fins
ACROSS = {29: 650, 31: 650}       # column at which the level grid lines are looked for: elsewhere the frame is missed by one line there
LAST = {(1.199, 'd'): 11, (1.456, 's'): 19}
FIRST = {'CM': {'t': (.41, .71, .58, .49, .45, .44), 'd': (-.08, .27, .08, .03, .07, .10), 's': (.03, .37, .22, .18, .20, .24)},
         'CN': {'t': (2.75, 4.2, 5.05, 4.9, 4.1, 3.8), 'd': (4.1, 5.45, 6.25, 6.2, 5.1, 4.75), 's': (3.8, 5.2, 5.95, 5.75, 4.75, 4.4)}}
# symbols the program put on a neighbour or on the line between two: the place seen on the page [px at 300 dpi], refitted from there
EYE = {
    (29, 't', 61.1): (1198, 977),
    (29, 't', 63.1): (1264, 937),
    (29, 't', 65.1): (1327, 915),
    (29, 't', 67.1): (1392, 972),
    (29, 'd', 68.8): (1450, 1788),
    (29, 'd', 70.4): (1497, 1698),
    (29, 's', 52.8): (925, 1704),
    (29, 's', 72.1): (1557, 1620),
    (30, 't', 61.1): (1139, 891),
    (30, 's', 56.8): (1002, 1288),
    (30, 's', 58.8): (1067, 1307),
    (30, 'd', 58.8): (1066, 1446),
    (31, 't', 63.1): (1280, 868),
    (31, 't', 76.3): (1708, 1092),
    (31, 'd', 52.8): (927, 1640),
    (31, 'd', 58.8): (1127, 1623),
    (32, 't', 63.1): (1204, 899),
    (32, 's', 80.0): (1753, 1634),
    (33, 's', 72.1): (1495, 1610),
    (34, 's', 89.9): (2107, 1728),
    (34, 's', 72.1): (1514, 1586),
    (35, 'd', 64.8): (1266, 1638),
    (35, 'd', 70.4): (1437, 1592),
    (35, 's', 64.8): (1267, 1698),
    (35, 's', 60.8): (1139, 1714),
    (35, 's', 54.8): (940, 1845),
    (36, 't', 53.1): (899, 1756),
    (36, 't', 61.1): (1154, 1686),
    (36, 's', 54.8): (954, 1592),
    (36, 's', 68.8): (1398, 1521),
    (37, 's', 52.8): (901, 1382),
    (37, 't', 53.1): (913, 1570),
    (37, 't', 61.1): (1171, 1492),
    (37, 't', 63.1): (1236, 1472),
    (38, 't', 72.3): (1553, 1414),
    (40, 's', 70.4): (1487, 1292),
}
COLUMNS = list(range(35, 101, 5))


def read(pdf, page_number):
    n = page_number - 29
    coef, mach = ('CM', 'CN')[n // 6], MACH[n % 6]
    top, step, count, space = (.8, -.1, 12, 149) if coef == 'CM' else (10., -.5, 17, 105)
    name = f'q{page_number}'
    if not os.path.exists(name + '.pgm'):
        subprocess.run(['pdftoppm', '-r', '300', '-f', str(page_number), '-l', str(page_number), '-gray', '-singlefile', pdf, name], check=True)
    g, im, cal, cols, rows = page(name + '.pgm', 13, count, 35, 5, top, step, colspace=165.6 if coef == 'CM' else 161.5, rowspace=space, at_row=1450 if page_number != 36 else 1700, at_col=ACROSS.get(page_number, 1150))
    e = clean(im, cal, COLUMNS, [top + i * step for i in range(count + 1)])
    out, taken = [], []
    for k in 'dst':
        angles = [a + SHIFT[mach][k != 't'] for a in (BODY if k == 't' else FIN)][:LAST.get((mach, k))]
        kind, size = KIND[k]
        for a, (c, r, s) in zip(angles, dp(e, cal, kind, size, angles, FIRST[coef][k][n % 6], (top + count * step, top), taken)):
            seen = EYE.get((page_number, k, round(a - SHIFT[mach][k != 't'], 1)))
            if seen:
                c, r = seen
            d = read_marker(im, cal, kind, int(c), int(r), size, win=10 if seen else 4)
            taken.append((int(c), int(r)))
            out.append(dict(page=page_number, coef=coef, mach=mach, case=CASES[k], sym=k, want=round(a, 2), clean=round(s, 2), eye=bool(seen), **d))
    print(page_number, coef, mach, 'lines', cols, rows, 'residual', cal['residual'].round(4), 'px', cal['scale'].round(1))
    for k in 'tds':
        q = [d for d in out if d['sym'] == k]
        print('  ', CASES[k], len(q), ' '.join(f"{d['x']:.1f}:{d['y']:.3f}{'' if d['clean'] > .35 else '(%.2f)' % d['clean']}" for d in q))
    z = Image.fromarray(g).convert('RGB')
    z = Image.blend(z, Image.new('RGB', z.size, 'white'), .5)
    pen = ImageDraw.Draw(z)
    for d in out:
        c, r = d['px']
        colour = {'t': (0, 0, 255), 'd': (220, 0, 0), 's': (200, 0, 200)}[d['sym']]
        pen.line([c - 9, r, c + 9, r], fill=colour, width=3)
        pen.line([c, r - 9, c, r + 9], fill=colour, width=3)
    p = np.array([d['px'] for d in out])
    z.crop((int(p[:, 0].min()) - 60, int(p[:, 1].min()) - 50, int(p[:, 0].max()) + 60, int(p[:, 1].max()) + 50)).save(f'v{page_number}.png')
    return out


if __name__ == '__main__':
    import hashlib
    if hashlib.sha256(open(sys.argv[1], 'rb').read()).hexdigest() != SHA:
        sys.exit('not the pinned file')
    rows = [d for p in range(29, 41) for d in read(sys.argv[1], p)]
    json.dump(rows, open(sys.argv[2], 'w'), default=float)
    print(len(rows))
