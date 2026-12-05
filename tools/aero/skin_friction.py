"""Average turbulent skin friction on a flat plate by the Van Driest (II)
method with the Karman-Schoenherr incompressible formula, exactly as in
Hopkins, NASA TN D-6945 (1972), NTRS 19730001588, eqs. (1) and (4)-(17),
pp. 2-3; adiabatic wall with recovery factor r = 0.88 (p. 3); viscosity
ratio from the Keyes formula, eq. (10).

Used for the C28 / ruling 17 cross-check: friction axial-force coefficient
C_A,f = C_F S_wet / S_ref of the Starship stack (body of revolution).
"""
import math


def karman_schoenherr(re_bar):
    """Solve 0.242 / sqrt(C) = log10(Re C) for C (eq. 1)."""
    c = 0.003
    for _ in range(100):
        f = 0.242 / math.sqrt(c) - math.log10(re_bar * c)
        df = -0.121 * c ** -1.5 - 1 / (c * math.log(10))
        c -= f / df
    return c


def keyes_ratio(te, tw):
    """mu_e / mu_w, eq. (10), T in K."""
    g = lambda t: 1 + 122 / t * 10 ** (-5 / t)
    return math.sqrt(te / tw) * g(tw) / g(te)


def van_driest_cf(mach, re_x, te, r=0.88, tw=None):
    """Average skin-friction coefficient C_F at edge Mach number `mach`,
    length Reynolds number `re_x`, edge temperature `te` [K]; adiabatic wall
    (T_w = T_e (1 + r m)) unless `tw` is given."""
    m = 0.2 * mach * mach
    if tw is None:
        tw = te * (1 + r * m)
    F = tw / te
    if mach > 1e-6:
        A = math.sqrt(r * m / F)
        B = (1 + r * m - F) / F
        den = math.sqrt(4 * A * A + B * B)
        alpha = (2 * A * A - B) / den
        beta = B / den
        fc = r * m / (math.asin(alpha) + math.asin(beta)) ** 2
    else:
        fc = ((1 + math.sqrt(F)) / 2) ** 2
    ftheta = keyes_ratio(te, tw)
    fx = ftheta / fc
    cf_bar = karman_schoenherr(fx * re_x)
    return cf_bar / fc


if __name__ == "__main__":
    # Check against the chart values of TN D-6945 is done in the C28 test.
    for M, re in ((0.0, 1e7), (2.0, 1e8), (5.0, 1e9)):
        print(M, re, van_driest_cf(M, re, 222.0))
