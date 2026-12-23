// C79 / C140 — sensor specification records (spec §16.9 C79, C140; Duet D-22).
// Records: data/reference/sensors/c79_c140_records.yaml. data/sensors.yaml and the
// program are not changed by D-22 (writing the values in is D-23).
// Pass (fixed before the records were written):
//  (1) every parameter of data/sensors.yaml whose status is not sourced, analog or
//      derived has exactly one c79 record, leaving out the GNSS navigation sensors
//      (D-05 / C102) and the per-sensor `basis` blocks; no record names a
//      parameter that is not open;
//  (2) each record's current status, value, placeholder and unit equal sensors.yaml;
//  (3) a number appears only with verdict analog or derived; unverified and
//      primary_cited_not_yet_read records have no number and a dated search_log;
//      analog needs similarity and a source with pages, derived a formula and inputs;
//  (4) every source has title, publisher, date and an https url; every input names
//      a listed source or an existing sensors.yaml path, with a page, and an
//      in-file input repeats the sensors.yaml value;
//  (5) every analog states 同級真實硬體 and that it is not a claim about SpaceX;
//  (6) C140 items: one IMU data sheet covering every IMU sensor, a thermocouple
//      record covering every temperature sensor, a level record covering every
//      level sensor, and the SLS / Orion / Shuttle search log;
//  (7) every number is recomputed: dynamic-pressure noise rho v sigma_v (0.05 Pa),
//      its rate equal to the navigation rate, its lower range 0; the IMU candidates
//      from the one data sheet (range x g0, white noise ARW/60 sqrt(f), VRW/60
//      sqrt(f), relative 1e-5) with the same conversion checked against the values
//      sensors.yaml already holds; the level noise a/sqrt(3) (1e-5).
// D-23 (integration, written after D-22): a record whose parameter is no longer
// open must have been written into sensors.yaml: there the parameter has the
// record's verdict as status, the record's candidate value and unit, and a note
// or method citing D-23 (rules 1 and 2); every IMU sensor holds the one data
// sheet's candidates and every level sensor the level candidate (rule 7,
// relative 1e-5, replacing the check of the earlier LN-200 / ISA-100C values).
// D-83 (review D-83-1, rulings 2 and 3): the IMU is the STIM377H (TS1673 rev.6),
// record item imu_stim377h_rev6. Rule 6 asks for exactly one IMU item in use,
// covering every IMU sensor, and keeps the D-22 HG1700 item marked unused and
// superseded by it. Rule 7 recomputes every IMU item's candidates from its own
// spec and binds sensors.yaml to the item in use only, now also the bias fields:
// turn-on = run-run (gyro) or 1-year stability (accelerometer), bias instability
// and the 600 s Allan deviation converted to the sensor unit, and the rate random
// walk upper bound K = sigma(600 s)/sqrt(600/3) (IEEE Std 952-1997 Annex C);
// a K derived from the bias instability (the Allan minimum) is rejected.
// Each rule is also run on a broken copy of the records, which it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const records = () => read('data/reference/sensors/c79_c140_records.yaml');
const catalog = read('data/sensors.yaml');
const sensors = catalog.sensors as Obj[];
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

const OK = new Set(['sourced', 'analog', 'derived']);
const NUMBERED = new Set(['analog', 'derived']);
const VERDICTS = new Set([...NUMBERED, 'unverified', 'primary_cited_not_yet_read']);
const G0 = 9.80665; // standard gravity, m/s^2 (sensors.yaml notes use the same value)

const byId = new Map(sensors.map((s) => [s.id as string, s]));
/** "sensors.<id>.<key>[.<key>...]" in data/sensors.yaml. */
function atSensor(path: string): unknown {
  const [head, id, ...rest] = path.split('.');
  if (head !== 'sensors') return undefined;
  return rest.reduce<unknown>((o, k) => (isObj(o) ? o[k] : undefined), byId.get(id));
}
const valueAt = (path: string) => {
  const n = atSensor(path);
  return isObj(n) && 'value' in n ? n.value : n;
};

function openParams(): string[] {
  const out: string[] = [];
  for (const s of sensors) {
    if (s.category === 'navigation') continue;
    for (const [k, v] of Object.entries(s)) {
      if (k === 'basis' || !isObj(v) || !('status' in v)) continue;
      if (!OK.has(v.status as string)) out.push(`${s.id}.${k}`);
    }
  }
  return out;
}

const c79 = (d: Obj) => (d.c79 as Obj[]) ?? [];
const c140 = (d: Obj) => (d.c140 as Obj[]) ?? [];
const key = (r: Obj) => `${r.sensor}.${r.param}`;
const all = (d: Obj) => [...c79(d), ...c140(d)];

/** D-23: errors if the record was not written into sensors.yaml as recorded. */
function integrationErrors(r: Obj): string[] {
  const n = atSensor(`sensors.${key(r)}`);
  if (!isObj(n)) return [`${key(r)}: not in sensors.yaml`];
  const e: string[] = [];
  if (!NUMBERED.has(r.verdict as string)) e.push(`${key(r)}: not an open parameter, and a ${r.verdict} record has no value to write`);
  if (n.status !== r.verdict) e.push(`${key(r)}: written as ${n.status}, record says ${r.verdict}`);
  const c = isObj(r.candidate) ? r.candidate : {};
  if (n.value !== c.value || n.unit !== c.unit) e.push(`${key(r)}: written ${n.value} ${n.unit}, record ${c.value} ${c.unit}`);
  if (!/D-23/.test(`${n.note ?? ''} ${n.method ?? ''}`)) e.push(`${key(r)}: written value does not cite D-23`);
  return e;
}

function rule1(d: Obj): string[] {
  const e: string[] = [];
  const want = openParams();
  const have = c79(d).map(key);
  for (const p of want) if (have.filter((x) => x === p).length !== 1) e.push(`${p}: ${have.filter((x) => x === p).length} records`);
  for (const r of c79(d)) if (!want.includes(key(r))) e.push(...integrationErrors(r));
  return e;
}

function rule2(d: Obj): string[] {
  const e: string[] = [];
  const open = openParams();
  for (const r of c79(d)) {
    if (!open.includes(key(r))) { e.push(...integrationErrors(r)); continue; }
    const n = atSensor(`sensors.${key(r)}`);
    if (!isObj(n)) { e.push(`${key(r)}: not in sensors.yaml`); continue; }
    if (n.status !== r.current_status) e.push(`${key(r)}: status ${r.current_status} vs ${n.status}`);
    if ((n.value ?? null) !== (r.current_value ?? null)) e.push(`${key(r)}: value ${r.current_value} vs ${n.value}`);
    if ((n.placeholder ?? null) !== (r.placeholder ?? null)) e.push(`${key(r)}: placeholder ${r.placeholder} vs ${n.placeholder}`);
    if (n.unit !== r.unit) e.push(`${key(r)}: unit ${r.unit} vs ${n.unit}`);
  }
  return e;
}

const hasNumber = (r: Obj) =>
  (isObj(r.candidate) && typeof r.candidate.value === 'number') ||
  (isObj(r.candidates) && Object.values(r.candidates).some((c) => isObj(c) && typeof c.value === 'number'));

function rule3(d: Obj): string[] {
  const e: string[] = [];
  for (const r of all(d)) {
    const name = (r.item as string) ?? key(r);
    const v = r.verdict as string;
    if (!VERDICTS.has(v)) { e.push(`${name}: verdict ${v}`); continue; }
    if (NUMBERED.has(v) && !hasNumber(r)) e.push(`${name}: ${v} without a number`);
    if (!NUMBERED.has(v)) {
      if (hasNumber(r) || r.candidate !== null) e.push(`${name}: ${v} must have candidate null`);
      if (!(typeof r.search_log === 'string' && /2026-\d\d-\d\d/.test(r.search_log) && r.search_log.length > 80)) e.push(`${name}: no dated search_log`);
    }
    if (v === 'analog') {
      if (!(typeof r.similarity === 'string' && r.similarity.length > 0)) e.push(`${name}: analog without similarity`);
      if (!(typeof r.source === 'string' && typeof r.pages === 'string' && r.pages.length > 0)) e.push(`${name}: analog without source and pages`);
    }
    if (v === 'derived' && !(typeof r.formula === 'string' && Array.isArray(r.inputs) && r.inputs.length > 0)) e.push(`${name}: derived without formula/inputs`);
  }
  return e;
}

function rule4(d: Obj): string[] {
  const e: string[] = [];
  const src = (d.sources ?? {}) as Obj;
  for (const [k, s] of Object.entries(src)) {
    if (!isObj(s)) { e.push(`${k}: not an object`); continue; }
    for (const f of ['title', 'publisher']) if (!(typeof s[f] === 'string' && (s[f] as string).length > 0)) e.push(`${k}: no ${f}`);
    if (s.date === undefined || s.date === null || String(s.date).length === 0) e.push(`${k}: no date`);
    if (!(typeof s.url === 'string' && s.url.startsWith('https://'))) e.push(`${k}: url not https`);
  }
  for (const r of all(d)) {
    const name = (r.item as string) ?? key(r);
    if (typeof r.source === 'string' && !(r.source in src)) e.push(`${name}: unknown source ${r.source}`);
    for (const i of (r.inputs as Obj[] | undefined) ?? []) {
      if (!(typeof i.pages === 'string' && i.pages.length > 0)) e.push(`${name}/${i.name}: no page`);
      if (i.source === 'in_file') {
        const at = atSensor(String(i.path));
        if (at === undefined) e.push(`${name}/${i.name}: path ${i.path} not in sensors.yaml`);
        else if (i.value !== null && valueAt(String(i.path)) !== i.value) e.push(`${name}/${i.name}: ${i.value} vs sensors.yaml ${valueAt(String(i.path))}`);
      } else if (!(String(i.source) in src)) e.push(`${name}/${i.name}: unknown source ${i.source}`);
    }
  }
  return e;
}

function rule5(d: Obj): string[] {
  const e: string[] = [];
  for (const r of all(d).filter((r) => r.verdict === 'analog')) {
    const s = String(r.similarity);
    if (!s.includes('同級真實硬體')) e.push(`${r.item ?? key(r)}: analog without 同級真實硬體`);
    if (!/not a claim/.test(s)) e.push(`${r.item ?? key(r)}: analog without the not-a-claim statement`);
  }
  return e;
}

const item = (d: Obj, name: string) => c140(d).find((r) => r.item === name);
const idsOf = (cats: string[]) => sensors.filter((s) => cats.includes(s.category as string)).map((s) => s.id as string).sort();

function rule6(d: Obj): string[] {
  const e: string[] = [];
  const want: [string, string[] | null][] = [
    ['imu_stim377h_rev6', ['acceleration', 'angular_rate']],
    ['imu_single_data_sheet', ['acceleration', 'angular_rate']],
    ['thermocouples', ['temperature']],
    ['level_gauges', ['level']],
    ['sls_orion_shuttle_search_log', null],
  ];
  for (const [name, cats] of want) {
    const r = item(d, name);
    if (!r) { e.push(`${name}: missing`); continue; }
    if (cats) {
      const got = ((r.sensors as string[]) ?? []).slice().sort();
      if (JSON.stringify(got) !== JSON.stringify(idsOf(cats))) e.push(`${name}: covers ${got.join(',')} vs ${idsOf(cats).join(',')}`);
    }
  }
  for (const imu of imuItems(d)) if (imu.verdict === 'analog' && typeof imu.source !== 'string') e.push(`${imu.item}: not one source`);
  // D-83: exactly one IMU item in use (the STIM377H); the HG1700 item is kept, unused.
  const used = imuItems(d).filter((r) => r.in_use === true).map((r) => r.item);
  if (JSON.stringify(used) !== JSON.stringify(['imu_stim377h_rev6'])) e.push(`imu items in use: ${used.join(',') || 'none'}`);
  const old = item(d, 'imu_single_data_sheet');
  if (old && !(old.in_use === false && old.superseded_by === 'imu_stim377h_rev6')) e.push('imu_single_data_sheet: not marked unused and superseded');
  return e;
}

const rel = (a: number, b: number) => Math.abs(a / b - 1);
const imuItems = (d: Obj) => c140(d).filter((r) => /^imu_/.test(String(r.item)));
/** Allan deviation sigma(tau) = K sqrt(tau/3) at tau = 600 s (IEEE Std 952-1997 Annex C). */
const RRW_DIV = Math.sqrt(600 / 3);
function rule7(d: Obj): string[] {
  const e: string[] = [];
  const rec = (s: string, p: string) => c79(d).find((r) => r.sensor === s && r.param === p);
  const cand = (r: Obj | undefined) => (r && isObj(r.candidate) ? (r.candidate.value as number) : NaN);
  const inp = (r: Obj, n: string) => ((r.inputs as Obj[]).find((i) => i.name === n) ?? {}).value as number;

  const qn = rec('ss_dynamic_pressure', 'noise_sigma');
  if (qn && qn.verdict === 'derived') {
    const q = inp(qn, 'rho') * inp(qn, 'v') * inp(qn, 'sigma_v');
    if (Math.abs(cand(qn) - q) > 0.05) e.push(`q noise ${cand(qn)} vs rho v sigma_v ${q.toFixed(3)}`);
  }
  const qr = rec('ss_dynamic_pressure', 'sample_rate');
  if (qr && qr.verdict === 'derived' && cand(qr) !== valueAt('sensors.ss_nav_speed.sample_rate')) e.push('q rate is not the navigation rate');
  const q0 = rec('ss_dynamic_pressure', 'range_min');
  if (q0 && q0.verdict === 'derived' && cand(q0) !== 0) e.push('q range_min is not 0');

  for (const imu of imuItems(d).filter((r) => r.verdict === 'analog')) {
    const sp = imu.spec as Record<string, Obj>;
    const c = imu.candidates as Record<string, Obj>;
    const f = sp.rate.value as number;
    const want: Record<string, number> = {
      sample_rate: f,
      gyro_range_min: -(sp.gyro_range.value as number),
      gyro_range_max: sp.gyro_range.value as number,
      gyro_noise_sigma: ((sp.arw.value as number) / 60) * Math.sqrt(f),
      accel_range_min: -(sp.accel_range_g.value as number) * G0,
      accel_range_max: (sp.accel_range_g.value as number) * G0,
      accel_noise_sigma: ((sp.vrw.value as number) / 60) * Math.sqrt(f),
    };
    // D-83: bias terms where the item's data sheet gives them (deg/h -> deg/s, mg -> m/s^2).
    if (sp.gyro_bias_run_run) {
      want.gyro_bias_turn_on = (sp.gyro_bias_run_run.value as number) / 3600;
      want.gyro_bias_instability = (sp.gyro_bias_instability.value as number) / 3600;
      want.gyro_bias_allan_600s = (sp.gyro_allan_600s.value as number) / 3600;
      want.gyro_bias_random_walk = want.gyro_bias_allan_600s / RRW_DIV;
      want.accel_bias_turn_on = (sp.accel_bias_1yr.value as number) * 1e-3 * G0;
      want.accel_bias_instability = (sp.accel_bias_instability.value as number) * 1e-3 * G0;
      want.accel_bias_allan_600s = (sp.accel_allan_600s.value as number) * 1e-3 * G0;
      want.accel_bias_random_walk = want.accel_bias_allan_600s / RRW_DIV;
    }
    for (const [k, v] of Object.entries(want)) {
      const got = c[k]?.value as number;
      if (!(typeof got === 'number' && rel(got, v) < 1e-5)) e.push(`${imu.item} ${k}: ${got} vs ${v}`);
    }
  }
  // D-23 / D-83: sensors.yaml holds the in-use data sheet's candidates for every IMU sensor.
  for (const imu of imuItems(d).filter((r) => r.verdict === 'analog' && r.in_use === true)) {
    const c = imu.candidates as Record<string, Obj>;
    for (const id of (imu.sensors as string[]) ?? []) {
      const pre = byId.get(id)?.category === 'angular_rate' ? 'gyro' : 'accel';
      const pairs: [string, string][] = [['sample_rate', 'sample_rate'], ['range_min', `${pre}_range_min`], ['range_max', `${pre}_range_max`], ['noise_sigma', `${pre}_noise_sigma`]];
      for (const b of ['turn_on', 'instability', 'allan_600s', 'random_walk']) if (c[`${pre}_bias_${b}`]) pairs.push([`bias_${b}`, `${pre}_bias_${b}`]);
      for (const [p, k] of pairs) {
        const now = valueAt(`sensors.${id}.${p}`) as number;
        const want = c[k]?.value as number;
        if (!(typeof now === 'number' && typeof want === 'number' && rel(now, want) < 1e-5)) e.push(`imu integration ${id}.${p}: sensors.yaml ${now} vs candidate ${want}`);
      }
      // The bound comes from the sensor's own 600 s Allan value.
      const rw = atSensor(`sensors.${id}.bias_random_walk`) as Obj | undefined;
      const idx = sensors.findIndex((s) => s.id === id);
      if (c[`${pre}_bias_random_walk`] && !(rw && rw.upper_bound_from === `sensors[${idx}].bias_allan_600s`)) e.push(`imu integration ${id}.bias_random_walk: not bounded from its bias_allan_600s`);
    }
  }

  const lv = item(d, 'level_gauges');
  if (lv && lv.verdict === 'analog') {
    const got = ((lv.candidates as Record<string, Obj>).noise_sigma?.value) as number;
    if (!(typeof got === 'number' && rel(got, 1 / Math.sqrt(3)) < 1e-5)) e.push(`level noise ${got} vs 1/sqrt(3)`);
    // D-23: every level sensor holds the candidate.
    for (const id of (lv.sensors as string[]) ?? []) {
      const now = valueAt(`sensors.${id}.noise_sigma`) as number;
      if (!(typeof now === 'number' && rel(now, got) < 1e-5)) e.push(`level integration ${id}: sensors.yaml ${now} vs candidate ${got}`);
    }
  }
  return e;
}

const RULES: [string, (d: Obj) => string[]][] = [
  ['coverage of open parameters', rule1],
  ['status, value and unit match', rule2],
  ['numbers only where sourced', rule3],
  ['sources, pages and in-file inputs', rule4],
  ['analogs are not claims about SpaceX', rule5],
  ['C140 items', rule6],
  ['numbers recomputed', rule7],
];

describe('C79 / C140 sensor records (D-22)', () => {
  it('there are open parameters to record', () => {
    expect(openParams().length).toBeGreaterThan(0);
  });

  for (const [name, f] of RULES) {
    it(`rule: ${name}`, () => {
      expect(f(records())).toEqual([]);
    });
  }

  it('each rule rejects a broken copy', () => {
    const base = records();
    const r79 = (d: Obj, s: string, p: string) => c79(d).find((r) => r.sensor === s && r.param === p)!;
    const breaks: [(d: Obj) => string[], (d: Obj) => void][] = [
      [rule1, (d) => { d.c79 = c79(d).filter((r) => key(r) !== 'sh_ch4_level.sample_rate'); }],
      [rule1, (d) => { c79(d).push({ ...clone(r79(d, 'sh_lox_level', 'sample_rate')), param: 'noise_sigma' }); }],
      [rule2, (d) => { r79(d, 'sh_gridfin_angle', 'sample_rate').current_value = 25; }],
      [rule2, (d) => { r79(d, 'ss_dynamic_pressure', 'range_max').placeholder = 50000; }],
      // D-23 integration: the written value must be the record's.
      [rule1, (d) => { (r79(d, 'ss_dynamic_pressure', 'range_min').candidate as Obj).value = 1; }],
      [rule2, (d) => { r79(d, 'ss_dynamic_pressure', 'range_min').verdict = 'analog'; }],
      [rule3, (d) => { r79(d, 'sh_gridfin_angle', 'sample_rate').candidate = { value: 25, unit: 'Hz' }; }],
      [rule3, (d) => { r79(d, 'sh_lox_level', 'sample_rate').search_log = 'none found'; }],
      [rule3, (d) => { delete item(d, 'level_gauges')!.pages; }],
      [rule4, (d) => { ((r79(d, 'ss_dynamic_pressure', 'noise_sigma').inputs as Obj[])[0]).pages = ''; }],
      [rule4, (d) => { ((r79(d, 'ss_dynamic_pressure', 'noise_sigma').inputs as Obj[])[1]).value = 320; }],
      [rule4, (d) => { ((d.sources as Obj).NASA_CR190763 as Obj).url = 'http://ntrs.nasa.gov/citations/19940012048'; }],
      [rule5, (d) => { item(d, 'imu_single_data_sheet')!.similarity = 'A navigation-grade IMU like the one SpaceX flies.'; }],
      [rule6, (d) => { item(d, 'thermocouples')!.sensors = ['sh_center_engine_opb_temp']; }],
      [rule6, (d) => { d.c140 = c140(d).filter((r) => r.item !== 'sls_orion_shuttle_search_log'); }],
      [rule7, (d) => { (r79(d, 'ss_dynamic_pressure', 'noise_sigma').candidate as Obj).value = 95; }],
      [rule7, (d) => { ((item(d, 'imu_single_data_sheet')!.candidates as Obj).gyro_noise_sigma as Obj).value = 0.0165; }],
      [rule7, (d) => { ((item(d, 'imu_single_data_sheet')!.candidates as Obj).accel_range_max as Obj).value = 392.266; }],
      [rule7, (d) => { ((item(d, 'level_gauges')!.candidates as Obj).noise_sigma as Obj).value = 0.0577; }],
      // D-83: two IMU items in use; the old item not marked superseded.
      [rule6, (d) => { item(d, 'imu_single_data_sheet')!.in_use = true; }],
      [rule6, (d) => { delete item(d, 'imu_single_data_sheet')!.superseded_by; }],
      // D-83: a rate random walk derived from the bias instability (Allan minimum), not the 600 s value.
      [rule7, (d) => { ((item(d, 'imu_stim377h_rev6')!.candidates as Obj).gyro_bias_random_walk as Obj).value = 0.3 / 3600 / Math.sqrt(200); }],
      // D-83: the rev.4 accelerometer bias (1.5 mg) in place of rev.6 (1.9 mg).
      [rule7, (d) => { ((item(d, 'imu_stim377h_rev6')!.candidates as Obj).accel_bias_turn_on as Obj).value = 1.5e-3 * G0; }],
      // D-83: the HG1700 rate (100 Hz) in the STIM377H item.
      [rule7, (d) => { ((item(d, 'imu_stim377h_rev6')!.candidates as Obj).sample_rate as Obj).value = 100; }],
    ];
    for (const [f, br] of breaks) {
      const d = clone(base);
      br(d);
      expect(f(d).length, `${f.name} accepted a broken copy`).toBeGreaterThan(0);
    }
  });

  it('report: verdict counts', () => {
    const n: Record<string, number> = {};
    for (const r of all(records())) n[r.verdict as string] = (n[r.verdict as string] ?? 0) + 1;
    console.log('C79/C140 verdicts:', JSON.stringify(n));
  });
});
