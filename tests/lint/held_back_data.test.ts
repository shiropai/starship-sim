// Ruling 140, section 3 — validation data that nobody may look at before the limits
// and the inputs are committed are kept apart from their sources.
//
// Pass: a record of data/reference with `held_back` names a file beside it whose name
// has "held-back", its SHA-256, the number of points, the unit and the page, and
// carries no reading of its own (no values, points, rows, quote or list of numbers);
// the file is there, is the one of the hash, and says in its first line what it is for,
// which ruling holds it and when it may be opened; no held-back file is without a
// record. Each rule has a counterexample. Messages name files and records only,
// never a reading.
// NOT covered: whether somebody has looked.
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

type Rec = Record<string, unknown>;
type Read = (path: string) => string | undefined;
const root = fileURLToPath(new URL('../../', import.meta.url));
const READINGS = ['value', 'values', 'points', 'rows', 'quote', 'data', 'readings'];
const FIRST_LINE = /^# held back: .+; ruling-\d{4}-\d{2}-\d{2}-\d+\S*; open when .+/;

const isRecord = (x: unknown): x is Rec => typeof x === 'object' && x !== null && !Array.isArray(x);
const numbers = (x: unknown): boolean => Array.isArray(x) && x.some((v) => typeof v === 'number' || numbers(v));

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
  const err = Object.entries(rec).filter(([k, v]) => k !== 'held_back' && (READINGS.includes(k) || numbers(v))).map(([k]) => `${place}: reading in the source file (${k})`);
  if (Object.keys(h).sort().join() !== 'file,page,points,sha256,unit') err.push(`${place}: held_back has other fields`);
  if (!Number.isInteger(h.points) || !Number.isInteger(h.page) || typeof h.unit !== 'string') err.push(`${place}: points, page or unit`);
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
  for (const [i, b] of broken.entries()) {
    expect(b.length, `case ${i}`).toBeGreaterThan(0);
    expect(b.join()).not.toMatch(/77\d/);
  }
  expect(held({ records: [good, { id: 'other', values: [1] }] }, 'f').map(([place]) => place)).toEqual(['f.records[tank]']);
});
