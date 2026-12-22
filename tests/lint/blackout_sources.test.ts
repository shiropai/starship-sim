// D-73 (C137 data): audit of data/reference/blackout/sources.yaml, the sources
// for reentry communications and plasma blackout that D-17 relies on.
// Pass: every document has an https URL, title, publisher, date, location and
// how it was read (PDFs also bytes, sha256 and an NTRS id that matches the
// URL); reports only downloaded carry no number; the ft-to-m factor is
// recomputed from the report's own pair; every number recorded for RAM C-I and
// RAM C-II appears in its quote, and every ft/km pair agrees with that factor
// to the printed precision; Table IV is ordered (attenuation above blackout
// above emergence) and agrees with the report's summary sentences and its
// C-band beacon sentence; the critical-density f^2 check is recomputed; the
// SpaceX flight entries point at read pages, mark V3 only from Flight 12 on,
// and carry either a quote with Starlink in it or a search log; webcast
// interruptions and GNSS are unverified with a search log and no number.
// Each audit has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/blackout/sources.yaml'), 'utf8'));
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

// The report writes numbers of five or more digits with a space every three
// digits ("25 165", "750 000") and shorter ones plain ("7620").
function fmt(n: number): string {
  const s = String(n);
  if (!Number.isInteger(n) || Math.abs(n) < 10000) return s;
  return s.replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
}
function sci(n: number): string {
  const e = Math.floor(Math.log10(n));
  const m = Number((n / 10 ** e).toPrecision(2));
  return `${m} X 10^${e}`;
}
const has = (quote: unknown, n: number) => String(quote).includes(fmt(n));

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  if (!docs || Object.keys(docs).length === 0) errs.push('no documents');
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'location', 'read_how']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.format === 'pdf' || /\.pdf$/i.test(String(d.url))) {
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) errs.push(`${id}: pdf without sha256`);
      if (!(Number(d.bytes) > 0)) errs.push(`${id}: pdf without bytes`);
      if (!d.ntrs_id || !String(d.url).includes(`/citations/${d.ntrs_id}/`)) errs.push(`${id}: ntrs_id does not match url`);
    }
  }
  return errs;
}

function auditNotExamined(items: any): string[] {
  const errs: string[] = [];
  for (const [id, d] of Object.entries<any>(items ?? {})) {
    if (d.status !== 'downloaded_title_page_only') errs.push(`${id}: wrong status ${d.status}`);
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'report', 'why']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    for (const [k, v] of Object.entries<any>(d)) if (typeof v === 'number') errs.push(`${id}: unread document carries number ${k}`);
  }
  return errs;
}

function auditFtToM(c: any, docs: any): string[] {
  const errs: string[] = [];
  if (c?.label !== '【推導】') errs.push('ft_to_m: missing 【推導】');
  if (!docs?.[c?.basis_source]) errs.push('ft_to_m: unknown basis source');
  const m = /([\d ]+) ft\/sec \((\d+) m\/sec\)/.exec(String(c?.basis_quote));
  if (!m) return [...errs, 'ft_to_m: basis quote has no ft/sec (m/sec) pair'];
  const factor = Number(m[2]) / Number(m[1].replace(/ /g, ''));
  if (Math.abs(factor - Number(c.value)) > 1e-12) errs.push(`ft_to_m: ${c.value} is not ${factor}`);
  return errs;
}

// |km - ft * factor / 1000| within half a unit of the last printed decimal.
function kmAgrees(ft: number, km: number, decimals: number, factor: number): boolean {
  return Math.abs(km - (ft * factor) / 1000) <= 0.5 * 10 ** -decimals + 1e-9;
}

function auditRamC1(c: any, factor: number, docs: any): string[] {
  const errs: string[] = [];
  if (!docs?.[c?.source]) errs.push('ram_c1: unknown source');
  if (!/【類比】/.test(String(c?.vehicle_note))) errs.push('ram_c1: vehicle note lacks 【類比】');
  for (const k of ['launch', 'entry', 'blackout_onset_velocity', 'summary_xband', 'vhf_vs_xband', 'beacon', 'critical_density']) {
    if (!c?.[k]?.quote || !c?.[k]?.location) errs.push(`ram_c1.${k}: missing quote or location`);
  }
  // Launch: time and date in the quote rebuild the UTC.
  const lm = /at (\d\d:\d\d:\d\d) GMT on (\w+) (\d+), (\d{4})/.exec(String(c?.launch?.quote));
  if (!lm) errs.push('ram_c1.launch: quote has no GMT time and date');
  else {
    const mon = String(MONTHS.indexOf(lm[2]) + 1).padStart(2, '0');
    const utc = `${lm[4]}-${mon}-${lm[3].padStart(2, '0')}T${lm[1]}Z`;
    if (utc !== c.launch.utc) errs.push(`ram_c1.launch: utc ${c.launch.utc} is not ${utc}`);
  }
  // Every number recorded is in its quote.
  const numeric: [string, string[]][] = [
    ['entry', ['apogee_ft', 'apogee_km', 'flight_path_angle_deg', 'max_velocity_ft_s', 'max_velocity_m_s']],
    ['blackout_onset_velocity', ['ft_s', 'm_s']],
    ['summary_xband', ['xband_blackout_ft', 'gap_after_vhf_ft', 'gap_after_vhf_km']],
    ['vhf_vs_xband', ['xband_ft', 'vhf_ft']],
    ['beacon', ['first_attenuated_ft', 'first_attenuated_km', 'lost_ft', 'lost_km']],
  ];
  for (const [k, fields] of numeric) {
    for (const f of fields) {
      const v = c?.[k]?.[f];
      if (typeof v !== 'number') errs.push(`ram_c1.${k}.${f}: not a number`);
      else if (!has(c[k].quote, v)) errs.push(`ram_c1.${k}.${f}: ${v} not in quote`);
    }
  }
  // Unit pairs agree with the factor to the printed precision.
  const e = c?.entry ?? {};
  if (!kmAgrees(e.apogee_ft, e.apogee_km, 0, factor)) errs.push('ram_c1.entry: apogee ft/km disagree');
  if (Math.abs(e.max_velocity_m_s - e.max_velocity_ft_s * factor) > 0.5) errs.push('ram_c1.entry: velocity ft/m disagree');
  const bv = c?.blackout_onset_velocity ?? {};
  if (Math.abs(bv.m_s - bv.ft_s * factor) > 0.5) errs.push('ram_c1.blackout_onset_velocity: ft/m disagree');
  const b = c?.beacon ?? {};
  if (!kmAgrees(b.first_attenuated_ft, b.first_attenuated_km, 1, factor)) errs.push('ram_c1.beacon: first attenuation ft/km disagree');
  if (!kmAgrees(b.lost_ft, b.lost_km, 1, factor)) errs.push('ram_c1.beacon: loss ft/km disagree');
  if (!(b.lost_ft < b.first_attenuated_ft)) errs.push('ram_c1.beacon: lost before first attenuated');
  const sx = c?.summary_xband ?? {};
  if (!kmAgrees(sx.gap_after_vhf_ft, sx.gap_after_vhf_km, 1, factor)) errs.push('ram_c1.summary_xband: gap ft/km disagree');

  // Table IV.
  const t = c?.table_iv;
  if (!t?.location || !t?.read_how) errs.push('ram_c1.table_iv: missing location or read_how');
  const rows: any[][] = t?.rows ?? [];
  if (rows.length !== 8) errs.push(`ram_c1.table_iv: ${rows.length} rows, expected 8`);
  for (const [i, r] of rows.entries()) {
    if (r.length !== (t.columns?.length ?? 0)) { errs.push(`ram_c1.table_iv row ${i}: wrong length`); continue; }
    const [, , aFt, aKm, bFt, bKm, eFt, eKm] = r;
    if (!kmAgrees(aFt, aKm, 1, factor)) errs.push(`ram_c1.table_iv row ${i}: attenuation ft/km disagree`);
    if (!kmAgrees(bFt, bKm, 1, factor)) errs.push(`ram_c1.table_iv row ${i}: blackout ft/km disagree`);
    if (!kmAgrees(eFt, eKm, 1, factor)) errs.push(`ram_c1.table_iv row ${i}: emergence ft/km disagree`);
    if (!(aFt >= bFt && bFt > eFt)) errs.push(`ram_c1.table_iv row ${i}: altitudes not ordered`);
  }
  const bx = rows.find((r) => r[0] === 'Bermuda' && r[1] === 9210);
  const bc = rows.find((r) => r[0] === 'Bermuda' && r[1] === 5700);
  const vhf = rows.filter((r) => r[1] < 300).map((r) => r[4]);
  if (!bx || bx[4] !== sx.xband_blackout_ft || bx[4] !== c?.vhf_vs_xband?.xband_ft) errs.push('ram_c1.table_iv: X-band blackout disagrees with text');
  if (!bc || bc[2] !== b.first_attenuated_ft) errs.push('ram_c1.table_iv: C-band attenuation disagrees with beacon text');
  if (vhf.length === 0) errs.push('ram_c1.table_iv: no VHF rows');
  else {
    const lo = Math.min(...vhf), hi = Math.max(...vhf);
    const v = c?.vhf_vs_xband?.vhf_ft;
    if (!(v >= lo && v <= hi)) errs.push(`ram_c1.vhf_vs_xband: ${v} outside table VHF ${lo}-${hi}`);
    if (!(sx.gap_after_vhf_ft >= lo - sx.xband_blackout_ft && sx.gap_after_vhf_ft <= hi - sx.xband_blackout_ft)) errs.push('ram_c1.summary_xband: gap outside table VHF range');
    // Higher frequency blacks out lower (later) at Bermuda.
    const berm = rows.filter((r) => r[0] === 'Bermuda').sort((x, y) => x[1] - y[1]);
    for (let i = 1; i < berm.length; i++) if (!(berm[i][4] < berm[i - 1][4] || berm[i][1] < 300)) errs.push('ram_c1.table_iv: Bermuda blackout altitude does not fall with frequency');
  }

  // Critical density and its f^2 check.
  const cd = c?.critical_density ?? {};
  for (const v of cd.values ?? []) {
    if (!String(cd.quote).includes(sci(v.per_cm3))) errs.push(`ram_c1.critical_density: ${sci(v.per_cm3)} not in quote`);
    if (!String(cd.quote).includes(String(v.mhz))) errs.push(`ram_c1.critical_density: ${v.mhz} MHz not in quote`);
  }
  const fc = cd.f2_check ?? {};
  if (fc.label !== '【推導】') errs.push('ram_c1.critical_density.f2_check: missing 【推導】');
  const from = (cd.values ?? []).find((v: any) => v.mhz === fc.from_mhz);
  const to = (cd.values ?? []).find((v: any) => v.mhz === fc.to_mhz);
  if (!from || !to) errs.push('ram_c1.critical_density.f2_check: frequencies not in values');
  else {
    const pred = from.per_cm3 * (fc.to_mhz / fc.from_mhz) ** 2;
    if (Math.abs(pred / fc.predicted_per_cm3 - 1) > 5e-4) errs.push(`ram_c1.critical_density.f2_check: predicted ${fc.predicted_per_cm3} is not ${pred.toPrecision(4)}`);
    if (fc.printed_per_cm3 !== to.per_cm3) errs.push('ram_c1.critical_density.f2_check: printed value differs from values');
    const rel = to.per_cm3 / pred - 1;
    if (Math.abs(rel - fc.relative_difference) > 5e-4) errs.push(`ram_c1.critical_density.f2_check: relative difference ${fc.relative_difference} is not ${rel.toFixed(4)}`);
    // Two significant figures: the largest ratio rounding allows is (hi+0.05)/(lo-0.05).
    const mt = to.per_cm3 / 1e8, mf = from.per_cm3 / 1e8;
    const maxRatio = (mt + 0.05) / (mf - 0.05), minRatio = (mt - 0.05) / (mf + 0.05);
    const ratio = (fc.to_mhz / fc.from_mhz) ** 2;
    const exceeds = ratio > maxRatio || ratio < minRatio;
    if (exceeds !== fc.exceeds_rounding) errs.push(`ram_c1.critical_density.f2_check: exceeds_rounding should be ${exceeds}`);
    if (exceeds && !fc.note) errs.push('ram_c1.critical_density.f2_check: discrepancy not explained');
  }
  return errs;
}

function auditRamC2(c: any, factor: number, docs: any): string[] {
  const errs: string[] = [];
  if (!docs?.[c?.source]) errs.push('ram_c2: unknown source');
  if (!/【類比】/.test(String(c?.vehicle_note))) errs.push('ram_c2: vehicle note lacks 【類比】');
  const lm = /\((\w+)\. (\d+), (\d{4})\)/.exec(String(c?.launch?.quote));
  if (!lm) errs.push('ram_c2.launch: quote has no date');
  else {
    const mon = MONTHS.findIndex((m) => m.startsWith(lm[1])) + 1;
    const d = `${lm[3]}-${String(mon).padStart(2, '0')}-${lm[2].padStart(2, '0')}`;
    if (d !== c.launch.date) errs.push(`ram_c2.launch: date ${c.launch.date} is not ${d}`);
  }
  const tm = c?.telemetry ?? {};
  if (!String(tm.quote).includes(`${tm.playback_delay_s} sec`)) errs.push('ram_c2.telemetry: delay not in quote');
  if (!String(tm.quote).includes(`${tm.blackout_period_s}-sec blackout`)) errs.push('ram_c2.telemetry: blackout period not in quote');
  if (!(tm.playback_delay_s > tm.blackout_period_s)) errs.push('ram_c2.telemetry: playback delay does not exceed blackout period');
  const rf = c?.reflectometer ?? {};
  for (const v of rf.range_per_cm3 ?? []) if (!String(rf.quote).includes(`10^${Math.log10(v)}`)) errs.push(`ram_c2.reflectometer: ${v} not in quote`);
  const nc = c?.nose_cap ?? {};
  if (!has(nc.quote, nc.ejection_ft) || !has(nc.quote, nc.ejection_km)) errs.push('ram_c2.nose_cap: numbers not in quote');
  if (!kmAgrees(nc.ejection_ft, nc.ejection_km, 2, factor)) errs.push('ram_c2.nose_cap: ft/km disagree');
  for (const k of ['launch', 'telemetry', 'reflectometer', 'nose_cap']) if (!c?.[k]?.location) errs.push(`ram_c2.${k}: missing location`);
  return errs;
}

function auditUnverified(name: string, u: any): string[] {
  const errs: string[] = [];
  if (u?.status !== 'unverified') errs.push(`${name}: status not unverified`);
  if (u?.label !== '【找不到】') errs.push(`${name}: missing 【找不到】`);
  if (!Array.isArray(u?.search_log) || u.search_log.length === 0) errs.push(`${name}: no search_log`);
  for (const [k, v] of Object.entries<any>(u ?? {})) if (typeof v === 'number') errs.push(`${name}: carries number ${k}`);
  return errs;
}

function auditStarship(s: any, docs: any): string[] {
  const errs: string[] = [];
  const v3 = s?.v3_first_flight;
  if (!docs?.[v3?.source] || !/first flight of the Starship and Super Heavy V3/.test(String(v3?.quote))) errs.push('starship: V3 first flight not quoted');
  const firstV3 = Number(/flight-(\d+)$/.exec(String(docs?.[v3?.source]?.url))?.[1]);
  if (!Number.isInteger(firstV3)) errs.push('starship: V3 first flight number unreadable');
  for (const [id, f] of Object.entries<any>(s?.flights ?? {})) {
    const n = Number(/^flight(\d+)$/.exec(id)?.[1]);
    const doc = docs?.[f.source];
    if (!doc) { errs.push(`${id}: unknown source`); continue; }
    if (!String(doc.url).endsWith(`starship-flight-${n}`)) errs.push(`${id}: source page is not flight ${n}`);
    if (f.is_v3 !== n >= firstV3) errs.push(`${id}: is_v3 should be ${n >= firstV3}`);
    if (f.liftoff_quote) {
      const m = /On (\w+) (\d+), (\d{4})/.exec(f.liftoff_quote);
      const d = m && `${m[3]}-${String(MONTHS.indexOf(m[1]) + 1).padStart(2, '0')}-${m[2].padStart(2, '0')}`;
      if (d !== doc.date) errs.push(`${id}: liftoff quote date ${d} is not page date ${doc.date}`);
    }
    const st = f.comms_statements;
    if (!Array.isArray(st)) { errs.push(`${id}: comms_statements not a list`); continue; }
    if (st.length === 0 && !f.search_log) errs.push(`${id}: no statement and no search_log`);
    for (const [i, q] of st.entries()) {
      if (!/Starlink/.test(String(q.quote)) || !q.location) errs.push(`${id}.comms_statements[${i}]: needs a Starlink quote and location`);
      if (q.mission_time_s_approx !== undefined) {
        const mm = /approximately (\d+) minutes/.exec(String(q.quote));
        if (q.label !== '【推導】' || !mm || Number(mm[1]) * 60 !== q.mission_time_s_approx) errs.push(`${id}.comms_statements[${i}]: mission time not derived from quote`);
      }
    }
    if (f.timeline_entry !== undefined && !/^\d\d:\d\d:\d\d$/.test(String(f.timeline_entry))) errs.push(`${id}: bad timeline_entry`);
  }
  errs.push(...auditUnverified('webcast_interruptions', s?.webcast_interruptions));
  errs.push(...auditUnverified('gnss_during_entry', s?.gnss_during_entry));
  return errs;
}

const factor = Number(src.ft_to_m.value);

describe('D-73 blackout sources: audits pass on the data', () => {
  it('documents', () => expect(auditDocuments(src.documents)).toEqual([]));
  it('downloaded-only reports carry no number', () => expect(auditNotExamined(src.not_examined)).toEqual([]));
  it('ft to m factor', () => expect(auditFtToM(src.ft_to_m, src.documents)).toEqual([]));
  it('RAM C-I', () => expect(auditRamC1(src.ram_c1, factor, src.documents)).toEqual([]));
  it('RAM C-II', () => expect(auditRamC2(src.ram_c2, factor, src.documents)).toEqual([]));
  it('Starship pages', () => expect(auditStarship(src.starship, src.documents)).toEqual([]));
  it('read date and D-17 notes present', () => {
    expect(src.read_date).toMatch(/^\d{4}-\d\d-\d\d$/);
    expect(Array.isArray(src.use_for_d17) && src.use_for_d17.length > 0).toBe(true);
  });
});

type Case = [string, (s: any) => void, (s: any) => string[]];
const cases: Case[] = [
  ['document without sha256', (s) => delete s.documents.nasa_tn_d5615.sha256, (s) => auditDocuments(s.documents)],
  ['ntrs id not in url', (s) => (s.documents.nasa_tn_d6062.ntrs_id = '19710004001'), (s) => auditDocuments(s.documents)],
  ['web page without read_how', (s) => delete s.documents.spacex_flight3.read_how, (s) => auditDocuments(s.documents)],
  ['http url', (s) => (s.documents.spacex_flight4.url = 'http://www.spacex.com/launches/starship-flight-4'), (s) => auditDocuments(s.documents)],
  ['unread report with a number', (s) => (s.not_examined.nasa_tn_d6617.probes = 8), (s) => auditNotExamined(s.not_examined)],
  ['factor not from the pair', (s) => (s.ft_to_m.value = 0.305), (s) => auditFtToM(s.ft_to_m, s.documents)],
  ['launch utc off by an hour', (s) => (s.ram_c1.launch.utc = '1967-10-19T18:33:00Z'), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['apogee not in quote', (s) => (s.ram_c1.entry.apogee_ft = 700000), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['velocity m/s wrong', (s) => (s.ram_c1.entry.max_velocity_m_s = 7760), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['table km mistyped', (s) => (s.ram_c1.table_iv.rows[3][5] = 49.3), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['table emergence above blackout', (s) => (s.ram_c1.table_iv.rows[0][6] = 267000), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['table row dropped', (s) => s.ram_c1.table_iv.rows.pop(), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['X-band blackout disagrees with text', (s) => { s.ram_c1.table_iv.rows[3][4] = 154000; s.ram_c1.table_iv.rows[3][5] = 46.9; }, (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['C-band attenuation disagrees with beacon', (s) => { s.ram_c1.table_iv.rows[2][2] = 185000; s.ram_c1.table_iv.rows[2][3] = 56.4; }, (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['VHF altitude outside table', (s) => { s.ram_c1.vhf_vs_xband.vhf_ft = 280000; s.ram_c1.vhf_vs_xband.quote = s.ram_c1.vhf_vs_xband.quote.replace('260 000', '280 000'); }, (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['critical density not in quote', (s) => (s.ram_c1.critical_density.values[0].per_cm3 = 8.4e8), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['f2 prediction wrong', (s) => (s.ram_c1.critical_density.f2_check.predicted_per_cm3 = 8.2e8), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['f2 discrepancy hidden', (s) => (s.ram_c1.critical_density.f2_check.exceeds_rounding = false), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['f2 check unlabelled', (s) => delete s.ram_c1.critical_density.f2_check.label, (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['RAM C-I not marked as analogy', (s) => (s.ram_c1.vehicle_note = 'RAM C-I'), (s) => auditRamC1(s.ram_c1, factor, s.documents)],
  ['RAM C-II date wrong', (s) => (s.ram_c2.launch.date = '1968-08-21'), (s) => auditRamC2(s.ram_c2, factor, s.documents)],
  ['RAM C-II blackout period not in quote', (s) => (s.ram_c2.telemetry.blackout_period_s = 45), (s) => auditRamC2(s.ram_c2, factor, s.documents)],
  ['RAM C-II nose cap km wrong', (s) => { s.ram_c2.nose_cap.ejection_km = 56.93; s.ram_c2.nose_cap.quote = s.ram_c2.nose_cap.quote.replace('56.39', '56.93'); }, (s) => auditRamC2(s.ram_c2, factor, s.documents)],
  ['Flight 4 marked V3', (s) => (s.starship.flights.flight4.is_v3 = true), (s) => auditStarship(s.starship, s.documents)],
  ['Flight 12 not marked V3', (s) => (s.starship.flights.flight12.is_v3 = false), (s) => auditStarship(s.starship, s.documents)],
  ['statement without Starlink', (s) => (s.starship.flights.flight4.comms_statements[0].quote = 'Starship made a controlled reentry.'), (s) => auditStarship(s.starship, s.documents)],
  ['empty flight without search log', (s) => delete s.starship.flights.flight12.search_log, (s) => auditStarship(s.starship, s.documents)],
  ['mission time not from quote', (s) => (s.starship.flights.flight3.comms_statements[1].mission_time_s_approx = 3000), (s) => auditStarship(s.starship, s.documents)],
  ['flight pointed at another page', (s) => (s.starship.flights.flight13.source = 'spacex_flight12'), (s) => auditStarship(s.starship, s.documents)],
  ['liftoff date disagrees with page', (s) => (s.documents.spacex_flight3.date = '2024-03-15'), (s) => auditStarship(s.starship, s.documents)],
  ['webcast interruptions given a number', (s) => (s.starship.webcast_interruptions.start_s = 2900), (s) => auditStarship(s.starship, s.documents)],
  ['V3 first flight page unknown', (s) => (s.starship.v3_first_flight.source = 'spacex_flight99'), (s) => auditStarship(s.starship, s.documents)],
  ['GNSS without search log', (s) => (s.starship.gnss_during_entry.search_log = []), (s) => auditStarship(s.starship, s.documents)],
];

describe('D-73 blackout sources: counterexamples are rejected', () => {
  for (const [name, mutate, audit] of cases) {
    it(name, () => {
      const s = structuredClone(src);
      mutate(s);
      expect(audit(s).length).toBeGreaterThan(0);
    });
  }
});
