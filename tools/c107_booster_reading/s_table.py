"""Set S, NASA CR-120090: printed tables R79C1I (PDF p. 227) and R79C1J (PDF p. 228-229), clean body without grit, typed from the page. R79C1H ends
at 147 deg, more than 30 deg from tail first. Rows: alpha, C_N, C_m; the last row holds the printed gradients, a straight line through all six
rows, which check the digits. Four broken digits of C_m and one of a printed gradient were settled by that check: Mach .6 at 156.71 (print: -1.3..40),
Mach 1.2 at 151.38 (-1.6101 or -1.8101), Mach 3.48 at 164.77 (-.0385 or -.0585) and at 168.88 (-.4292 or -.4282), gradient of C_m at Mach 1.2 (.06164 or
.06184). The gradient of C_N at Mach 1.2, 171 to 188 deg, stays 1 % away from its rows, which are clear in print and are kept."""
REFERENCE, LENGTH, DIAMETER = 6.081, 10.394, 0.8
T = {
(.6, 227): '152.63 3.4641 -1.3052|156.71 2.7491 -1.3664|160.82 1.9678 -1.3485|164.94 1.3215 -1.2581|169.00 .7165 -.7445|160.80 1.9551 -1.3981|-.16897 .03000',
(.9, 227): '152.12 4.3020 -2.0498|156.41 3.1264 -1.0591|160.61 2.2979 -.5749|164.79 1.5841 -.1510|168.93 .9756 .2613|160.60 2.2706 -.5586|-.19531 .13186',
(1.2, 227): '151.38 6.6214 -1.8101|155.72 5.1199 -2.1543|160.14 3.3457 -2.4770|164.52 1.9766 -1.9084|168.78 1.0752 -1.1060|160.09 3.3699 -2.4214|-.32667 .03771',
(3.48, 227): '152.23 5.2406 1.7258|156.44 3.9491 1.2410|160.61 2.8051 .4926|164.77 1.8376 -.0585|168.88 1.0360 -.4282|160.60 2.8767 .5510|-.25281 -.13473',
(.6, 228): '171.55 .3732 -.2709|175.58 .1607 .2425|179.61 -.0213 -.1596|183.65 -.1633 -.1436|187.70 -.4296 .4671|179.58 -.0404 -.1440|-.04779 .02705',
(.9, 228): '171.52 .5300 .8228|175.59 .2150 .7233|179.61 -.0332 -.2657|183.65 -.2361 -.6915|187.72 -.6046 -.5117|179.59 -.0331 -.2347|-.06724 -.10080',
(1.2, 228): '171.41 .5760 -.4982|175.53 .2399 .0520|179.62 -.0187 .0463|183.72 -.2937 .1921|187.82 -.6108 .6952|179.60 -.0120 .0584|-.07161 .06164',
(1.96, 228): '171.38 .6018 -1.1173|175.50 .2755 -.6410|179.64 -.0332 .2384|183.79 -.3217 .9946|187.90 -.6710 1.5241|179.64 -.0282 .2477|-.07604 .16740',
(3.48, 229): '171.52 .4174 -.3849|175.57 .1731 -.2366|179.63 -.0065 .2225|183.70 -.2027 .6114|187.74 -.5231 .7448|179.62 .0019 .2048|-.05562 .07660',
}


def rows():
    for (mach, page), text in T.items():
        for line in text.split('|')[:-1]:
            yield (mach, page, *map(float, line.split()))


def gradients():
    """(Mach number, page, quantity, printed gradient, gradient of the typed rows)."""
    for (mach, page), text in T.items():
        *lines, printed = [tuple(map(float, line.split())) for line in text.split('|')]
        middle = sum(r[0] for r in lines) / len(lines)
        for i, name in ((1, 'C_N'), (2, 'C_m')):
            found = sum((r[0] - middle) * r[i] for r in lines) / sum((r[0] - middle)**2 for r in lines)
            yield mach, page, name, printed[i - 1], round(found, 5)


if __name__ == '__main__':
    print(sum(1 for _ in rows()), 'rows')
    for g in gradients():
        print(*g, '' if abs(g[3] - g[4]) < 5e-5 else 'DIFFERS')
