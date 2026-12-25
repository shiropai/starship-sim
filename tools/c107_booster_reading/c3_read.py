"""Sets C6 and C8, NASA TM X-1658, figure 3 (PDF pp. 11-14): flat-ended cylinders of length / diameter 6 (circles) and 8 (squares), 0 to 31 deg.

    python3 c3_read.py FOLDER            (FOLDER: p-000.png to p-003.png from `pdfimages -png -f 11 -l 14`; writes c3.json, overlay.png)

First reading: the centre of every symbol by eye on five-fold enlargements. Second: the outline of the symbol moved up to 3 pixels to the place
where most of it is black. Figure 3 ends at 101 deg; there is no half from 150 to 185 deg.
"""
import json
import math
import sys

import numpy as np
from PIL import Image

ZOOM, UNIT, DEGREE = 5, 15.6, 7.87                  # enlargement, pixels per unit of C_N and C_m, pixels per deg
RADIUS, SIDE = 11.4, 10.5                            # pixels: circle, half side of the square
REACH = 3.0
# Mach number: page, and for C_N and C_m the corner of the enlargement, zero of both axes in it, circles, squares (x, y)
EYE = {
 1.5: (0, {'cn': ((455, 2050), (255, 647),
    [(125, 655), (238, 658), (345, 640), (463, 635), (660, 615), (868, 535), (1062, 450), (1258, 382), (1467, 304)],
    [(125, 655), (238, 652), (345, 640), (463, 627), (658, 601), (868, 524), (1060, 400), (1262, 335), (1462, 225)]),
   'cm': ((455, 860), (265, 358),
    [(130, 388), (238, 362), (357, 342), (482, 313), (675, 273), (878, 263), (1073, 262), (1260, 253), (1455, 251)],
    [(130, 380), (238, 358), (360, 325), (480, 305), (675, 228), (878, 185), (1080, 172), (1270, 133), (1465, 125)])}),
 1.9: (1, {'cn': ((576, 1966), (202, 1027),
    [(85, 1037), (180, 1037), (310, 1027), (430, 1007), (625, 975), (822, 910), (1020, 843), (1215, 772), (1422, 703)],
    [(75, 1035), (180, 1035), (310, 1013), (430, 1010), (625, 972), (822, 905), (1015, 810), (1215, 710), (1410, 617)]),
   'cm': ((576, 877), (183, 232),
    [(65, 250), (165, 220), (288, 203), (407, 185), (602, 160), (803, 153), (997, 160), (1187, 155), (1390, 155)],
    [(65, 253), (165, 215), (290, 200), (405, 165), (602, 133), (800, 95), (1037, 98), (1190, 92), (1397, 90)])}),
 2.36: (2, {'cn': ((497, 1963), (202, 1027),
    [(118, 1032), (265, 1022), (455, 1007), (660, 973), (855, 923), (1057, 868), (1255, 792), (1445, 728)],
    [(118, 1030), (265, 1018), (455, 1003), (660, 945), (850, 876), (1055, 798), (1255, 712), (1445, 632)]),
   'cm': ((497, 874), (202, 229),
    [(120, 238), (225, 227), (340, 210), (463, 197), (658, 192), (855, 192), (1048, 192), (1245, 198), (1435, 192)],
    [(113, 250), (225, 227), (340, 205), (463, 172), (658, 157), (855, 148), (1048, 150), (1247, 143), (1440, 138)])}),
 2.86: (3, {'cn': ((568, 1951), (202, 1027),
    [(72, 1033), (212, 1037), (330, 1020), (415, 1013), (615, 985), (807, 953), (1007, 905), (1200, 842), (1385, 773)],
    [(72, 1030), (212, 1030), (415, 1013), (608, 980), (800, 912), (997, 850), (1195, 768), (1390, 690)]),
   'cm': ((568, 862), (187, 229),
    [(53, 238), (197, 230), (392, 205), (597, 202), (787, 202), (988, 205), (1185, 205), (1367, 202)],
    [(53, 243), (197, 225), (392, 203), (592, 190), (785, 190), (980, 195), (1180, 188), (1367, 188)])})}


def outline(square):
    if square:
        t = np.linspace(-SIDE, SIDE, 22)
        return np.concatenate([np.stack(p, 1) for p in ((t, t * 0 - SIDE), (t, t * 0 + SIDE), (t * 0 - SIDE, t), (t * 0 + SIDE, t))])
    t = np.linspace(0, 2 * math.pi, 72, endpoint=False)
    return RADIUS * np.stack([np.cos(t), np.sin(t)], 1)


def fitted(black, x, y, square):
    """Centre within REACH of (x, y) with the blackest outline; the mean of the places within 2 % of the best."""
    ring, steps, found = outline(square), np.arange(-REACH, REACH + 0.01, 0.5), []
    for dx in steps:
        for dy in steps:
            at = np.rint(ring + (x + dx, y + dy)).astype(int)
            found.append((black[at[:, 1], at[:, 0]].mean(), x + dx, y + dy))
    top = max(f[0] for f in found)
    near = [f for f in found if f[0] >= top - 0.02]
    return sum(f[1] for f in near) / len(near), sum(f[2] for f in near) / len(near)


def read(folder):
    out, marks = {}, []
    for mach, (page, plots) in EYE.items():
        black = np.array(Image.open(f'{folder}/p-{page:03d}.png').convert('L')) < 128
        for name, (corner, zero, circles, squares) in plots.items():
            x0, y0 = corner[0] + zero[0] / ZOOM, corner[1] + zero[1] / ZOOM
            for square, symbols in ((False, circles), (True, squares)):
                for u, v in symbols:
                    x, y = corner[0] + u / ZOOM, corner[1] + v / ZOOM
                    fx, fy = fitted(black, x, y, square)
                    marks.append((page, square, (x + fx) / 2, (y + fy) / 2))
                    out.setdefault(f'C{8 if square else 6}', {}).setdefault(name, []).append(
                        {'mach': mach, 'angle': round(((x + fx) / 2 - x0) / DEGREE, 2), 'eye': round((y0 - y) / UNIT, 3), 'fit': round((y0 - fy) / UNIT, 3)})
    return out, marks


def overlay(folder, marks):
    from PIL import ImageDraw
    parts = []
    for page in range(4):
        image = Image.open(f'{folder}/p-{page:03d}.png').convert('L').convert('RGB')
        here = [m for m in marks if m[0] == page]
        for top in (False, True):
            group = [m for m in here if (m[3] < 1500) == top]
            left, up = min(m[2] for m in group) - 25, min(m[3] for m in group) - 25
            box = (int(left), int(up), int(left) + 300, int(max(m[3] for m in group)) + 25)
            part = image.crop(box).resize((1200, 4 * (box[3] - box[1])), 3)
            draw = ImageDraw.Draw(part)
            for _, square, x, y in group:
                u, v, r = 4 * (x - box[0] + 0.5), 4 * (y - box[1] + 0.5), 4 * (SIDE if square else RADIUS)
                (draw.rectangle if square else draw.ellipse)((u - r, v - r, u + r, v + r), outline=(0, 90, 255) if square else (255, 0, 0), width=2)
            parts.append(part)
    sheet = Image.new('RGB', (2420, sum(max(parts[i].height, parts[i + 1].height) + 20 for i in range(0, 8, 2))), 'white')
    v = 0
    for i in range(0, 8, 2):
        sheet.paste(parts[i], (0, v))
        sheet.paste(parts[i + 1], (1220, v))
        v += max(parts[i].height, parts[i + 1].height) + 20
    sheet.save(f'{folder}/overlay.png')


if __name__ == '__main__':
    readings, symbols = read(sys.argv[1])
    overlay(sys.argv[1], symbols)
    with open(f'{sys.argv[1]}/c3.json', 'w') as f:
        json.dump(readings, f, indent=1)
    for group, plots in readings.items():
        for name, points in plots.items():
            half = math.sqrt(sum((p['eye'] - p['fit'])**2 for p in points) / len(points) / 2)
            print(group, name, len(points), f'two readings differ, rms / sqrt 2: {half:.3f}; half a symbol: {RADIUS / 2 / UNIT:.3f}')
