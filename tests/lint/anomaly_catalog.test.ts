// C117/C139 data — actual anomalies and failures of Starship Flights 1–15
// (spec §16.9 C117, C139; Duet D-44). Records: data/reference/anomalies/catalog.yaml,
// schema and verdict rules in data/reference/anomalies/README.md.
// Pass conditions (fixed before the records were written):
//  (1) exactly one entry per flight, Flights 1–15 in order;
//  (2) Flights 1–6 are block1, 7–11 block2 and 12–15 v3, each with evidence
//      (a quote with a locator, or a derivation marked 【推導】) citing a listed
//      source;
//  (3) every source has a unique id, publisher SpaceX or FAA, https url, title,
//      page date and read date, and every listed source is used;
//  (4) a flight with no anomaly says so with a note, the listed sources it
//      checked and a dated search_log;
//      a flight with anomalies has no such block;
//  (5) every anomaly has an id Fnn-kk numbered in order, a vehicle, phase,
//      subsystem and at least one type from the fixed vocabularies, and the
//      checkpoint that its subsystem maps to (C117 propulsion, C139 other);
//  (6) every anomaly has a verbatim quote, a listed source and a paragraph
//      locator;
//  (7) time: a stated time is the quoted phrase converted to seconds (the
//      phrase is in the quote; "approximately", "more than", "just under"
//      etc. set approximate and bound); a reference to another anomaly points
//      to an earlier one of the same flight; no stated time says 【找不到】;
//  (8) official cause: "published" needs at least one root-cause finding
//      quoted from a listed source of the same publisher; otherwise the status
//      is exactly 原因未公開 with a note and no root-cause finding;
//  (9) every number in a record is the flight number or a time converted from
//      its quote; no other numeric field exists;
// (10) coverage: the dispatch's kinds (engine out, leak, fire, loss of signal,
//      flight termination, catch abort) each occur at least once.
// Each rule is also run on a broken copy of the records, which it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, any>;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const DOC = parse(readFileSync(root + 'data/reference/anomalies/catalog.yaml', 'utf8')) as Obj;

const FLIGHTS = Array.from({ length: 15 }, (_, i) => i + 1);
const CONFIG = (n: number) => (n <= 6 ? 'block1' : n <= 11 ? 'block2' : 'v3');
const VEHICLE = ['booster', 'ship', 'integrated', 'ground', 'unstated'];
const PHASE = ['liftoff', 'ascent', 'boostback', 'coast', 'descent', 'landing_burn', 'entry'];
const TYPES = [
  'engine_out', 'engine_relight_failure', 'early_shutdown', 'leak', 'fire', 'energetic_event',
  'loss_of_signal', 'loss_of_control', 'fts', 'breakup', 'catch_abort', 'hard_splashdown',
  'skipped_objective', 'pad_damage',
];
const CHECKPOINT: Record<string, string> = {
  propulsion: 'C117', propellant_feed: 'C117', pressurization: 'C117',
  avionics: 'C139', gnc: 'C139', rcs: 'C139', structure: 'C139', fts: 'C139',
  thermal_protection: 'C139', ground_systems: 'none', launch_pad: 'none',
};
const REFS = ['liftoff', 'engine_ignition', 'ship_ascent_burn_start'];
const UNPUBLISHED = '原因未公開';
const REQUIRED_KINDS = ['engine_out', 'leak', 'fire', 'loss_of_signal', 'fts', 'catch_abort'];
const DATE = /^\d{4}-\d{2}-\d{2}$/;

// Spoken duration -> seconds ("three and a half minutes" -> 210,
// "eight minutes and 20 seconds" -> 500, "22.5 hours" -> 81000).
const WORD: Record<string, number> = {
  one: 1, two: 2, three: 3, four: 4, five: 5, six: 6, seven: 7, eight: 8, nine: 9, ten: 10,
  eleven: 11, twelve: 12, thirteen: 13, fourteen: 14, fifteen: 15, twenty: 20, thirty: 30,
  forty: 40, fifty: 50, sixty: 60,
};
const UNIT: Record<string, number> = { second: 1, minute: 60, hour: 3600 };
export function spoken(text: string): number | null {
  const re = /\b(\d+(?:\.\d+)?|[a-z]+)( and a half)? (second|minute|hour)s?\b/gi;
  let total = 0;
  let found = false;
  for (const m of text.matchAll(re)) {
    const w = m[1].toLowerCase();
    const n = /^\d/.test(w) ? Number(w) : WORD[w];
    if (n === undefined) continue;
    total += (n + (m[2] ? 0.5 : 0)) * UNIT[m[3].toLowerCase()];
    found = true;
  }
  return found ? Math.round(total * 1000) / 1000 : null;
}
export function hedge(text: string): { approximate: boolean; bound?: 'lower' | 'upper' } {
  const t = text.toLowerCase();
  const bound = /more than|just over/.test(t) ? 'lower' : /just under|less than|nearly/.test(t) ? 'upper' : undefined;
  const approximate = bound !== undefined || /approximately|roughly|about/.test(t);
  return bound ? { approximate, bound } : { approximate };
}

const allAnoms = (d: Obj) => (d.flights as Obj[]).flatMap((f) => f.anomalies as Obj[]);
const srcMap = (d: Obj) => new Map((d.sources as Obj[]).map((s) => [s.id, s]));

type Rule = (d: Obj) => string[];
const RULES: Array<[string, Rule, (d: Obj) => void]> = [
  ['(1) one entry per flight, 1–15 in order', (d) => {
    const got = (d.flights as Obj[]).map((f) => f.flight);
    return JSON.stringify(got) === JSON.stringify(FLIGHTS) ? [] : [`flights ${got.join(',')}`];
  }, (d) => { d.flights.splice(4, 1); }],

  ['(2) configuration and its evidence', (d) => {
    const s = srcMap(d);
    const e: string[] = [];
    for (const f of d.flights as Obj[]) {
      if (f.configuration !== CONFIG(f.flight)) e.push(`F${f.flight} configuration ${f.configuration}`);
      const ev = f.configuration_evidence ?? {};
      if (!s.has(ev.source)) e.push(`F${f.flight} evidence source ${ev.source}`);
      const quoted = typeof ev.quote === 'string' && ev.quote.length > 0 && typeof ev.locator === 'string';
      const derived = typeof ev.derivation === 'string' && ev.derivation.startsWith('【推導】');
      if (quoted === derived) e.push(`F${f.flight} evidence must be one quote+locator or one 【推導】 derivation`);
    }
    return e;
  }, (d) => { d.flights[8].configuration = 'v3'; }],

  ['(3) sources complete, unique and all used', (d) => {
    const e: string[] = [];
    const ids = (d.sources as Obj[]).map((s) => s.id);
    if (new Set(ids).size !== ids.length) e.push('duplicate source id');
    for (const s of d.sources as Obj[]) {
      if (!['SpaceX', 'FAA'].includes(s.publisher)) e.push(`${s.id} publisher`);
      if (!/^https:\/\/www\.(spacex|faa)\.gov|^https:\/\/www\.spacex\.com/.test(s.url ?? '')) e.push(`${s.id} url`);
      if (!s.title) e.push(`${s.id} title`);
      if (!s.page_date) e.push(`${s.id} page_date`);
      if (!DATE.test(s.read ?? '')) e.push(`${s.id} read`);
      if (!s.access) e.push(`${s.id} access`);
    }
    const used = new Set<string>();
    for (const f of d.flights as Obj[]) {
      used.add(f.configuration_evidence.source);
      for (const id of f.none_stated?.sources_checked ?? []) used.add(id);
      for (const a of f.anomalies as Obj[]) {
        used.add(a.source);
        for (const x of a.extra_quotes ?? []) used.add(x.source);
        for (const x of a.official_cause?.findings ?? []) used.add(x.source);
      }
    }
    for (const id of ids) if (!used.has(id)) e.push(`${id} unused`);
    return e;
  }, (d) => { d.sources[2].read = 'Dec 13'; }],

  ['(4) flights without anomalies say so with a dated search_log', (d) => {
    const e: string[] = [];
    for (const f of d.flights as Obj[]) {
      const empty = (f.anomalies as Obj[]).length === 0;
      if (empty) {
        const n = f.none_stated;
        if (!n?.note || !Array.isArray(n.search_log) || n.search_log.length === 0) e.push(`F${f.flight} none_stated`);
        const s = srcMap(d);
        if (!Array.isArray(n?.sources_checked) || n.sources_checked.length === 0) e.push(`F${f.flight} sources_checked`);
        else for (const id of n.sources_checked) if (!s.has(id)) e.push(`F${f.flight} sources_checked ${id}`);
        else for (const l of n.search_log) if (!/^\d{4}-\d{2}-\d{2} /.test(l)) e.push(`F${f.flight} undated log`);
      } else if (f.none_stated) e.push(`F${f.flight} has anomalies and none_stated`);
    }
    return e;
  }, (d) => { delete d.flights[3].none_stated; }],

  ['(5) ids, vocabularies and checkpoint mapping', (d) => {
    const e: string[] = [];
    for (const f of d.flights as Obj[]) {
      (f.anomalies as Obj[]).forEach((a, i) => {
        const id = `F${String(f.flight).padStart(2, '0')}-${String(i + 1).padStart(2, '0')}`;
        if (a.id !== id) e.push(`${a.id} should be ${id}`);
        if (!VEHICLE.includes(a.vehicle)) e.push(`${a.id} vehicle ${a.vehicle}`);
        if (!PHASE.includes(a.phase)) e.push(`${a.id} phase ${a.phase}`);
        if (!Array.isArray(a.types) || a.types.length === 0) e.push(`${a.id} no types`);
        else {
          if (new Set(a.types).size !== a.types.length) e.push(`${a.id} duplicate type`);
          for (const t of a.types) if (!TYPES.includes(t)) e.push(`${a.id} type ${t}`);
        }
        if (!(a.subsystem in CHECKPOINT)) e.push(`${a.id} subsystem ${a.subsystem}`);
        else if (a.checkpoint !== CHECKPOINT[a.subsystem]) e.push(`${a.id} checkpoint ${a.checkpoint}`);
      });
    }
    return e;
  }, (d) => { d.flights[1].anomalies[0].checkpoint = 'C139'; }],

  ['(6) quote, source and locator on every record', (d) => {
    const s = srcMap(d);
    const e: string[] = [];
    for (const a of allAnoms(d)) {
      const items = [a, ...(a.extra_quotes ?? [])];
      for (const x of items) {
        if (typeof x.quote !== 'string' || x.quote.trim().length < 10) e.push(`${a.id} quote`);
        if (!s.has(x.source)) e.push(`${a.id} source ${x.source}`);
        if (!/paragraph|bullet/.test(x.locator ?? '')) e.push(`${a.id} locator`);
      }
    }
    return e;
  }, (d) => { d.flights[6].anomalies[1].locator = ''; }],

  ['(7) times come from the quote', (d) => {
    const e: string[] = [];
    for (const f of d.flights as Obj[]) {
      const seen: string[] = [];
      for (const a of f.anomalies as Obj[]) {
        const t = a.time ?? {};
        if (t.seconds === null) {
          if (typeof t.note !== 'string' || !t.note.startsWith('【找不到】')) e.push(`${a.id} null time needs 【找不到】`);
          if ('quoted_time' in t || 'reference' in t) e.push(`${a.id} null time with quoted_time/reference`);
        } else {
          const q: string = t.quoted_time ?? '';
          if (!q || !a.quote.includes(q)) e.push(`${a.id} quoted_time not in quote`);
          if (spoken(q) !== t.seconds) e.push(`${a.id} ${t.seconds} s != "${q}" (${spoken(q)})`);
          const h = hedge(q);
          if (t.approximate !== h.approximate) e.push(`${a.id} approximate`);
          if ((t.bound ?? undefined) !== h.bound) e.push(`${a.id} bound`);
          const r: string = t.reference ?? '';
          if (r.startsWith('after:')) {
            if (!seen.includes(r.slice(6))) e.push(`${a.id} reference ${r} not an earlier anomaly`);
          } else if (!REFS.includes(r)) e.push(`${a.id} reference ${r}`);
        }
        seen.push(a.id);
      }
    }
    return e;
  }, (d) => { d.flights[1].anomalies[0].time.seconds = 240; }],

  ['(8) official cause published with a root finding, or 原因未公開', (d) => {
    const s = srcMap(d);
    const e: string[] = [];
    for (const a of allAnoms(d)) {
      const c = a.official_cause ?? {};
      const fs = (c.findings ?? []) as Obj[];
      for (const x of fs) {
        if (!['root', 'proximate'].includes(x.level)) e.push(`${a.id} finding level`);
        const src = s.get(x.source);
        if (!src) e.push(`${a.id} finding source ${x.source}`);
        else if (src.publisher !== x.publisher) e.push(`${a.id} finding publisher`);
        if (typeof x.quote !== 'string' || x.quote.length < 10 || !x.locator) e.push(`${a.id} finding quote/locator`);
      }
      const roots = fs.filter((x) => x.level === 'root').length;
      if (c.status === 'published') {
        if (roots === 0) e.push(`${a.id} published without a root finding`);
      } else if (c.status === UNPUBLISHED) {
        if (roots > 0) e.push(`${a.id} 原因未公開 with a root finding`);
        if (typeof c.note !== 'string' || c.note.length < 10) e.push(`${a.id} 原因未公開 needs a note`);
      } else e.push(`${a.id} status ${c.status}`);
    }
    return e;
  }, (d) => { d.flights[11].anomalies[0].official_cause = { status: 'unknown' }; }],

  ['(9) no number without a quote', (d) => {
    const e: string[] = [];
    const walk = (x: unknown, path: string) => {
      if (typeof x === 'number' && !/^flights\.\d+\.flight$|\.time\.seconds$/.test(path)) e.push(`number at ${path}`);
      else if (Array.isArray(x)) x.forEach((v, i) => walk(v, `${path}.${i}`));
      else if (x && typeof x === 'object') for (const [k, v] of Object.entries(x)) walk(v, path ? `${path}.${k}` : k);
    };
    walk(d, '');
    return e;
  }, (d) => { d.flights[2].anomalies[1].altitude_m = 462; }],

  ['(10) every kind named in the dispatch occurs', (d) => {
    const have = new Set(allAnoms(d).flatMap((a) => a.types as string[]));
    return REQUIRED_KINDS.filter((k) => !have.has(k)).map((k) => `no ${k}`);
  }, (d) => {
    for (const a of allAnoms(d)) a.types = (a.types as string[]).map((t) => (t === 'catch_abort' ? 'early_shutdown' : t));
  }],
];

describe('C117/C139 anomaly catalog, Flights 1–15 (D-44)', () => {
  for (const [name, rule] of RULES) it(name, () => expect(rule(DOC)).toEqual([]));

  it('the catalog is not empty and every flight with a published report has a root cause', () => {
    expect(allAnoms(DOC).length).toBeGreaterThanOrEqual(30);
    // Flights whose official investigation findings were read (SpaceX report or FAA closure).
    for (const n of [2, 3, 7, 8, 9, 12]) {
      const f = (DOC.flights as Obj[]).find((x) => x.flight === n)!;
      const roots = (f.anomalies as Obj[]).flatMap((a) => (a.official_cause.findings ?? []) as Obj[])
        .filter((x) => x.level === 'root');
      expect(roots.length, `F${n}`).toBeGreaterThan(0);
    }
  });
});

describe('each rule rejects a broken copy (counterexamples)', () => {
  for (const [name, rule, breakIt] of RULES) {
    it(name, () => {
      const bad = clone(DOC);
      breakIt(bad);
      expect(rule(bad).length).toBeGreaterThan(0);
    });
  }
});

describe('helpers', () => {
  it('spoken durations', () => {
    expect(spoken('more than three and a half minutes into the flight')).toBe(210);
    expect(spoken('just over eight minutes and 20 seconds into flight')).toBe(500);
    expect(spoken('approximately 382 seconds into flight')).toBe(382);
    expect(spoken('237.474 seconds after engine ignition')).toBe(237.474);
    expect(spoken('22.5 hours prior')).toBe(81000);
    expect(spoken('roughly 49 minutes into the mission')).toBe(2940);
    expect(spoken('during ascent')).toBeNull();
  });
  it('hedges', () => {
    expect(hedge('more than three and a half minutes')).toEqual({ approximate: true, bound: 'lower' });
    expect(hedge('just under seven minutes')).toEqual({ approximate: true, bound: 'upper' });
    expect(hedge('approximately 46 minutes')).toEqual({ approximate: true });
    expect(hedge('237.474 seconds after engine ignition')).toEqual({ approximate: false });
  });
});
