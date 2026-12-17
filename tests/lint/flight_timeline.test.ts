// C119 data — Starship Flight 7–15 event timelines, planned vs actual
// (spec §16.9 C119; Duet D-43). Records: data/reference/flights/flight_NN.yaml,
// rules in data/reference/flights/README.md. data/vehicle.yaml is not changed.
// Pass conditions (fixed before the records were written):
//  (1) exactly one file per flight, Flights 7–15, and `flight` equals the
//      number in the file name;
//  (2) Flights 7–11 are block2 and Flights 12–15 are v3, each with evidence
//      (a quote with a locator, or a derivation marked 【推導】) citing a listed
//      source;
//  (3) every source has a unique id, publisher, https url, title, page date
//      and read date;
//  (4) a published planned table cites a listed source and its "All Times
//      Approximate" table; every row's label maps to its event name by the
//      fixed table below, t_plus is hh:mm:ss and equals t_plus_s, and rows
//      start at liftoff and never go back in time; an unpublished table has
//      no rows and a dated search_log;
//  (5) planned and actual are kept apart: planned rows carry no quote, actual
//      entries carry no table label or t_plus, and every actual entry has a
//      verbatim quote, a listed source and a paragraph locator;
//  (6) every number in an actual entry is in its quote: the liftoff clock
//      time is the quoted a.m./p.m. time, a T+ time is the quoted phrase
//      converted to seconds, engine, payload and altitude figures appear in
//      the quote; an entry with no stated time says 【找不到】;
//  (7) every deviation names a planned row of the same flight and quotes a
//      listed source;
//  (8) independent cross-check: the planned times already in data/vehicle.yaml
//      for Flights 11, 12, 13 and 15 (transcribed earlier from the same pages
//      by the production side) equal the rows here.
// Each rule is also run on a broken copy of the records, which it must reject.
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const DIR = 'data/reference/flights/';
type Obj = Record<string, any>;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const FLIGHTS = [7, 8, 9, 10, 11, 12, 13, 14, 15];
const fileName = (n: number) => `flight_${String(n).padStart(2, '0')}.yaml`;

function load(): Map<string, Obj> {
  const m = new Map<string, Obj>();
  for (const f of readdirSync(root + DIR).filter((f) => f.endsWith('.yaml')).sort()) {
    m.set(f, parse(readFileSync(root + DIR + f, 'utf8')) as Obj);
  }
  return m;
}
const vehicle = parse(readFileSync(root + 'data/vehicle.yaml', 'utf8')) as Obj;

// Table row text as printed on the SpaceX pages -> event name.
const LABEL: Record<string, string> = {
  'Liftoff': 'liftoff', 'Max Q': 'max_q',
  'Super Heavy MECO (most engines cut off)': 'meco',
  'Hot-staging (Starship Raptor ignition and stage separation)': 'hot_staging',
  'Super Heavy boostback burn start': 'boostback_start',
  'Super Heavy boostback burn shutdown': 'boostback_end',
  'Hot-stage jettison': 'hot_stage_jettison',
  'Super Heavy landing burn start': 'booster_landing_burn_start',
  'Super Heavy landing burn shutdown': 'booster_landing_burn_end',
  'Super Heavy landing burn shutdown and catch': 'booster_catch',
  'Starship engine cutoff': 'seco',
  'Payload deploy demo start': 'payload_deploy_start', 'Payload deploy start': 'payload_deploy_start',
  'Payload deploy demo complete': 'payload_deploy_end', 'Payload deploy complete': 'payload_deploy_end',
  'Raptor in-space relight demo': 'raptor_relight',
  'Starship orbital insertion burn start': 'orbit_insertion_start',
  'Starship orbital insertion burn shutdown': 'orbit_insertion_end',
  'Early Hawaii Return Check': 'return_check', 'Mid Chile Return Check': 'return_check',
  'Final Hawaii Return Check': 'return_check',
  'Deorbit burn start': 'deorbit_burn_start', 'Deorbit burn shutdown': 'deorbit_burn_end',
  'Starship entry': 'entry', 'Starship is transonic': 'transonic', 'Starship is subsonic': 'subsonic',
  'Landing burn start': 'ship_landing_burn_start', 'Landing flip': 'ship_flip',
  'Landing burn 3 to 2 engines': 'ship_burn_3_to_2', 'Landing burn 2 to 1 engine': 'ship_burn_2_to_1',
  'An exciting landing!': 'ship_splashdown',
  'Starship landing burn shutdown and catch': 'ship_catch',
};
const ACTUAL = new Set([
  'liftoff', 'booster_engine_out', 'meco', 'hot_staging', 'boostback', 'booster_landing_burn',
  'booster_catch', 'booster_splashdown', 'booster_loss_of_signal', 'booster_fts', 'ship_engine_out',
  'seco', 'payload_deploy', 'raptor_relight', 'orbit_insertion', 'deorbit_burn', 'ship_splashdown',
  'ship_catch', 'ship_loss_of_signal',
]);
const DATED = /^\d{4}-\d{2}-\d{2}\b/;
const NOT_FOUND = '【找不到】';

/** hh:mm:ss -> seconds, or NaN. */
export function hms(t: unknown): number {
  const m = typeof t === 'string' ? /^(\d\d):([0-5]\d):([0-5]\d)$/.exec(t) : null;
  return m ? Number(m[1]) * 3600 + Number(m[2]) * 60 + Number(m[3]) : NaN;
}

const WORD: Record<string, number> = {
  one: 1, two: 2, three: 3, four: 4, five: 5, six: 6, seven: 7, eight: 8, nine: 9, ten: 10,
  eleven: 11, twelve: 12, fifteen: 15, twenty: 20, thirty: 30,
};
const UNIT: Record<string, number> = { hour: 3600, hours: 3600, minute: 60, minutes: 60, second: 1, seconds: 1 };

/** "approximately eight and a half minutes", "9 minutes and 30 seconds", "22.5 hours" -> seconds. */
export function duration(phrase: string): number {
  const s = phrase.toLowerCase().replace(/^approximately\s+/, '').trim();
  const re = /(\d+(?:\.\d+)?|[a-z]+)(\s+and a half)?\s+(hours?|minutes?|seconds?)/g;
  let total = 0;
  let used = '';
  for (const m of s.matchAll(re)) {
    const n = /^\d/.test(m[1]) ? Number(m[1]) : WORD[m[1]];
    if (n === undefined) return NaN;
    total += (n + (m[2] ? 0.5 : 0)) * UNIT[m[3]];
    used += m[0];
  }
  // everything but the matched parts and joining "and" must be gone
  const rest = s.replace(re, '').replace(/\band\b/g, '').trim();
  return used && !rest ? total : NaN;
}

/** "4:37 p.m. CT" -> "16:37". */
export function clock(quoted: string): string | null {
  const m = /^(\d{1,2}):(\d\d) (a\.m\.|p\.m\.) CT$/.exec(quoted);
  if (!m) return null;
  let h = Number(m[1]) % 12;
  if (m[3] === 'p.m.') h += 12;
  return `${String(h).padStart(2, '0')}:${m[2]}`;
}

const hasNumber = (text: string, n: number) => new RegExp(`(^|[^\\d.])${n}([^\\d.]|$)`).test(text);
const sourceIds = (doc: Obj) => new Set((doc.sources ?? []).map((s: Obj) => s.id));

type Rule = (recs: Map<string, Obj>) => string[];

const ruleFiles: Rule = (recs) => {
  const e: string[] = [];
  const want = FLIGHTS.map(fileName);
  if (JSON.stringify([...recs.keys()].sort()) !== JSON.stringify(want)) e.push(`files ${[...recs.keys()]} != ${want}`);
  for (const n of FLIGHTS) {
    const d = recs.get(fileName(n));
    if (d && d.flight !== n) e.push(`${fileName(n)}: flight ${d.flight}`);
  }
  return e;
};

const ruleConfiguration: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    const want = d.flight <= 11 ? 'block2' : 'v3';
    if (d.configuration !== want) e.push(`${f}: configuration ${d.configuration} != ${want}`);
    const ev = d.configuration_evidence ?? {};
    const quoted = typeof ev.quote === 'string' && ev.quote && typeof ev.locator === 'string' && ev.locator;
    const derived = typeof ev.derivation === 'string' && ev.derivation.startsWith('【推導】');
    if (!quoted && !derived) e.push(`${f}: configuration evidence needs a quote with locator or a 【推導】 derivation`);
    if (!sourceIds(d).has(ev.source)) e.push(`${f}: configuration evidence source ${ev.source} not listed`);
  }
  return e;
};

const ruleSources: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    const ids = new Set<string>();
    if (!Array.isArray(d.sources) || d.sources.length === 0) e.push(`${f}: no sources`);
    for (const s of d.sources ?? []) {
      if (ids.has(s.id)) e.push(`${f}: duplicate source ${s.id}`);
      ids.add(s.id);
      for (const k of ['id', 'publisher', 'title', 'page_date', 'access']) if (typeof s[k] !== 'string' || !s[k]) e.push(`${f}: source ${s.id} lacks ${k}`);
      if (typeof s.url !== 'string' || !s.url.startsWith('https://')) e.push(`${f}: source ${s.id} url`);
      if (typeof s.read !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(s.read)) e.push(`${f}: source ${s.id} read date`);
    }
  }
  return e;
};

const rulePlanned: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    const p = d.planned ?? {};
    if (p.status === 'published') {
      if (!sourceIds(d).has(p.source)) e.push(`${f}: planned source ${p.source} not listed`);
      if (typeof p.locator !== 'string' || !p.locator.includes('All Times Approximate')) e.push(`${f}: planned locator must name the "All Times Approximate" table`);
      const rows: Obj[] = p.events ?? [];
      if (rows.length === 0) e.push(`${f}: published table with no rows`);
      if (rows[0]?.event !== 'liftoff') e.push(`${f}: first planned row is not liftoff`);
      let last = -Infinity;
      for (const r of rows) {
        if (LABEL[r.label] === undefined) e.push(`${f}: unknown table label "${r.label}"`);
        else if (LABEL[r.label] !== r.event) e.push(`${f}: label "${r.label}" is ${LABEL[r.label]}, not ${r.event}`);
        const s = hms(r.t_plus);
        if (Number.isNaN(s)) e.push(`${f}: ${r.event} t_plus "${r.t_plus}" is not hh:mm:ss`);
        else if (s !== r.t_plus_s) e.push(`${f}: ${r.event} t_plus ${r.t_plus} != t_plus_s ${r.t_plus_s}`);
        if (s < last) e.push(`${f}: ${r.event} goes back in time`);
        last = Math.max(last, s);
      }
    } else if (p.status === 'not_published') {
      if (!Array.isArray(p.events) || p.events.length !== 0) e.push(`${f}: unpublished table has rows`);
      if (typeof p.search_log !== 'string' || !DATED.test(p.search_log)) e.push(`${f}: unpublished table needs a dated search_log`);
    } else e.push(`${f}: planned status ${p.status}`);
  }
  return e;
};

const ruleSeparate: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    for (const r of d.planned?.events ?? []) {
      if ('quote' in r || 'locator' in r) e.push(`${f}: planned row ${r.event} carries a recap quote/locator`);
    }
    if (typeof d.actual?.search_log !== 'string' || !DATED.test(d.actual.search_log)) e.push(`${f}: actual needs a dated search_log`);
    const events: Obj[] = d.actual?.events ?? [];
    if (events.length === 0) e.push(`${f}: no actual entries`);
    for (const a of events) {
      if (!ACTUAL.has(a.event)) e.push(`${f}: unknown actual event ${a.event}`);
      if ('label' in a || 't_plus' in a) e.push(`${f}: actual ${a.event} carries a planned-table field`);
      if (typeof a.quote !== 'string' || a.quote.length < 10) e.push(`${f}: actual ${a.event} lacks a quote`);
      if (typeof a.locator !== 'string' || !a.locator) e.push(`${f}: actual ${a.event} lacks a locator`);
      if (!sourceIds(d).has(a.source)) e.push(`${f}: actual ${a.event} source ${a.source} not listed`);
    }
    if (events.filter((a) => a.event === 'liftoff').length !== 1) e.push(`${f}: needs exactly one actual liftoff`);
  }
  return e;
};

const ruleNumbersQuoted: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    for (const a of d.actual?.events ?? []) {
      const q: string = a.quote ?? '';
      const tag = `${f}: actual ${a.event}`;
      if (a.event === 'liftoff') {
        if (a.clock_local === null) {
          if (!String(a.time_note ?? '').includes(NOT_FOUND) || !DATED.test(String(a.search_log ?? ''))) e.push(`${tag}: missing clock needs 【找不到】 and a dated search_log`);
        } else {
          if (typeof a.quoted_time !== 'string' || !q.includes(a.quoted_time)) e.push(`${tag}: quoted_time not in quote`);
          else if (clock(a.quoted_time) !== a.clock_local) e.push(`${tag}: ${a.quoted_time} is not ${a.clock_local}`);
        }
        if (typeof a.date !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(a.date)) e.push(`${tag}: date`);
      } else if (a.t_plus_s === null || a.t_plus_s === undefined) {
        if (!String(a.time_note ?? '').includes(NOT_FOUND)) e.push(`${tag}: no time and no 【找不到】 note`);
      } else {
        if (typeof a.quoted_time !== 'string' || !q.includes(a.quoted_time)) e.push(`${tag}: quoted_time not in quote`);
        else if (duration(a.quoted_time) !== a.t_plus_s) e.push(`${tag}: "${a.quoted_time}" is ${duration(a.quoted_time)} s, not ${a.t_plus_s}`);
        if (a.approximate !== true) e.push(`${tag}: stated times are approximate`);
      }
      if (a.engines) {
        for (const k of ['lit', 'planned']) if (!hasNumber(q, a.engines[k])) e.push(`${tag}: engines.${k} ${a.engines[k]} not in quote`);
        if (!(a.engines.lit <= a.engines.planned)) e.push(`${tag}: more engines lit than planned`);
      }
      if (a.count && !hasNumber(q, a.count.value)) e.push(`${tag}: count ${a.count.value} not in quote`);
      if (a.altitude) {
        if (!q.includes(a.altitude.quoted)) e.push(`${tag}: altitude phrase not in quote`);
        if (!hasNumber(a.altitude.quoted ?? '', a.altitude.km)) e.push(`${tag}: altitude ${a.altitude.km} km not in its phrase`);
      }
    }
  }
  return e;
};

const ruleDeviations: Rule = (recs) => {
  const e: string[] = [];
  for (const [f, d] of recs) {
    const planned = new Set((d.planned?.events ?? []).map((r: Obj) => r.event));
    for (const v of d.deviations ?? []) {
      if (!planned.has(v.planned_event)) e.push(`${f}: deviation names ${v.planned_event}, not a planned row`);
      if (typeof v.quote !== 'string' || !v.quote || typeof v.locator !== 'string' || !v.locator) e.push(`${f}: deviation lacks quote/locator`);
      if (!sourceIds(d).has(v.source)) e.push(`${f}: deviation source ${v.source} not listed`);
    }
  }
  return e;
};

// vehicle.yaml event key -> event name here.
const VEHICLE_KEY: Record<string, string> = { splashdown: 'ship_splashdown' };
const CROSS = [11, 12, 13, 15];
const ruleVehicleCross: Rule = (recs) => {
  const e: string[] = [];
  for (const n of CROSS) {
    const ev: Obj = vehicle.flights?.[`flight${n}`]?.events ?? {};
    const rows: Obj[] = recs.get(fileName(n))?.planned?.events ?? [];
    if (Object.keys(ev).length === 0) e.push(`vehicle.yaml flight${n}: no events`);
    for (const [k, v] of Object.entries(ev)) {
      if (!v.planned) continue;
      const name = VEHICLE_KEY[k] ?? k;
      const hit = rows.filter((r) => r.event === name);
      if (hit.length !== 1) e.push(`flight ${n}: vehicle.yaml ${k} has ${hit.length} matching rows`);
      else if (hit[0].t_plus_s !== v.value) e.push(`flight ${n}: ${k} vehicle.yaml ${v.value} s != table ${hit[0].t_plus_s} s`);
    }
  }
  return e;
};

const f = (n: number) => fileName(n);
const RULES: [string, Rule, (r: Map<string, Obj>) => void][] = [
  ['(1) one file per flight 7–15', ruleFiles, (r) => r.delete(f(9))],
  ['(1) flight number matches file', ruleFiles, (r) => { r.get(f(10))!.flight = 11; }],
  ['(2) Block 2 / V3 marked', ruleConfiguration, (r) => { r.get(f(11))!.configuration = 'v3'; }],
  ['(2) configuration evidence', ruleConfiguration, (r) => { r.get(f(14))!.configuration_evidence.derivation = 'V3 by inference'; }],
  ['(3) sources complete', ruleSources, (r) => { delete r.get(f(12))!.sources[0].read; }],
  ['(3) source url https', ruleSources, (r) => { r.get(f(8))!.sources[0].url = 'http://www.spacex.com/'; }],
  ['(4) label maps to event', rulePlanned, (r) => { r.get(f(13))!.planned.events[2].event = 'hot_staging'; }],
  ['(4) t_plus equals seconds', rulePlanned, (r) => { r.get(f(10))!.planned.events[3].t_plus_s += 1; }],
  ['(4) rows in time order', rulePlanned, (r) => { const ev = r.get(f(15))!.planned.events; [ev[4], ev[5]] = [ev[5], ev[4]]; }],
  ['(4) unpublished table has a search log', rulePlanned, (r) => { r.get(f(7))!.planned.search_log = 'looked'; }],
  ['(4) table locator', rulePlanned, (r) => { r.get(f(11))!.planned.locator = 'timeline'; }],
  ['(5) planned row with a recap quote', ruleSeparate, (r) => { r.get(f(12))!.planned.events[0].quote = 'lifted off'; }],
  ['(5) actual entry with a table time', ruleSeparate, (r) => { r.get(f(12))!.actual.events[1].t_plus = '00:02:22'; }],
  ['(5) actual entry needs a source', ruleSeparate, (r) => { r.get(f(9))!.actual.events[2].source = 'wikipedia'; }],
  ['(5) actual entry needs a quote', ruleSeparate, (r) => { delete r.get(f(14))!.actual.events[3].quote; }],
  ['(6) liftoff clock from quote', ruleNumbersQuoted, (r) => { r.get(f(8))!.actual.events[0].clock_local = '05:30'; }],
  ['(6) T+ from quoted phrase', ruleNumbersQuoted, (r) => { r.get(f(7))!.actual.events.find((a: Obj) => a.event === 'ship_loss_of_signal').t_plus_s = 506; }],
  ['(6) no time needs 【找不到】', ruleNumbersQuoted, (r) => { delete r.get(f(11))!.actual.events[1].time_note; }],
  ['(6) engine count in quote', ruleNumbersQuoted, (r) => { r.get(f(14))!.actual.events.find((a: Obj) => a.event === 'boostback').engines.lit = 32; }],
  ['(6) altitude in quote', ruleNumbersQuoted, (r) => { r.get(f(9))!.actual.events.find((a: Obj) => a.altitude).altitude.km = 2; }],
  ['(6) missing clock is 【找不到】', ruleNumbersQuoted, (r) => { r.get(f(15))!.actual.events[0].time_note = 'n/a'; }],
  ['(7) deviation names a planned row', ruleDeviations, (r) => { r.get(f(15))!.deviations[0].planned_event = 'booster_tower_catch'; }],
  ['(8) vehicle.yaml cross-check', ruleVehicleCross, (r) => { r.get(f(13))!.planned.events.find((x: Obj) => x.event === 'seco').t_plus_s = 486; }],
];

describe('C119 flight timelines: records pass', () => {
  const recs = load();
  for (const [name, rule] of RULES) {
    it(name, () => expect(rule(recs)).toEqual([]));
  }
  it('Flight 15: planned booster catch did not happen and is recorded as a deviation', () => {
    const d = recs.get(f(15))!;
    expect(d.planned.events.some((r: Obj) => r.event === 'booster_catch')).toBe(true);
    expect(d.actual.events.some((a: Obj) => a.event === 'booster_catch')).toBe(false);
    expect(d.deviations.some((v: Obj) => v.planned_event === 'booster_catch')).toBe(true);
  });
});

describe('C119 flight timelines: broken copies are rejected', () => {
  for (const [name, rule, breakIt] of RULES) {
    it(name, () => {
      const recs = new Map([...load()].map(([k, v]) => [k, clone(v)]));
      breakIt(recs);
      expect(rule(recs).length).toBeGreaterThan(0);
    });
  }
});

describe('C119 helpers', () => {
  it('duration phrases', () => {
    expect(duration('approximately eight and a half minutes')).toBe(510);
    expect(duration('Approximately two and a half minutes')).toBe(150);
    expect(duration('approximately 9 minutes and 30 seconds')).toBe(570);
    expect(duration('approximately 382 seconds')).toBe(382);
    expect(duration('22.5 hours')).toBe(81000);
    expect(duration('approximately soon')).toBeNaN();
    expect(duration('46 minutes later')).toBeNaN();
  });
  it('clock times', () => {
    expect(clock('4:37 p.m. CT')).toBe('16:37');
    expect(clock('7:48 a.m. CT')).toBe('07:48');
    expect(clock('12:05 p.m. CT')).toBe('12:05');
    expect(clock('12:05 a.m. CT')).toBe('00:05');
    expect(clock('16:37')).toBeNull();
  });
  it('hh:mm:ss', () => {
    expect(hms('22:32:34')).toBe(81154);
    expect(hms('1:02:03')).toBeNaN();
  });
});
