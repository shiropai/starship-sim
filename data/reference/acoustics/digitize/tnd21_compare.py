"""Independent Python re-implementation of SP-8072 method 1 (Duet, D-49),
used to write ../tnd21_comparison.csv. Standard library only.
Run from data/reference/acoustics/digitize:  python3 tnd21_compare.py
C127_acoustics_eldred checks the Rust module reproduces the file to 0.05 dB."""
import csv, math, os
HERE = os.path.dirname(os.path.abspath(__file__)); REF = os.path.dirname(HERE)

def rows(name):
    with open(os.path.join(REF, name)) as f:
        return list(csv.reader(l for l in f if l.strip() and not l.startswith('#')))

F5 = [(float(a), float(b)) for a, b in rows('sp8072_fig5_spectrum.csv')[1:]]
F14 = [(float(a), float(b)) for a, b in rows('sp8072_fig14_source_location.csv')[1:]]
r10 = rows('sp8072_fig10_directivity.csv')
ST10 = [float(h[3:]) for h in r10[0][1:]]
F10 = {float(r[0]): [float(v) for v in r[1:]] for r in r10[1:]}

def interp(xs, ys, x):
    for i in range(len(xs) - 1):
        if xs[i] <= x <= xs[i + 1]:
            t = (x - xs[i]) / (xs[i + 1] - xs[i]); return ys[i] + t * (ys[i + 1] - ys[i])
    raise ValueError(x)

L = math.log10
def fig5(st): return interp([L(a) for a, _ in F5], [b for _, b in F5], L(st))
def fig14(st):
    st = min(max(st, F14[0][0]), F14[-1][0])
    return 10 ** interp([L(a) for a, _ in F14], [L(b) for _, b in F14], L(st))
def di(st, th):
    s = min(max(st, ST10[0]), ST10[-1]); ls = [L(v) for v in ST10]; ths = sorted(F10)
    return interp(ths, [interp(ls, F10[t], L(s)) for t in ths], th)

def predict(F, Ue, de, R, psi, bands):
    Lw = 10 * L(0.005 * F * Ue) + 120; out = []
    for f in bands:
        st = f * de / Ue; df = f * (2 ** (1 / 6) - 2 ** (-1 / 6))
        Lwb = fig5(st) + Lw - 10 * L(Ue / de) + 10 * L(df)
        x = fig14(st) * de
        px, py = R * math.cos(math.radians(psi)), R * math.sin(math.radians(psi))
        r = math.hypot(px - x, py); th = math.degrees(math.atan2(py, px - x))
        if th < 20: raise ValueError('theta below fig. 10')
        out.append(Lwb - 10 * L(r * r) - 11 + di(st, th))
    return out

def osum(v): return 10 * L(sum(10 ** (x / 10) for x in v))
LB, FT, PSI, IN2, PA = 4.4482216152605, 0.3048, 6894.757293168, 6.4516e-4, 14.7
t1 = {r[0]: r for r in rows('tnd21_table1_engines.csv')[1:]}
t2 = rows('tnd21_table2_spl_50ft.csv'); bands = [float(h[3:]) for h in t2[0][2:]]
lines = ["engine,azimuth_deg,measured_oaspl_db,predicted_oaspl_db,difference_db,predicted_with_ve_db,predicted_eff_0p5pct_db"]
for r in t2[1:]:
    e = t1[r[0]]; Ae = float(e[2]) * IN2; F = float(e[3]) * LB; pe = float(e[5]); Ve = float(e[6]) * FT
    mdot = (F - (pe - PA) * PSI * Ae) / Ve; de = math.sqrt(4 * Ae / math.pi); psi = float(r[1])
    try:
        p = osum(predict(F, F / mdot, de, 50 * FT, psi, bands)); pv = osum(predict(F, Ve, de, 50 * FT, psi, bands))
    except ValueError:
        continue
    m = osum([float(v) for v in r[2:]])
    lines.append(f"{r[0]},{int(psi)},{m:.2f},{p:.2f},{p - m:+.2f},{pv:.2f},{round(p, 2) - 10 * L(2):.2f}")
hdr = open(os.path.join(REF, 'tnd21_comparison.csv')).read().split('engine,')[0]
open(os.path.join(REF, 'tnd21_comparison.csv'), 'w').write(hdr + "\n".join(lines) + "\n")
print(len(lines) - 1, 'stations written')
