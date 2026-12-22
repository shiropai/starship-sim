"""Independent Python re-implementation of SP-8072 method 1 (same as
tnd21_compare.py), used to write ../kenny2009_comparison.csv: prediction for
the RSRM at 50 s against Kenny et al. 2009 fig. 18. Standard library only.
Run from data/reference/acoustics/digitize:  python3 kenny2009_compare.py
C127_acoustics_eldred checks the Rust module reproduces the file to 0.05 dB.

Inputs (criterion and inputs pre-registered before any prediction, see
../README.md):
 - F_vac = 10.85 MN, mdot = 4130 kg/s at t = 50 s, read from Kenny fig. 2
   (RSRM vacuum thrust and total mass flow rate averaged over TEM-13, FVM-2,
   FSM-15; printed p. 3, PDF p. 8; 200 dpi page, 1 MN = 31.9 px,
   +-1.5 px = +-0.05 MN and +-20 kg/s);
 - D_e = 149.64 in (RSRM column, Table 1, Williams and Cannon, "Ares 1 First Stage
   Design, Development, Test, and Evaluation", NTRS 20070002016, PDF p. 3);
 - p_a = 101 325 Pa 【推導】 (no stand pressure given; the site is about
   1.5 km up, sensitivity with 85 kPa printed below);
 - F_SL = F_vac - p_a A_e, U_e = F_SL / mdot 【推導】 (effective velocity;
   U_e = F_vac / mdot reported as the other bound);
 - one nozzle; observer at r = 304 m and the fig. 18 angle from the nozzle
   exit; bands: contiguous one-third octaves (base-2) whose edges lie inside
   fig. 5 (St 0.002-5) 【推導】.
"""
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

def oaspl(F, Ue, de, R, psi):
    h = 2 ** (1 / 6); f = 0.002 * Ue / de * h; tot = 0.0
    Lw = 10 * L(0.005 * F * Ue) + 120
    while f * h <= 5 * Ue / de:
        st = f * de / Ue; df = f * (h - 1 / h)
        Lwb = fig5(st) + Lw - 10 * L(Ue / de) + 10 * L(df)
        x = fig14(st) * de
        px, py = R * math.cos(math.radians(psi)), R * math.sin(math.radians(psi))
        r = math.hypot(px - x, py); th = math.degrees(math.atan2(py, px - x))
        tot += 10 ** ((Lwb - 10 * L(r * r) - 11 + di(st, th)) / 10)
        f *= 2 ** (1 / 3)
    return 10 * L(tot)

F_VAC, MDOT, DE_IN, R = 10.85e6, 4130.0, 149.64, 304.0
DE = DE_IN * 0.0254; AE = math.pi * DE * DE / 4
def case(pa, vac=False):
    fsl = F_VAC - pa * AE
    return fsl, (F_VAC if vac else fsl) / MDOT
fsl, ue = case(101325.0); _, ue_vac = case(101325.0, True); fsl85, ue85 = case(85000.0)
lines = ["angle_deg,measured_oaspl_db,predicted_oaspl_db,difference_db,measured_labels_db,predicted_ue_vac_db,predicted_pa_85kpa_db,predicted_eff_0p5pct_db"]
n = 0
for r in rows('kenny2009_fig18_oaspl.csv')[1:]:
    psi, m, mb = float(r[0]), float(r[3]), float(r[4])
    try:
        p = oaspl(fsl, ue, DE, R, psi)
    except ValueError:  # theta < 20 deg at some band: outside fig. 10, not compared
        print(f"angle {psi} outside fig. 10 (theta < 20 deg), not compared"); continue
    pv = oaspl(fsl, ue_vac, DE, R, psi); p85 = oaspl(fsl85, ue85, DE, R, psi)
    n += abs(p - m) <= 4.0 + 0.2  # SP-8072 +-4 dB + fig. 18 reading uncertainty
    lines.append(f"{psi:.1f},{m:.1f},{p:.2f},{p - m:+.2f},{mb:.1f},{pv:.2f},{p85:.2f},{round(p, 2) - 10 * L(2):.2f}")
hdr = open(os.path.join(REF, 'kenny2009_comparison.csv')).read().split('angle_deg,')[0]
open(os.path.join(REF, 'kenny2009_comparison.csv'), 'w').write(hdr + "\n".join(lines) + "\n")
print(f"F_SL {fsl/1e6:.3f} MN, U_e {ue:.1f} m/s, U_e(vac) {ue_vac:.1f}; {n} of {len(lines)-1} within 4.2 dB")
