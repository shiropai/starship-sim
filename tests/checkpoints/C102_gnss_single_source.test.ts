// C102 — space-grade GNSS (spec §16.9, Duet D-05).
// Pass: every GNSS (navigation) sensor in data/sensors.yaml takes all of its
// GNSS numbers (update rate, position and velocity accuracy, usable altitude
// and speed) from one document, the L3Harris TruTrak-M HDA spec sheet L31349
// (Gemini G-06, read word for word by the supervisor in
// docs/gemini-review/G-06-review-1.md); each number is labelled analog with a
// reference system and a similarity statement; no sensor cites the OEM729.
//
// The datasheet numbers below are copied from G-06-review-1 ("核對紀錄"), not
// from sensors.yaml, so a value moved to another document fails here:
//   PVT 10 Hz; Position < 20 m; Velocity < 0.9 m/s; velocity > 10 km/s;
//   altitude up to 8000 km; TTFF cold <= 120 s (statistic not stated).
// sigma = a / sqrt 3 is the sensors.yaml rule for a bound with no statistic
// (GUM JCGM 100:2008 §4.3.7), noted in the file and in G-06-review-1 item 1.
//
// The audit must fail on a bad file: the "rejects" cases below change one
// parameter to another document, drop the analog label, drop the similarity
// statement, cite the OEM729 or move a value off the datasheet, and each must
// be reported (C95 pattern).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const DOC_ID = 'L3HARRIS_TRUTRAK_M_HDA';
// L31349 p. 1, as read by the supervisor (G-06-review-1).
const SHEET = { pvt_hz: 10, pos_m: 20, vel_m_s: 0.9, vmax_m_s: 10_000, alt_max_m: 8_000_000, ttff_cold_s: 120 };
const GNSS_PARAMS = ['sample_rate', 'range_min', 'range_max', 'noise_sigma'] as const;
// Any GNSS parameter a later change may add (cold start, reacquisition) must follow the same rule.
const OPTIONAL_GNSS_PARAMS = ['ttff_cold', 'cold_start', 'reacquisition'] as const;
const OEM729 = /OEM[\s_-]?729/i;

type Param = { value?: number; unit?: string; status?: string; sources?: string[]; reference_system?: string; similarity?: string; pages?: string };
type Sensor = { id: string; category: string; signal: string } & Record<string, unknown>;
type Doc = { sources: Record<string, { title?: string; url?: string; kind?: string }>; sensors: Sensor[] };

const raw = readFileSync(fileURLToPath(new URL('../../data/sensors.yaml', import.meta.url)), 'utf8');
const doc: Doc = parse(raw);

/** Expected datasheet value of each parameter, by signal. */
function expected(s: Sensor, k: string): number | null {
  const altitude = s.signal === 'nav.altitude';
  const speed = s.signal === 'nav.speed';
  if (k === 'sample_rate') return SHEET.pvt_hz;
  if (k === 'range_min') return 0;
  if (k === 'range_max') return altitude ? SHEET.alt_max_m : speed ? SHEET.vmax_m_s : null;
  if (k === 'noise_sigma') {
    const a = altitude ? SHEET.pos_m : speed ? SHEET.vel_m_s : null;
    return a === null ? null : Math.round((a / Math.sqrt(3)) * 100) / 100;
  }
  if (k === 'ttff_cold' || k === 'cold_start') return SHEET.ttff_cold_s;
  return null;
}

export function gnssProblems(d: Doc): string[] {
  const out: string[] = [];
  const src = d.sources[DOC_ID];
  if (!src) out.push(`source ${DOC_ID} missing`);
  else {
    if (!src.url?.startsWith('https://www.l3harris.com/')) out.push(`${DOC_ID}: URL is not the L3Harris spec sheet`);
    if (!/L31349/.test(src.title ?? '')) out.push(`${DOC_ID}: title does not name spec sheet L31349`);
    if (src.kind !== 'primary') out.push(`${DOC_ID}: kind must be primary`);
  }
  // OEM729: no source entry may describe it, and no sensor may cite such an entry.
  const oemIds = Object.entries(d.sources).filter(([id, s]) => OEM729.test(id) || OEM729.test(s.title ?? '') || OEM729.test(s.url ?? '')).map(([id]) => id);
  for (const id of oemIds) out.push(`source ${id} describes the OEM729`);
  const gnss = d.sensors.filter((s) => s.category === 'navigation');
  if (gnss.length === 0) out.push('no navigation sensors found');
  for (const s of d.sensors) {
    for (const [k, v] of Object.entries(s)) {
      const p = v as Param;
      for (const id of p?.sources ?? []) if (OEM729.test(id) || oemIds.includes(id)) out.push(`${s.id}.${k}: cites the OEM729 (${id})`);
    }
  }
  for (const s of gnss) {
    if (!['nav.altitude', 'nav.speed'].includes(s.signal)) out.push(`${s.id}: navigation signal ${s.signal} has no datasheet mapping`);
    const keys = [...GNSS_PARAMS, ...OPTIONAL_GNSS_PARAMS.filter((k) => k in s)];
    for (const k of keys) {
      const p = s[k] as Param | undefined;
      const at = `${s.id}.${k}`;
      if (!p || typeof p !== 'object') { out.push(`${at}: missing`); continue; }
      if (JSON.stringify(p.sources) !== JSON.stringify([DOC_ID])) out.push(`${at}: sources ${JSON.stringify(p.sources)} must be exactly [${DOC_ID}]`);
      if (p.status !== 'analog') out.push(`${at}: status ${p.status} must be analog`);
      if (!/TruTrak-M HDA/.test(p.reference_system ?? '') || !/L31349/.test(p.reference_system ?? '')) out.push(`${at}: reference_system must name the TruTrak-M HDA spec sheet L31349`);
      if (!/(同級真實硬體|same class)/i.test(p.similarity ?? '') || !/analog/i.test(p.similarity ?? '')) out.push(`${at}: similarity must state the same-class analog`);
      if (!/L31349 p\. 1/.test(p.pages ?? '')) out.push(`${at}: pages must cite L31349 p. 1`);
      const e = expected(s, k);
      if (e === null) out.push(`${at}: no datasheet value for this parameter`);
      else if (p.value !== e) out.push(`${at}: value ${p.value} is not the datasheet value ${e}`);
    }
  }
  return out;
}

const clone = (): Doc => parse(raw);
const first = (d: Doc) => d.sensors.find((s) => s.category === 'navigation')!;

describe('C102 GNSS numbers come from one space-grade document', () => {
  it('passes the single-document audit', () => {
    const gnss = doc.sensors.filter((s) => s.category === 'navigation');
    console.log(`C102: ${gnss.length} navigation sensors (${gnss.map((s) => s.id).join(', ')}), ${gnss.length * GNSS_PARAMS.length} GNSS parameters, all from ${DOC_ID}`);
    expect(gnssProblems(doc)).toEqual([]);
  });

  it('the OEM729 is cited 0 times', () => {
    let cites = 0;
    for (const s of doc.sensors) for (const v of Object.values(s)) for (const id of (v as Param)?.sources ?? []) if (OEM729.test(id) || OEM729.test(doc.sources[id]?.title ?? '') || OEM729.test(doc.sources[id]?.url ?? '')) cites++;
    expect(cites).toBe(0);
    expect(Object.keys(doc.sources).filter((id) => OEM729.test(id) || OEM729.test(doc.sources[id].title ?? '') || OEM729.test(doc.sources[id].url ?? ''))).toEqual([]);
  });

  const cases: [string, (d: Doc) => void][] = [
    ['a parameter moved to another document', (d) => { (first(d).noise_sigma as Param).sources = ['NOVATEL_LN200']; }],
    ['a second document added beside the datasheet', (d) => { (first(d).sample_rate as Param).sources = [DOC_ID, 'NOVATEL_ISA100C']; }],
    ['the analog label removed', (d) => { (first(d).range_max as Param).status = 'sourced'; }],
    ['the similarity statement removed', (d) => { delete (first(d).sample_rate as Param).similarity; }],
    ['the reference system removed', (d) => { delete (first(d).noise_sigma as Param).reference_system; }],
    ['an OEM729 source cited', (d) => { d.sources.NOVATEL_OEM729 = { title: 'NovAtel OEM729 product sheet', url: 'https://novatel.com/x', kind: 'primary' }; (first(d).range_max as Param).sources = ['NOVATEL_OEM729']; }],
    ['the commercial 600 m/s limit back in place', (d) => { const s = d.sensors.find((x) => x.signal === 'nav.speed')!; (s.range_max as Param).value = 600; }],
    ['sigma taken as the bound itself', (d) => { (first(d).noise_sigma as Param).value = 20; }],
    ['a cold-start time from another document', (d) => { (first(d) as Record<string, unknown>).ttff_cold = { value: 50, unit: 's', status: 'analog', sources: ['NOVATEL_LN200'] }; }],
    ['the datasheet source renamed away', (d) => { d.sources[DOC_ID].title = 'Some other GNSS receiver'; }],
  ];
  it.each(cases)('rejects %s', (_n, change) => {
    const d = clone();
    change(d);
    expect(gnssProblems(d).length).toBeGreaterThan(0);
  });
});
