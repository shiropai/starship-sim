// Ruling 140, section 3 — validation data that nobody may look at before the limits
// and the inputs are committed are kept apart from their sources.
//
// Pass: a record of data/reference with `held_back` names a file beside it whose name
// has "held-back", its SHA-256, the number of points, the unit and the page. At every
// depth it holds only fields of a list of allowed names (ruling 141, section 5):
// numbers stand only in page numbers, the file size and test conditions; other texts
// hold no digit, except names, numbers of reports and dates, which hold no number with
// a unit;
// the file is there, is the one of the hash, and says in its first line what it is for,
// which ruling holds it and when it may be opened; no held-back file is without a
// record. Each rule has a counterexample. Messages name files and records only,
// never a reading.
// NOT covered: whether somebody has looked; a reading called a test condition; a
// reading in a comment or in another file.
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { passes } from './heldBack';

type Rec = Record<string, unknown>;
type Read = (path: string) => string | undefined;
const root = fileURLToPath(new URL('../../', import.meta.url));
const PAGES = ['page', 'pdf_page', 'page_pdf', 'page_printed', 'bytes'];
const PLAIN = ['what', 'category', 'source_kind', 'author', 'publisher'];
const NAMES = ['id', 'document', 'secondary_of', 'title', 'report', 'date', 'url', 'ntrs_id', 'sha256', 'read_date', 'page_offset_note', 'number', 'measurement'];
const NUMBER_WITH_UNIT = /\d\s*(%|°|deg\b|[kM]?Pa\b|k?bar\b|psi|atm\b|[KFRsm]\b|k?g\b|lb|kW|MW|W\b)/;
const FIRST_LINE = /^# held back: .+; ruling-\d{4}-\d{2}-\d{2}-\d+\S*; open when .+/;

const isRecord = (x: unknown): x is Rec => typeof x === 'object' && x !== null && !Array.isArray(x);
const isNumeric = (x: unknown): boolean => typeof x === 'number' || (Array.isArray(x) && x.length > 0 && x.every(isNumeric));

/** A test condition: its name says so, and it holds a number, a unit and its pages. */
function conditionFaults(c: unknown, place: string): string[] {
  if (!isRecord(c)) return [`${place}: no record`];
  const err = Object.keys(c).sort().join() === 'name,page_pdf,page_printed,unit,value' ? [] : [`${place}: other fields`];
  if (typeof c.name !== 'string' || !/^condition_[a-z]/.test(c.name)) err.push(`${place}: name`);
  if (!isNumeric(c.value)) err.push(`${place}: value`);
  if (typeof c.unit !== 'string' || /(^|\s)-?[\d.]/.test(c.unit)) err.push(`${place}: unit`);
  if (!Number.isInteger(c.page_pdf) || !Number.isInteger(c.page_printed)) err.push(`${place}: page`);
  return err;
}

/** What a record may hold beside `held_back`, at every depth. The message names the field only. */
function fieldFaults(rec: Rec, place: string): string[] {
  return Object.entries(rec).filter(([k]) => k !== 'held_back').flatMap(([k, v]) => {
    const at = `${place}.${k}`;
    if (k === 'source' || k === 'figure') return isRecord(v) ? fieldFaults(v, at) : [`${at}: no record`];
    if (k === 'conditions') return Array.isArray(v) ? v.flatMap((c, i) => conditionFaults(c, `${at}[${i}]`)) : [`${at}: no list`];
    if (k === 'analog') return typeof v === 'boolean' ? [] : [`${at}: not true or false`];
    if (PAGES.includes(k)) return Number.isInteger(v) ? [] : [`${at}: no whole number`];
    if (PLAIN.includes(k)) return typeof v === 'string' && !/\d/.test(v) ? [] : [`${at}: a digit, or no text`];
    if (NAMES.includes(k)) return typeof v === 'string' && !NUMBER_WITH_UNIT.test(v) ? [] : [`${at}: a number with a unit, or no text`];
    return [`${place}: field not allowed (${/\d{2}/.test(k) ? 'name not printed' : k})`];
  });
}

/** Every record with `held_back`, with the place it stands in. */
function held(x: unknown, place: string): [string, Rec][] {
  if (Array.isArray(x)) return x.flatMap((v, i) => held(v, `${place}[${isRecord(v) && typeof v.id === 'string' ? v.id : i}]`));
  if (!isRecord(x)) return [];
  const here: [string, Rec][] = 'held_back' in x ? [[place, x]] : [];
  return [...here, ...Object.entries(x).filter(([k]) => k !== 'held_back').flatMap(([k, v]) => held(v, `${place}.${k}`))];
}

function faults(source: string, place: string, rec: Rec, read: Read): string[] {
  const h = rec.held_back;
  if (!isRecord(h)) return [`${place}: held_back is no record`];
  const err = fieldFaults(rec, place);
  if (Object.keys(h).sort().join() !== 'file,page,points,sha256,unit') err.push(`${place}: held_back has other fields`);
  if (!Number.isInteger(h.points) || !Number.isInteger(h.page) || typeof h.unit !== 'string' || /\d\.\d/.test(h.unit)) err.push(`${place}: points, page or unit`);
  if (typeof h.file !== 'string' || !/^[^/]*held-back[^/]*$/.test(h.file)) return [...err, `${place}: name of the file`];
  const text = read(join(dirname(source), h.file));
  if (text === undefined) return [...err, `${place}: no file`];
  if (createHash('sha256').update(text).digest('hex') !== h.sha256) err.push(`${place}: not the file of the hash`);
  if (!FIRST_LINE.test(text.split('\n')[0])) err.push(`${place}: first line of the file`);
  return err;
}

const files = readdirSync(join(root, 'data'), { recursive: true, encoding: 'utf8' }).map((f) => join('data', f));
const readRepo: Read = (p) => (files.includes(p) ? readFileSync(join(root, p), 'utf8') : undefined);

it('held-back readings are apart from their sources, and every such file has a record', () => {
  const sources = files.filter((f) => /\.(ya?ml|json)$/.test(f) && !f.includes('held-back')).map((f) => [f, readRepo(f)!] as const).filter(([, text]) => /\bheld_back\b/.test(text));
  const records = sources.flatMap(([f, text]) => held(parse(text), f).map(([place, rec]) => ({ f, place, rec })));
  expect(records.flatMap(({ f, place, rec }) => faults(f, place, rec, readRepo))).toEqual([]);
  const named = records.map(({ f, rec }) => join(dirname(f), String((rec.held_back as Rec).file)));
  expect(files.filter((f) => f.includes('held-back')).filter((f) => named.filter((n) => n === f).length !== 1)).toEqual([]);
});

it('each way to break the rule is found, without a reading in the message', () => {
  const text = '# held back: check of the tank model; ruling-2026-12-31-140; open when limits and inputs are committed\n777.125\n';
  const sha256 = createHash('sha256').update(text).digest('hex');
  const good: Rec = { id: 'tank', held_back: { file: 'tank.held-back.csv', sha256, points: 1, unit: 'Pa', page: 3 } };
  const read: Read = (p) => (p === 'data/x/tank.held-back.csv' ? text : undefined);
  const check = (change: Rec, back: Rec = {}, r: Read = read) =>
    faults('data/x/sources.yaml', 'tank', { ...good, ...change, held_back: { ...(good.held_back as Rec), ...back } }, r);
  expect(check({})).toEqual([]);
  const broken = [
    check({ values: [777.125] }), check({ quote: 'was 777.125' }), check({ curve: [[1, 777.125]] }), check({}, { mean: 777.125 }), check({}, { points: 'few' }),
    check({}, { file: 'tank.csv' }), check({}, {}, () => undefined), check({}, {}, () => text.replace('777', '778')),
    check({}, { sha256: createHash('sha256').update('777.125\n').digest('hex') }, () => '777.125\n'),
  ];
  // ruling 141, section 5: the six that the first version let through, then other places
  const condition = { name: 'condition_fill', value: 80, unit: '%', page_pdf: 3, page_printed: 1 };
  expect(check({ what: 'pressure of a tank', source: { title: 'Tank test 7 of 1977', bytes: 777 }, conditions: [condition] })).toEqual([]);
  broken.push(
    check({ summary: { max: 777.125 } }), check({ derived: { mean: 777.125 } }), check({ claims: ['777.125 Pa'] }), check({ note: 'at most 777.125 Pa' }), check({ peak: 777.125 }), check({ digitization: { values: [777.125] } }),
    check({ source: { title: 'Tank test', peak: 777.125 } }), check({ source: { title: 'Tank test, peak 777.125 Pa' } }), check({ what: 'peak 777.125' }), check({ what: 777.125 }), check({ figure: { page: 777.125 } }), check({ peak_777_125: true }),
    check({ conditions: [{ ...condition, name: 'peak' }] }), check({ conditions: [{ ...condition, note: '777.125' }] }), check({ conditions: [{ ...condition, value: { peak: 777.125 } }] }), check({ conditions: [{ ...condition, unit: '777.125 Pa' }] }),
    check({}, { unit: '777.125 Pa' }),
  );
  for (const [i, b] of broken.entries()) {
    expect(b.length, `case ${i}`).toBeGreaterThan(0);
    expect(b.join()).not.toMatch(/77\d/);
  }
  // the wrapper of the tests that hold readings says only whether a check passed
  expect([passes(() => expect(777.125).toBe(777.125)), passes(() => expect(777.125).toBe(1))]).toEqual([true, false]);
  expect(held({ records: [good, { id: 'other', values: [1] }] }, 'f').map(([place]) => place)).toEqual(['f.records[tank]']);
});
