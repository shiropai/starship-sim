// D-64 (C126 data): audit of data/reference/clouds/products.yaml, the NOAA
// GOES-East ABI cloud imagery product for each launch day of Flights 7 to 15.
// Pass: every document has an https URL (or a repo path), title, publisher and
// date (PDFs also bytes, sha256 and page location); unread primary documents
// carry no number; the US daylight-saving dates are recomputed from the rule
// and match NIST's 2026 dates; every flight from 7 to 15 has one entry whose
// weekday, time zone and UTC are recomputed here from the quoted local time;
// the satellite follows the OSPO switch time; every file name is parsed
// independently (product, mode, band, satellite, start/end/creation stamps,
// day of year) and its URL is rebuilt from bucket and stamps; for each of the
// bands C02 and C13 the listed scans are consecutive and cover liftoff within
// its time resolution, with no scan that is not needed; the UTC agrees with
// data/entry.yaml where that file has a launch time; and the terms are present.
// Each audit has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/clouds/products.yaml'), 'utf8'));
const entry = parse(readFileSync(root('data/entry.yaml'), 'utf8'));

const FLIGHTS = [7, 8, 9, 10, 11, 12, 13, 14, 15].map((n) => `flight${n}`);
const BANDS = ['C02', 'C13'];
const WEEKDAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (!d.title) errs.push(`${id}: missing title`);
    if (d.path) continue;
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['publisher', 'date', 'read_how']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.format === 'pdf' || /\.pdf$/i.test(String(d.url))) {
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) errs.push(`${id}: pdf without sha256`);
      if (!(Number(d.bytes) > 0)) errs.push(`${id}: pdf without bytes`);
      if (!d.location) errs.push(`${id}: pdf without page location`);
    }
  }
  return errs;
}

function auditNotRead(items: any): string[] {
  const errs: string[] = [];
  for (const [id, d] of Object.entries<any>(items ?? {})) {
    if (d.status !== 'primary_cited_not_yet_read') errs.push(`${id}: wrong status ${d.status}`);
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'cited_by', 'why_not_read']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    for (const [k, v] of Object.entries<any>(d)) if (typeof v === 'number') errs.push(`${id}: unread document carries number ${k}`);
  }
  return errs;
}

// n-th given weekday (0 = Sunday) of a month, as a day of the month.
function nthWeekday(year: number, month: number, weekday: number, n: number): number {
  const first = new Date(Date.UTC(year, month - 1, 1)).getUTCDay();
  return 1 + ((weekday - first + 7) % 7) + 7 * (n - 1);
}
// US DST in local standard time: from 02:00 on the second Sunday of March to
// 02:00 (daylight time) on the first Sunday of November (NIST rule).
function zoneOn(date: string, hhmm: string): 'CST' | 'CDT' {
  const [y, m, d] = date.split('-').map(Number);
  const [h, mi] = hhmm.split(':').map(Number);
  const key = ((m * 100 + d) * 100 + h) * 100 + mi;
  const start = ((3 * 100 + nthWeekday(y, 3, 0, 2)) * 100 + 2) * 100;
  const end = ((11 * 100 + nthWeekday(y, 11, 0, 1)) * 100 + 2) * 100;
  return key >= start && key < end ? 'CDT' : 'CST';
}

function auditTime(tc: any): string[] {
  const errs: string[] = [];
  if (tc?.zones?.CST?.utc_offset_h !== -6 || !String(tc?.zones?.CST?.quote).includes('-6')) errs.push('CST offset not -6 from its quote');
  if (tc?.zones?.CDT?.utc_offset_h !== -5 || !String(tc?.zones?.CDT?.quote).includes('-5')) errs.push('CDT offset not -5 from its quote');
  const q = (tc?.dst_rule?.quotes ?? []).join(' ');
  if (!q.includes('second Sunday of March') || !q.includes('first Sunday of November')) errs.push('DST rule not quoted');
  const m = q.match(/During (\d{4}), daylight saving time is in effect from March (\d+) at 2 a\.m\. \(local time\) to November (\d+)/);
  if (!m) errs.push('no dated DST period quoted');
  else {
    const y = Number(m[1]);
    if (nthWeekday(y, 3, 0, 2) !== Number(m[2])) errs.push(`${y}: second Sunday of March is not March ${m[2]}`);
    if (nthWeekday(y, 11, 0, 1) !== Number(m[3])) errs.push(`${y}: first Sunday of November is not November ${m[3]}`);
  }
  return errs;
}

const stamp = (s: string) => {
  const y = Number(s.slice(0, 4));
  const doy = Number(s.slice(4, 7));
  const ms = Date.UTC(y, 0, doy, Number(s.slice(7, 9)), Number(s.slice(9, 11)), Number(s.slice(11, 13))) + Number(s[13]) * 100;
  return { y, doy, hh: s.slice(7, 9), ms };
};
const FILE = /^OR_ABI-L2-CMIPF-M6(C\d\d)_(G\d\d)_s(\d{14})_e(\d{14})_c(\d{14})\.nc$/;
const doyOf = (date: string) => {
  const [y, m, d] = date.split('-').map(Number);
  return Math.round((Date.UTC(y, m - 1, d) - Date.UTC(y, 0, 1)) / 86400000) + 1;
};
const ampm = (hhmm: string) => {
  const [h, m] = hhmm.split(':').map(Number);
  return `${((h + 11) % 12) + 1}:${String(m).padStart(2, '0')} ${h < 12 ? 'a.m.' : 'p.m.'}`;
};

function auditFlights(s: any): string[] {
  const errs: string[] = [];
  const flights = s.flights ?? {};
  const keys = Object.keys(flights);
  for (const k of FLIGHTS) if (!keys.includes(k)) errs.push(`${k}: missing`);
  for (const k of keys) if (!FLIGHTS.includes(k)) errs.push(`${k}: not a flight of D-64`);
  const sw = Date.parse(s.satellite_periods?.switch_utc);
  if (!String(s.satellite_periods?.quote).includes('April 7, 2025 at 1510 UTC') || sw !== Date.UTC(2025, 3, 7, 15, 10))
    errs.push('switch time does not match its quote');
  for (const k of keys) {
    const f = flights[k];
    const L = f.launch ?? {};
    const n = k.replace('flight', '');
    const doc = s.documents?.[L.source];
    if (!doc) errs.push(`${k}: unknown source ${L.source}`);
    else if (!String(doc.url).includes(`flight-${n}`)) errs.push(`${k}: source is not the Flight ${n} page`);
    if (!L.quote) errs.push(`${k}: no quote`);
    const [y, mo, d] = String(f.date).split('-').map(Number);
    const wd = WEEKDAYS[new Date(Date.UTC(y, mo - 1, d)).getUTCDay()];
    if (L.weekday && L.weekday !== wd) errs.push(`${k}: ${f.date} is a ${wd}, not ${L.weekday}`);
    if (L.weekday && !String(L.quote).includes(L.weekday)) errs.push(`${k}: weekday not in quote`);
    if (!String(L.quote).includes(`${MONTHS[mo - 1]} ${d}`)) errs.push(`${k}: date not in quote`);
    if (!String(L.quote).includes(String(y)) && !/【推導】/.test(String(L.year_basis))) errs.push(`${k}: year neither quoted nor labelled 【推導】`);
    let t: number;
    if (L.local) {
      if (!String(L.quote).includes(`${ampm(L.local)} CT`)) errs.push(`${k}: ${ampm(L.local)} CT not in quote`);
      const z = zoneOn(f.date, L.local);
      if (L.zone !== z) errs.push(`${k}: zone ${L.zone}, recomputed ${z}`);
      const off = s.time_conversion?.zones?.[z]?.utc_offset_h;
      const [h, mi] = L.local.split(':').map(Number);
      t = Date.UTC(y, mo - 1, d, h - off, mi);
      if (Date.parse(L.utc) !== t) errs.push(`${k}: utc ${L.utc}, recomputed ${new Date(t).toISOString()}`);
      if (L.utc_label !== '【推導】') errs.push(`${k}: computed utc not labelled 【推導】`);
      if (L.resolution_s !== 60) errs.push(`${k}: minute time without 60 s resolution`);
    } else {
      t = Date.parse(L.utc);
      if (!s.documents?.[L.time_source]) errs.push(`${k}: time without a source`);
      if (!/【非正規】/.test(String(L.utc_label))) errs.push(`${k}: unofficial time not labelled 【非正規】`);
      if (!(L.resolution_s > 0)) errs.push(`${k}: no resolution`);
      if (new Date(t).toISOString().slice(0, 10) !== f.date) errs.push(`${k}: utc date differs from date`);
    }
    if (!Number.isFinite(t)) {
      errs.push(`${k}: no launch time`);
      continue;
    }
    const sat = t < sw ? s.satellite_periods.before : s.satellite_periods.after;
    if (f.satellite !== sat.satellite) errs.push(`${k}: satellite ${f.satellite}, operational GOES-East was ${sat.satellite}`);
    if (f.bucket !== sat.bucket) errs.push(`${k}: bucket ${f.bucket}, expected ${sat.bucket}`);
    if (!String(s.documents?.[f.listing]?.url).startsWith(`https://${f.bucket}.s3.amazonaws.com/`)) errs.push(`${k}: listing is not the ${f.bucket} explorer`);
    const half = (L.resolution_s ?? 60) / 2;
    const lo = t - half * 1000;
    const hi = t + half * 1000;
    const byBand: Record<string, { s: number; e: number }[]> = {};
    for (const sc of f.scans ?? []) {
      const m = String(sc.file).match(FILE);
      if (!m) {
        errs.push(`${k}: bad file name ${sc.file}`);
        continue;
      }
      const [, band, tag, ss, es, cs] = m;
      if (band !== sc.band) errs.push(`${k}: band ${sc.band} but file is ${band}`);
      if (tag !== sat.file_tag) errs.push(`${k}: file from ${tag}, expected ${sat.file_tag}`);
      const S = stamp(ss);
      const E = stamp(es);
      const C = stamp(cs);
      if (!(E.ms > S.ms && C.ms >= E.ms)) errs.push(`${k}: stamps out of order in ${sc.file}`);
      if (Math.abs(E.ms - S.ms - 572000) > 5000) errs.push(`${k}: ${sc.file} is not a 10-minute full-disk scan`);
      const want = `https://${f.bucket}.s3.amazonaws.com/ABI-L2-CMIPF/${S.y}/${String(S.doy).padStart(3, '0')}/${S.hh}/${sc.file}`;
      if (sc.url !== want) errs.push(`${k}: url ${sc.url} is not ${want}`);
      const sd = new Date(S.ms).toISOString().slice(0, 10);
      if (S.doy !== doyOf(sd)) errs.push(`${k}: day of year ${S.doy} does not match ${sd}`);
      if (sd !== f.date) errs.push(`${k}: scan on ${sd}, launch on ${f.date}`);
      (byBand[band] ??= []).push({ s: S.ms, e: E.ms });
    }
    for (const b of BANDS) {
      const list = (byBand[b] ?? []).sort((a, c) => a.s - c.s);
      if (!list.length) {
        errs.push(`${k}: no ${b} scan`);
        continue;
      }
      const consecutive = (l: { s: number }[]) => l.every((x, i) => i === 0 || Math.abs(x.s - l[i - 1].s - 600000) <= 5000);
      const covers = (l: { s: number; e: number }[]) => l.length > 0 && consecutive(l) && l[0].s <= lo && l[l.length - 1].e >= hi;
      if (!consecutive(list)) errs.push(`${k}: ${b} scans not consecutive`);
      if (!covers(list)) errs.push(`${k}: ${b} scans do not cover liftoff ±${half} s`);
      else for (const x of list) if (covers(list.filter((o) => o !== x))) errs.push(`${k}: ${b} scan not needed`);
    }
  }
  return errs;
}

function auditEntry(s: any, ent: any): string[] {
  const errs: string[] = [];
  for (const [k, f] of Object.entries<any>(s.flights ?? {})) {
    const sec = ent?.space_weather?.[k]?.launch_utc_seconds_of_day?.value;
    if (sec === undefined) continue;
    const t = new Date(Date.parse(f.launch.utc));
    const mine = t.getUTCHours() * 3600 + t.getUTCMinutes() * 60 + t.getUTCSeconds();
    if (mine !== sec) errs.push(`${k}: ${mine} s of day here, ${sec} s in data/entry.yaml`);
  }
  return errs;
}

function auditProductAndTerms(s: any): string[] {
  const errs: string[] = [];
  const p = s.product ?? {};
  if (p.name !== 'ABI-L2-CMIPF') errs.push('product name is not ABI-L2-CMIPF');
  if (!s.documents?.[p.source]) errs.push('product without source');
  for (const b of BANDS) {
    const d = p.bands?.[b];
    if (!d) {
      errs.push(`band ${b} missing`);
      continue;
    }
    if (Number(b.slice(1)) !== d.band) errs.push(`${b}: band number ${d.band}`);
    if (!s.documents?.[d.source] || !(d.quotes ?? []).length) errs.push(`${b}: no quoted source`);
    if (d.wavelength && d.wavelength.status !== undefined && d.wavelength.status !== 'sourced') {
      if (d.wavelength.value !== undefined) errs.push(`${b}: unread wavelength carries a number`);
      if (!s.not_yet_read?.[d.wavelength.ref]) errs.push(`${b}: wavelength ref not listed`);
    }
  }
  if (p.bands?.C02?.resolution_km !== undefined && !(p.bands.C02.quotes ?? []).some((q: string) => q.includes(`band 2 has ${p.bands.C02.resolution_km} km`)))
    errs.push('C02 resolution not in quote');
  if (p.filename_convention?.label !== '【推導】') errs.push('file name convention not labelled 【推導】');
  const tm = s.terms ?? {};
  if (!s.documents?.[tm.source]) errs.push('terms without source');
  for (const w of ['open to the public', 'requests attribution', 'endorsement', 'modify NOAA data']) if (!String(tm.license_quote).includes(w)) errs.push(`terms quote lacks '${w}'`);
  if (!/accessed on DATE/.test(String(tm.how_to_cite))) errs.push('no citation form');
  return errs;
}

describe('D-64 cloud product list: audits pass', () => {
  it('documents', () => expect(auditDocuments(src.documents)).toEqual([]));
  it('unread documents carry no number', () => expect(auditNotRead(src.not_yet_read)).toEqual([]));
  it('time conversion', () => expect(auditTime(src.time_conversion)).toEqual([]));
  it('flights 7 to 15', () => expect(auditFlights(src)).toEqual([]));
  it('agrees with data/entry.yaml', () => expect(auditEntry(src, entry)).toEqual([]));
  it('product and terms', () => expect(auditProductAndTerms(src)).toEqual([]));
  it('the year 2025 DST dates recompute to March 9 and November 2', () => {
    expect(nthWeekday(2025, 3, 0, 2)).toBe(9);
    expect(nthWeekday(2025, 11, 0, 1)).toBe(2);
    expect(zoneOn('2025-03-06', '17:30')).toBe('CST');
    expect(zoneOn('2025-03-09', '03:00')).toBe('CDT');
    expect(zoneOn('2026-11-13', '16:47')).toBe('CST');
  });
});

describe('D-64 cloud product list: counterexamples are rejected', () => {
  const mut = (f: (s: any) => void) => {
    const s = structuredClone(src);
    f(s);
    return s;
  };
  const cases: [string, (s: any) => void, (s: any) => string[]][] = [
    ['pdf without sha256', (s) => delete s.documents.goes_r_beginners_guide.sha256, (s) => auditDocuments(s.documents)],
    ['http url', (s) => (s.documents.ospo_goes19_operational.url = 'http://x'), (s) => auditDocuments(s.documents)],
    ['unread document with a number', (s) => (s.not_yet_read.goes_r_abi_tech_summary.value = 10.3), (s) => auditNotRead(s.not_yet_read)],
    ['wrong DST date', (s) => (s.time_conversion.dst_rule.quotes[2] = s.time_conversion.dst_rule.quotes[2].replace('March 8', 'March 15')), (s) => auditTime(s.time_conversion)],
    ['CST offset -5', (s) => (s.time_conversion.zones.CST.utc_offset_h = -5), (s) => auditTime(s.time_conversion)],
    ['missing flight', (s) => delete s.flights.flight12, auditFlights],
    ['extra flight', (s) => (s.flights.flight6 = s.flights.flight7), auditFlights],
    ['wrong weekday', (s) => (s.flights.flight7.launch.weekday = 'Friday'), auditFlights],
    ['wrong zone (CDT in January)', (s) => (s.flights.flight7.launch.zone = 'CDT'), auditFlights],
    ['wrong UTC', (s) => (s.flights.flight9.launch.utc = '2025-05-27T22:36Z'), auditFlights],
    ['local time not in quote', (s) => (s.flights.flight11.launch.local = '18:32'), auditFlights],
    ['unlabelled derived UTC', (s) => delete s.flights.flight13.launch.utc_label, auditFlights],
    ['GCAT time not 【非正規】', (s) => (s.flights.flight15.launch.utc_label = 'sourced'), auditFlights],
    ['GOES-19 before the switch', (s) => {
      s.flights.flight8.satellite = 'GOES-19';
      s.flights.flight8.bucket = 'noaa-goes19';
    }, auditFlights],
    ['GOES-16 file after the switch', (s) => (s.flights.flight9.scans[0].file = s.flights.flight9.scans[0].file.replace('_G19_', '_G16_')), auditFlights],
    ['band label differs from file', (s) => (s.flights.flight11.scans[0].band = 'C02'), auditFlights],
    ['url in the wrong hour folder', (s) => (s.flights.flight14.scans[0].url = s.flights.flight14.scans[0].url.replace('/271/12/', '/271/13/')), auditFlights],
    ['url in the wrong bucket', (s) => (s.flights.flight7.scans[1].url = s.flights.flight7.scans[1].url.replace('noaa-goes16', 'noaa-goes19')), auditFlights],
    ['scan that misses liftoff', (s) => {
      s.flights.flight9.scans[0].file = 'OR_ABI-L2-CMIPF-M6C13_G19_s20251472320211_e20251472329532_c20251472329570.nc';
      s.flights.flight9.scans[0].url = 'https://noaa-goes19.s3.amazonaws.com/ABI-L2-CMIPF/2025/147/23/' + s.flights.flight9.scans[0].file;
    }, auditFlights],
    ['boundary flight with one scan only', (s) => s.flights.flight8.scans.splice(1, 1), auditFlights],
    ['scan that is not needed', (s) => {
      const file = 'OR_ABI-L2-CMIPF-M6C02_G19_s20252862310203_e20252862319511_c20252862319561.nc';
      s.flights.flight11.scans.push({ band: 'C02', file, url: 'https://noaa-goes19.s3.amazonaws.com/ABI-L2-CMIPF/2025/286/23/' + file });
    }, auditFlights],
    ['missing band', (s) => (s.flights.flight13.scans = s.flights.flight13.scans.filter((x: any) => x.band !== 'C02')), auditFlights],
    ['conus product in place of full disk', (s) => (s.flights.flight7.scans[0].file = s.flights.flight7.scans[0].file.replace('CMIPF', 'CMIPC')), auditFlights],
    ['UTC disagrees with data/entry.yaml', (s) => (s.flights.flight10.launch.utc = '2025-08-26T23:31Z'), (s) => auditEntry(s, entry)],
    ['terms without attribution', (s) => (s.terms.license_quote = 'open to the public'), auditProductAndTerms],
    ['convention not labelled', (s) => delete s.product.filename_convention.label, auditProductAndTerms],
    ['C02 resolution not quoted', (s) => (s.product.bands.C02.resolution_km = 1), auditProductAndTerms],
  ];
  for (const [name, change, audit] of cases) it(name, () => expect(audit(mut(change)).length).toBeGreaterThan(0));
});
