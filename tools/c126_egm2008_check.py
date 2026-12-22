#!/usr/bin/env python3
"""C126 (D-20): independent check of the EGM2008 geoid heights used for the
terrain, by harmonic synthesis of the official EGM2008 coefficients.

The terrain uses N from the PROJ grid us_nga_egm08_25.tif (computed with
GeographicLib). This script computes N on its own from the EGM2008 spherical
harmonic coefficients as distributed by ICGEM (EGM2008.gfc, Pavlis et al. 2012,
max degree 2190, tide free) and compares the two on a 5 x 5 lattice of points
(plus/minus 1 deg, step 0.5 deg) centred on the pad. Standard library only.

Formulas, all from F. Barthelmes, "Definition of Functionals of the Geopotential
and Their Calculation from Spherical Harmonic Models", GFZ Scientific Technical
Report STR09/02, revised edition, January 2013 (DOI 10.2312/GFZ.b103-0902-26),
the theory document of the ICGEM calculation service:
  eq. (108)  attraction potential W_a from fully normalised coefficients
  eq. (109)-(111)  disturbing potential T = W_a - U_a, coefficients rescaled to a
                   common GM and R; the C00 difference is the GM part of the
                   zero-degree term (ICGEM FAQ question 16)
  eq. (118)  pseudo height anomaly on the ellipsoid zeta_e = T(r_e) / gamma(r_e)
  eq. (121)-(124)  gravity |grad U| from the potential and the centrifugal term
  section 2.1 / eq. (11)  the normal potential is constant, U = U0, on the
                   reference ellipsoid (level ellipsoid)
The difference geoid height minus pseudo height anomaly (ICGEM FAQ eq. (23),
2 pi G rho H^2 / gamma) is below 1e-6 m at the pad (H < 1 m) and below 2 mm on
the lattice (H < 130 m); it is neglected and stated.

【推導】 parts, derived here and checked numerically rather than quoted:
  * the normal potential's zonal coefficients J2..J10 and U0 are fitted by least
    squares so that U is constant on the WGS84 ellipsoid (the definition in
    STR09/02 section 2.1); the fitted J2 is compared with the repository's
    J2 = 1.08263e-3 (rounded; the simulator used it until C104 part 2);
  * fully normalised associated Legendre functions by the standard forward
    column recursion, checked against closed forms of low degree and against
    numerical orthonormality;
  * geodetic to geocentric coordinates from the ellipse geometry.
Constants: WGS84 a and 1/f read from the GLO-30 tile's GeoKeys (GeogSemiMajorAxis,
GeogInvFlattening); GM and omega from data/earth.yaml (wgs84.gm,
wgs84.omega); model GM and R from the gfc header.

Usage: python3 tools/c126_egm2008_check.py --gfc EGM2008.gfc [--cache DIR] [--out FILE]
Writes <cache>/egm2008_check.json by default, outside the repository: the
coefficients' licence is 待查證, so the values derived from them are not
committed (supervisor ruling D-20-review-1, ruling 2). The C126 test reads the
file from there, or from $C126_EGM2008_CHECK, and reports the check as skipped
when it is absent.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c126_geotiff import GeoTiff  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Pass thresholds, fixed before the comparison was run (D-20 working notes).
LATTICE_RESIDUAL_MAX_M = 0.03
PAD_AGREEMENT_M = 0.03
J2_ROUNDED = 1.08263e-3
J2_REPO_TOL = 5e-9
# Zero-degree term (supervisor ruling D-20-review-1, ruling 1): the computed
# term must agree with the observed constant difference to within 0.03 m, else
# the difference is labelled 未解釋的系統差. Threshold set by the ruling.
ZERO_DEGREE_AGREEMENT_M = 0.03

# Potential of the geoid, W0 = 62636856.0 m2 s-2, uncertainty 0.5 m2 s-2
# ("zero tide" convention for geopotential quantities). Source: IERS
# Conventions (2010), IERS Technical Note No. 36, G. Petit and B. Luzum (eds.),
# Verlag des Bundesamts fuer Kartographie und Geodaesie, Frankfurt am Main
# 2010, chapter 1, Table 1.1 "IERS numerical standards", p. 18 (value from
# Groten 2004). File tn36_015.pdf from www.iers.org, read 2026-12-12,
# SHA-256 d0d601fecdb061b460608a9a7f87bd6cbc5d11ce59a7415f3c9125b67c3fe4b7.
W0_IERS2010 = 62636856.0
W0_IERS2010_SIGMA = 0.5


def sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for b in iter(lambda: fh.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def yaml_value(path: str, name: str = "vehicle.yaml") -> float:
    text = open(os.path.join(ROOT, "data", name), encoding="utf8").read()
    block, key = path.split(".")
    i = text.index(f"\n{block}:\n")
    m = re.compile(rf"^  {key}:\n    value: ([-+0-9.eE]+)", re.M).search(text, i)
    return float(m.group(1))


def read_gfc(path: str):
    header = {}
    coef: dict[tuple[int, int], tuple[float, float]] = {}
    with open(path, encoding="ascii") as fh:
        for line in fh:
            if line.startswith("end_of_head"):
                break
            parts = line.split()
            if len(parts) >= 2:
                header[parts[0]] = parts[1]
        for line in fh:
            if not line.startswith("gfc"):
                continue
            p = line.split()
            coef[(int(p[1]), int(p[2]))] = (float(p[3].replace("d", "e").replace("D", "e")),
                                            float(p[4].replace("d", "e").replace("D", "e")))
    return header, coef


def legendre_unnormalised(nmax: int, t: float) -> list[float]:
    """Legendre polynomials P_n(t), Bonnet recursion."""
    p = [1.0, t]
    for n in range(2, nmax + 1):
        p.append(((2 * n - 1) * t * p[n - 1] - (n - 1) * p[n - 2]) / n)
    return p


def legendre_dunnormalised(nmax: int, t: float, p: list[float]) -> list[float]:
    """dP_n/dt from (1 - t^2) P_n' = n (P_{n-1} - t P_n)."""
    d = [0.0]
    for n in range(1, nmax + 1):
        d.append(n * (p[n - 1] - t * p[n]) / (1.0 - t * t))
    return d


def normal_field(a: float, inv_f: float, gm: float, omega: float):
    """Fit U0 and J2..J10 so that U = GM/r (1 - sum J2n (a/r)^2n P2n) + w^2 r^2 cos^2/2
    is constant on the ellipsoid (STR09/02 section 2.1)."""
    f = 1.0 / inv_f
    b = a * (1.0 - f)
    rows, rhs = [], []
    for k in range(91):
        beta = math.radians(-90.0 + 2.0 * k)  # parametric latitude, points on the ellipse
        x, z = a * math.cos(beta), b * math.sin(beta)
        r = math.hypot(x, z)
        t = z / r
        p = legendre_unnormalised(10, t)
        # unknowns: U0, J2, J4, J6, J8, J10; equation: U0 + sum J2n gm/r (a/r)^2n P2n = gm/r + w^2 x^2/2
        row = [1.0] + [gm / r * (a / r) ** (2 * n) * p[2 * n] for n in range(1, 6)]
        rows.append(row)
        rhs.append(gm / r + 0.5 * omega * omega * x * x)
    # scale columns, solve normal equations by Gaussian elimination
    m = len(rows[0])
    scale = [max(abs(rw[j]) for rw in rows) for j in range(m)]
    A = [[sum(rw[i] / scale[i] * rw[j] / scale[j] for rw in rows) for j in range(m)] for i in range(m)]
    y = [sum(rw[i] / scale[i] * v for rw, v in zip(rows, rhs)) for i in range(m)]
    for i in range(m):
        piv = max(range(i, m), key=lambda k: abs(A[k][i]))
        A[i], A[piv] = A[piv], A[i]
        y[i], y[piv] = y[piv], y[i]
        for k in range(i + 1, m):
            fct = A[k][i] / A[i][i]
            for j in range(i, m):
                A[k][j] -= fct * A[i][j]
            y[k] -= fct * y[i]
    sol = [0.0] * m
    for i in reversed(range(m)):
        sol[i] = (y[i] - sum(A[i][j] * sol[j] for j in range(i + 1, m))) / A[i][i]
    sol = [s / sc for s, sc in zip(sol, scale)]
    resid = max(abs(sum(rw[j] * sol[j] for j in range(m)) - v) for rw, v in zip(rows, rhs))
    return {"U0": sol[0], "J": {2 * n: sol[n] for n in range(1, 6)}, "fit_residual_m2s2": resid}


def normal_gravity(a: float, gm: float, omega: float, J: dict, r: float, t: float) -> float:
    """|grad U| at (r, sin(geocentric lat) = t), STR09/02 eq. (121)-(124) with
    the zonal normal coefficients (no longitude dependence)."""
    nmax = max(J)
    p = legendre_unnormalised(nmax, t)
    dp = legendre_dunnormalised(nmax, t, p)
    c = math.sqrt(1.0 - t * t)
    ur = -gm / r ** 2
    uphi = 0.0
    for n, jn in J.items():
        ur += gm / r ** 2 * (n + 1) * jn * (a / r) ** n * p[n]
        uphi += -gm / r * jn * (a / r) ** n * dp[n] * c  # dP/dphi = dP/dt * cos(phi)
    ur += omega ** 2 * r * c * c
    uphi += -omega ** 2 * r * r * c * t
    return math.hypot(ur, uphi / r)


def geodetic_to_geocentric(lat: float, a: float, inv_f: float) -> tuple[float, float]:
    """(r, geocentric latitude) of the ellipsoid point (h = 0) at geodetic latitude lat."""
    f = 1.0 / inv_f
    e2 = f * (2.0 - f)
    s, c = math.sin(lat), math.cos(lat)
    nrad = a / math.sqrt(1.0 - e2 * s * s)
    x, z = nrad * c, nrad * (1.0 - e2) * s
    return math.hypot(x, z), math.atan2(z, x)


def synthesis(coef, nmax: int, r_model: float, t: float, r: float, lons: list[float]) -> list[float]:
    """sum_n (R/r)^n sum_m Pbar_nm(t) (C cos m lon + S sin m lon) for several longitudes
    at one latitude (STR09/02 eq. 108 without the GM/r factor)."""
    u = math.sqrt(1.0 - t * t)
    q = r_model / r
    qpow = [1.0]
    for n in range(1, nmax + 1):
        qpow.append(qpow[-1] * q)
    acc = [0.0] * len(lons)
    pmm = 1.0
    for m in range(0, nmax + 1):
        if m > 0:
            pmm *= u * math.sqrt((2 * m + 1) / (2 * m)) if m > 1 else u * math.sqrt(3.0)
        cosm = [math.cos(m * lo) for lo in lons]
        sinm = [math.sin(m * lo) for lo in lons]
        p2, p1 = 0.0, pmm
        for n in range(m, nmax + 1):
            if n == m:
                p = pmm
            elif n == m + 1:
                p = math.sqrt(2 * m + 3) * t * pmm
            else:
                anm = math.sqrt((2 * n - 1) * (2 * n + 1) / ((n - m) * (n + m)))
                bnm = math.sqrt((2 * n + 1) * (n + m - 1) * (n - m - 1) / ((n - m) * (n + m) * (2 * n - 3)))
                p = anm * t * p1 - bnm * p2
            if n > m:
                p2, p1 = p1, p
            cs = coef.get((n, m))
            if cs is None:
                continue
            w = qpow[n] * p
            for k in range(len(lons)):
                acc[k] += w * (cs[0] * cosm[k] + cs[1] * sinm[k])
    return acc


def check_legendre() -> tuple[float, float]:
    """Largest error of the recursion against closed forms, and of the numerical
    orthonormality integral (midpoint rule, 20000 steps; its own error is about 1e-5)."""
    err = 0.0
    for t in (-0.7, 0.1, 0.43837):
        u = math.sqrt(1 - t * t)
        closed = {(2, 0): math.sqrt(5) * (3 * t * t - 1) / 2,
                  (2, 1): math.sqrt(15) * t * u,
                  (2, 2): math.sqrt(15) / 2 * u * u,
                  (3, 0): math.sqrt(7) * (5 * t ** 3 - 3 * t) / 2,
                  (3, 3): math.sqrt(35 / 8) * u ** 3}
        for (n, m), v in closed.items():
            coef = {(n, m): (1.0, 0.0)}
            got = synthesis(coef, n, 1.0, t, 1.0, [0.0])[0]
            err = max(err, abs(got - v))
    closed_err, err = err, 0.0
    # orthonormality of Pbar_nm over t in [-1, 1]: integral of Pbar^2 dt = 2 (2 - delta_m0)^-1 ... use
    # (1/2) * integral Pbar_n0^2 dt = 1 for m = 0 (Gauss-Legendre by midpoint with fine step)
    for n in (10, 37):
        steps = 20000
        s = 0.0
        for k in range(steps):
            t = -1 + (k + 0.5) * 2 / steps
            v = synthesis({(n, 0): (1.0, 0.0)}, n, 1.0, t, 1.0, [0.0])[0]
            s += v * v * 2 / steps
        err = max(err, abs(s / 2 - 1.0))
    return closed_err, err


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--gfc", required=True)
    ap.add_argument("--cache", default=os.path.expanduser("~/.cache/starship-sim/c126"))
    ap.add_argument("--nmax", type=int, default=None)
    ap.add_argument("--out", default=None, help="default: <cache>/egm2008_check.json")
    args = ap.parse_args()

    tile = GeoTiff(os.path.join(args.cache, "Copernicus_DSM_COG_10_N25_00_W098_00_DEM.tif"))
    geo_doubles = tile.tags[34736]  # GeoDoubleParamsTag
    keys = {}
    d = tile.tags[34735]
    for k in range(d[3]):
        key, loc, cnt, val = d[4 + 4 * k: 8 + 4 * k]
        if loc == 34736:
            keys[key] = geo_doubles[val]
    a = keys[2057]       # GeogSemiMajorAxisGeoKey
    inv_f = keys[2059]   # GeogInvFlatteningGeoKey
    gm_u = yaml_value("wgs84.gm", "earth.yaml")
    omega = yaml_value("wgs84.omega", "earth.yaml")
    j2_repo = J2_ROUNDED

    leg_err = check_legendre()
    nf = normal_field(a, inv_f, gm_u, omega)

    header, coef = read_gfc(args.gfc)
    gm_w = float(header["earth_gravity_constant"].replace("D", "E"))
    r_w = float(header["radius"].replace("D", "E"))
    nmax = args.nmax or int(header["max_degree"])

    grid = GeoTiff(os.path.join(args.cache, "us_nga_egm08_25.tif"))
    pad_lon = yaml_value("launch_site.starbase_longitude")
    pad_lat = yaml_value("launch_site.starbase_latitude")
    offs = [-1.0, -0.5, 0.0, 0.5, 1.0]
    lons = [pad_lon + o for o in offs]
    points = []
    for o_lat in offs:
        lat = pad_lat + o_lat
        r, phic = geodetic_to_geocentric(math.radians(lat), a, inv_f)
        t = math.sin(phic)
        sums = synthesis(coef, nmax, r_w, t, r, [math.radians(x) for x in lons])
        # normal attraction potential at the same point
        p = legendre_unnormalised(10, t)
        ua = gm_u / r * (1.0 - sum(jn * (a / r) ** n * p[n] for n, jn in nf["J"].items()))
        gamma = normal_gravity(a, gm_u, omega, nf["J"], r, t)
        for lon, s in zip(lons, sums):
            wa = gm_w / r * s
            zeta = (wa - ua) / gamma
            n_grid = grid.bilinear(lon, lat)
            points.append({"lat_deg": lat, "lon_deg": lon, "n_synthesis_m": zeta,
                           "n_grid_m": n_grid, "difference_m": n_grid - zeta,
                           "gamma_ms2": gamma})
    diffs = [pt["difference_m"] for pt in points]
    mean = sum(diffs) / len(diffs)
    resid = max(abs(x - mean) for x in diffs)
    pad = points[len(points) // 2]
    gm_part = (gm_w - gm_u) / (pad["gamma_ms2"] * geodetic_to_geocentric(math.radians(pad_lat), a, inv_f)[0])
    # Zero-degree term N0 = (GM - GM0)/(R gamma) - (W0 - U0)/gamma (ruling 1).
    # The synthesis already contains the GM part through C00, so the grid minus
    # synthesis should equal the W0 - U0 part alone. U0 and gamma here come from
    # the normal field fitted to the WGS84 defining constants (STR09/02), not
    # read from NIMA TR8350.2, which could not be reached: 【推導】.
    w0_part = -(W0_IERS2010 - nf["U0"]) / pad["gamma_ms2"]
    zero_degree = {
        "w0_m2s2": W0_IERS2010, "w0_sigma_m2s2": W0_IERS2010_SIGMA,
        "u0_m2s2": nf["U0"], "gamma_pad_ms2": pad["gamma_ms2"],
        "gm_part_m": gm_part, "w0_u0_part_m": w0_part, "n0_m": gm_part + w0_part,
        "n0_sigma_from_w0_m": W0_IERS2010_SIGMA / pad["gamma_ms2"],
        "expected_grid_minus_synthesis_m": w0_part,
        "mean_minus_expected_m": mean - w0_part,
        "pad_minus_expected_m": pad["difference_m"] - w0_part,
        "n0_minus_mean_m": gm_part + w0_part - mean,
        "threshold_m": ZERO_DEGREE_AGREEMENT_M,
    }
    zero_degree["label"] = ("【推導】" if max(abs(zero_degree["mean_minus_expected_m"]),
                                         abs(zero_degree["pad_minus_expected_m"])) <= ZERO_DEGREE_AGREEMENT_M
                            else "未解釋的系統差")
    out = {
        "note": "Written by tools/c126_egm2008_check.py. N_synthesis: ICGEM convention (STR09/02 eq. 118; "
                "GM part of the zero-degree term included through C00, W0-U0 part not, ICGEM FAQ Q16/Q18).",
        "inputs": {"EGM2008.gfc": sha256(args.gfc),
                   "us_nga_egm08_25.tif": sha256(os.path.join(args.cache, "us_nga_egm08_25.tif"))},
        "constants": {"a_m": a, "inv_f": inv_f, "gm_wgs84": gm_u, "omega": omega,
                      "gm_egm2008": gm_w, "r_egm2008": r_w, "nmax": nmax},
        "normal_field": {"U0_m2s2": nf["U0"], "J": {str(k): v for k, v in nf["J"].items()},
                         "fit_residual_m2s2": nf["fit_residual_m2s2"],
                         "j2_repo": j2_repo, "j2_minus_repo": nf["J"][2] - j2_repo},
        "legendre_closed_form_max_error": leg_err[0],
        "legendre_orthonormality_max_error": leg_err[1],
        "thresholds": {"lattice_residual_max_m": LATTICE_RESIDUAL_MAX_M,
                       "pad_agreement_m": PAD_AGREEMENT_M, "j2_repo_tol": J2_REPO_TOL},
        "gm_part_of_zero_degree_term_m": gm_part,
        "points": points,
        "mean_difference_m": mean,
        "max_residual_after_mean_m": resid,
        "pad_difference_m": pad["difference_m"],
        "zero_degree_term": zero_degree,
    }
    out_path = args.out or os.path.join(args.cache, "egm2008_check.json")
    with open(out_path, "w", encoding="utf8") as fh:
        json.dump(out, fh, indent=2)
        fh.write("\n")
    print(json.dumps({k: out[k] for k in ("normal_field", "legendre_closed_form_max_error", "legendre_orthonormality_max_error",
                                          "gm_part_of_zero_degree_term_m", "mean_difference_m",
                                          "max_residual_after_mean_m", "pad_difference_m", "zero_degree_term")}, indent=2))


if __name__ == "__main__":
    main()
