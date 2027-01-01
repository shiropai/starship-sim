//! C132, before C138: the two sources of the LI-900 conductivity, both run
//! through one entry (review 2 of D-25, section 3.3; D-117). Report only, no
//! threshold: the numbers go to docs/findings/C132_li900_two_sources.md.
//!
//! A: NASA RP-1289 (air). B: Daryabeigi et al. 2011, Fig. 11 (nitrogen),
//! measured as k_e, the mean of k from the cold side T_B to the hot side T_H.
//! B needs k at one temperature: k = a + b T³ at each pressure (conduction and
//! radiation of a fibrous insulation), so
//!   k_e = a + b (T_H⁴ − T_B⁴) / (4 (T_H − T_B)),
//! a and b by least squares with the error bars as weights. Density and specific
//! heat are RP-1289's in both, so only the conductivity differs.
//!
//! Case: a slab under the surface temperature measured on STS-5 at FS877 (NASA
//! TM-88278, Fig. 20(a), a tile of the lower glove). The thickness is not
//! Starship's, which is not public: 25.4 mm is B's sample and 12.7 mm the depth of
//! the STS-1 thermocouple. The gas pressure in the tile was not measured, so it is
//! held at four constant values. Two backs that bound the steel behind a tile: one
//! that takes no heat, and one held at 300 K, through which the heat is added up.

use starship_core::thermo::tps::{BackBc, ConductivityTable, Layer, Material, Solver, Stack, SurfaceBc, Table1};

type Y = serde_yaml::Value;

const R_TO_K: f64 = 5.0 / 9.0;
const K_BTU: f64 = 1.730734666; // W/(m K) per Btu_IT/(ft h R)
const CP_BTU: f64 = 4186.8; // J/(kg K) per Btu_IT/(lbm R)
const RHO_LB: f64 = 16.01846337; // kg/m3 per lbm/ft3
const ATM: f64 = 101325.0;
const TORR: f64 = ATM / 760.0;
const START: f64 = 300.0; // K, the slab before the entry
const END: f64 = 3000.0; // s, the last reading

fn yaml(name: &str) -> Y {
    let path = format!("{}/../data/reference/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn nums(v: &Y) -> Vec<f64> {
    v.as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn f(v: &Y, key: &str) -> f64 {
    v[key].as_f64().unwrap()
}

/// Source A in SI.
fn rp1289() -> Material {
    let y = yaml("c132/rp1289_materials.yaml");
    let m = &y["materials"]["li900"];
    let kelvin = |v: &Y| nums(v).iter().map(|t| t * R_TO_K).collect::<Vec<_>>();
    let rows = m["k"]["rows"].as_sequence().unwrap();
    Material {
        rho: f(m, "rho_lbm_ft3") * RHO_LB,
        cp: Table1::new(kelvin(&m["cp"]["t_r"]), nums(&m["cp"]["cp"]).iter().map(|c| c * CP_BTU).collect()),
        k: ConductivityTable {
            t: kelvin(&m["k"]["t_r"]),
            p: nums(&m["k"]["p_atm"]).iter().map(|p| p * ATM).collect(),
            k: rows.iter().map(|r| nums(r).iter().map(|k| k * K_BTU).collect()).collect(),
        },
    }
}

/// Mean of T³ between the two sides.
fn mean_cube(tb: f64, th: f64) -> f64 {
    (th.powi(4) - tb.powi(4)) / (4.0 * (th - tb))
}

/// [pressure in torr, a, b, worst |fit − k_e| over its error bar] per pressure.
fn fits() -> Vec<[f64; 4]> {
    let tb = yaml("c132/li900_keff_plan.yaml")["points"]["cold_side"]["value_k"].as_f64().unwrap();
    let data = yaml("c132/li900_keff_daryabeigi2011.yaml");
    let points = data["points"].as_sequence().unwrap();
    [0.001, 1.0, 10.0, 100.0]
        .into_iter()
        .map(|p| {
            let mine: Vec<[f64; 3]> = points.iter().filter(|q| f(q, "p_torr") == p).map(|q| [mean_cube(tb, f(q, "t_h_k")), f(q, "k_e"), f(q, "bar_half")]).collect();
            assert!(mine.len() >= 4);
            let sum = |g: &dyn Fn(&[f64; 3]) -> f64| mine.iter().map(|q| g(q) / (q[2] * q[2])).sum::<f64>();
            let (w, x, y, xx, xy) = (sum(&|_| 1.0), sum(&|q| q[0]), sum(&|q| q[1]), sum(&|q| q[0] * q[0]), sum(&|q| q[0] * q[1]));
            let b = (w * xy - x * y) / (w * xx - x * x);
            let a = (y - b * x) / w;
            let worst = mine.iter().map(|q| (a + b * q[0] - q[1]).abs() / q[2]).fold(0.0, f64::max);
            [p, a, b, worst]
        })
        .collect()
}

/// Source B: its k(T, p) in the module's table, A's density and specific heat.
fn measured() -> Material {
    let fit = fits();
    let t: Vec<f64> = (0..=60).map(|i| 200.0 + 20.0 * i as f64).collect();
    let k = t.iter().map(|t| fit.iter().map(|x| x[1] + x[2] * t.powi(3)).collect()).collect();
    Material { k: ConductivityTable { t, p: fit.iter().map(|x| x[0] * TORR).collect(), k }, ..rp1289() }
}

/// (time [s], temperature [K]) of the surface.
fn surface() -> Vec<(f64, f64)> {
    let y = yaml("tps_validation/sts5_fs877_v09t9201_fig20a.yaml");
    let mut h = vec![(0.0, START)];
    h.extend(y["markers"].as_sequence().unwrap().iter().map(|m| (m[0].as_f64().unwrap(), (m[1].as_f64().unwrap() + 459.67) * R_TO_K)));
    assert!(h.windows(2).all(|w| w[1].0 > w[0].0));
    h
}

fn at(h: &[(f64, f64)], t: f64) -> f64 {
    let i = h.windows(2).position(|w| t < w[1].0).unwrap_or(h.len() - 2);
    let (a, b) = (h[i], h[i + 1]);
    a.1 + (t - a.0) * (b.1 - a.1) / (b.0 - a.0)
}

/// Highest temperature at the back [K] and heat through it [J/m²].
fn fly(m: &Material, thickness: f64, p: f64, back: BackBc, cells: usize, dt: f64) -> (f64, f64) {
    let h = surface();
    let mut s = Stack::new(vec![m.clone()], &[Layer::uniform(0, thickness, cells)], START);
    let solver = Solver { theta: 0.5, tol_k: 1e-9, max_iter: 50 };
    let (mut hottest, mut heat) = (START, 0.0);
    for i in 0..(END / dt) as usize {
        let step = s.try_step(dt, p, &SurfaceBc::Temperature(at(&h, (i as f64 + 0.5) * dt)), back, solver).unwrap();
        heat += step.back_out * dt;
        hottest = s.t[cells - 1].max(hottest);
    }
    (hottest, heat)
}

#[test]
fn c132_the_fit_gives_back_every_measured_point() {
    for [p, a, b, worst] in fits() {
        println!("C132 LI-900 B at {p} torr: k = {a:.5} + {b:.3e} T^3 W/(m K); worst point {worst:.2} of its error bar");
        assert!(a > 0.0 && b > 0.0 && worst < 1.0, "{p} torr");
    }
}

#[test]
fn c132_both_conductivities_through_one_entry() {
    let (a, b) = (rp1289(), measured());
    for thickness in [0.0127, 0.0254] {
        for torr in [0.001, 1.0, 10.0, 100.0] {
            let p = torr * TORR;
            let both = |back: BackBc, cells: usize, dt: f64| [fly(&a, thickness, p, back, cells, dt), fly(&b, thickness, p, back, cells, dt)];
            let (closed, cold) = (both(BackBc::Adiabatic, 32, 0.5), both(BackBc::Temperature(START), 32, 0.5));
            let (closed2, cold2) = (both(BackBc::Adiabatic, 64, 0.25), both(BackBc::Temperature(START), 64, 0.25));
            for i in 0..2 {
                assert!((closed[i].0 - closed2[i].0).abs() < 1.0 && (cold[i].1 / cold2[i].1 - 1.0).abs() < 2e-3, "not converged: {closed:?} {closed2:?} {cold:?} {cold2:?}");
            }
            println!(
                "C132 LI-900 {:.1} mm, {torr} torr: closed back A {:.0} K, B {:.0} K; heat through a 300 K back A {:.3}, B {:.3} MJ/m2, B/A {:.3}",
                thickness * 1e3, closed2[0].0, closed2[1].0, cold2[0].1 / 1e6, cold2[1].1 / 1e6, cold2[1].1 / cold2[0].1
            );
        }
    }
}
