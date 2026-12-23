// Spec §16.6 ↔ data/validation.yaml `allocation`: the two copies of the
// calibration/validation allocation agree row by row (spec §16.5 item 4).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const spec = readFileSync(root + 'docs/SPEC.md', 'utf8');
const registry = parse(readFileSync(root + 'data/validation.yaml', 'utf8'));

type Alloc = { id: string; calibrate: string[]; validate: string[]; tunable: string[]; tunable_pending?: string[]; gate: string; report_only_intervals?: string[] };

function table(md: string, idCell = /^\|\s*(A\d+)\s*\|/): Map<string, string[]> {
  const start = md.search(/^#{1,6}\s+16\.6\b/m);
  if (start < 0) throw new Error('§16.6 not found');
  const rest = md.slice(start).split('\n').slice(1);
  const end = rest.findIndex((l) => /^#{1,6}\s/.test(l));
  const rows = new Map<string, string[]>();
  for (const line of end < 0 ? rest : rest.slice(0, end)) {
    const m = idCell.exec(line);
    if (!m) continue;
    const cells = line.split(/(?<!\\)\|/).slice(1, -1).map((c) => c.trim().replace(/\\([_*\[\]|`])/g, '$1'));
    // only the 8-column allocation tables; other §16.6 tables (e.g. the
    // calibration-observables table) also start rows with an ID
    if (cells.length === 8) rows.set(m[1], cells);
  }
  return rows;
}

// Parameter paths in a cell (e.g. super_heavy.dry_mass_block2); numbers such
// as 1e−6 or 3.6 are not paths because a path starts with a letter.
export function paths(cell: string): string[] {
  return [...new Set(cell.match(/\b[a-z][a-z_0-9]*(?:\.[a-z_0-9]+)+/g) ?? [])].sort();
}

// "Flight 5、7" → flight5, flight7 ; ignores dates and other numbers.
export function flights(cell: string): string[] {
  const out: string[] = [];
  for (const m of cell.matchAll(/Flight\s+(\d+)((?:、\d+)*)/g)) {
    out.push(`flight${m[1]}`, ...m[2].split('、').filter(Boolean).map((n) => `flight${n}`));
  }
  return out.sort();
}

function gateClass(cell: string): string {
  if (cell.startsWith('只報告')) return 'report_only';
  if (cell.startsWith('不作驗證')) return 'none';
  if (cell.includes('求解器收斂')) return 'convergence';
  return 'gated';
}
const yamlGate = (g: string) => (g === 'interval' || g === 'threshold' ? 'gated' : g);

const rows = table(spec);
const alloc: Alloc[] = registry.allocation;

it('§16.6 and validation.yaml list the same rows', () => {
  expect([...rows.keys()].sort()).toEqual(alloc.map((a) => a.id).sort());
});

it.each(alloc.map((a) => [a.id, a] as const))('%s matches §16.6', (id, a) => {
  // columns: ID | item | calibrate | validate | tunable | boundary | gate | basis
  const r = rows.get(id)!;
  expect(r).toHaveLength(8);
  expect(flights(r[2]), 'calibrate').toEqual([...a.calibrate].sort());
  expect(flights(r[3]), 'validate').toEqual([...a.validate].sort());
  expect(paths(r[4]), 'tunable (spec review 7 R7-2)').toEqual([...a.tunable, ...(a.tunable_pending ?? [])].sort());
  expect(gateClass(r[6]), 'gate').toBe(yamlGate(a.gate));
});

// Supervisor ruling 28 section 7: the MECO → hot staging interval is report-only.
const INTERVAL_TEXT: Record<string, string> = { meco_to_hot_staging: 'MECO→熱分離間隔' };
const reportOnly = (cell: string) => Object.keys(INTERVAL_TEXT).filter((k) => cell.includes(INTERVAL_TEXT[k] + '只報告'));

it('§16.6 and validation.yaml agree on the report-only intervals', () => {
  for (const a of alloc) expect(reportOnly(rows.get(a.id)![6]), a.id).toEqual(a.report_only_intervals ?? []);
  expect(alloc.filter((a) => a.report_only_intervals).map((a) => a.id)).toEqual(['A1', 'A6']);
  // counterexample: the wording that gated the interval is not read as report-only
  expect(reportOnly('Max-Q 時間 ±3%；MECO→熱分離間隔依上方時間門檻')).toEqual([]);
});

// Nicholas 2026-12-22: Flight 13 becomes the V3 flight-programme input only when
// every condition holds; until then the allocation in force must not change.
type Pending = { status: string; conditions: Record<string, boolean>; rows: (Alloc & { boundary: string[] })[] };

export function pendingErrors(p: Pending, inForce: Alloc[]): string[] {
  const errors: string[] = [];
  if (p.status !== 'pending') errors.push('status must be pending: rows in force belong in allocation');
  if (Object.values(p.conditions).every(Boolean)) errors.push('all conditions hold: move the rows to allocation');
  const a6 = inForce.find((a) => a.id === 'A6');
  if (a6?.validate.join() !== 'flight13,flight15') errors.push('A6 in force must stay Flights 13 and 15');
  if (inForce.some((a) => a.id === 'A18')) errors.push('A18 is in force before its conditions hold');
  const inputs = p.rows.flatMap((x) => x.boundary);
  for (const x of p.rows) for (const f of x.validate) if (inputs.includes(f)) errors.push(`${f} is both input and hold-out`);
  return errors;
}

it('§16.6 and validation.yaml agree on the conditional change, and it is not in force', () => {
  const p: Pending = registry.pending_allocation;
  const pr = table(spec, /^\|\s*(A\d+)（待生效）\s*\|/);
  expect([...pr.keys()].sort()).toEqual(p.rows.map((x) => x.id).sort());
  for (const x of p.rows) {
    const c = pr.get(x.id)!;
    expect(flights(c[2]), `${x.id} calibrate`).toEqual(x.calibrate);
    expect(flights(c[3]), `${x.id} validate`).toEqual(x.validate);
    expect(paths(c[4]), `${x.id} tunable`).toEqual(x.tunable);
    expect(flights(c[5]), `${x.id} boundary`).toEqual(x.boundary);
    expect(gateClass(c[6]), `${x.id} gate`).toBe(yamlGate(x.gate));
    expect(reportOnly(c[6]), `${x.id} intervals`).toEqual(x.report_only_intervals ?? []);
  }
  expect(pendingErrors(p, alloc)).toEqual([]);
  // counterexamples: applied early, conditions met but not moved, Flight 13 used twice
  expect(pendingErrors(p, alloc.map((a) => (a.id === 'A6' ? { ...a, validate: ['flight15', 'flight16'] } : a)))).toHaveLength(1);
  expect(pendingErrors({ ...p, conditions: { all: true } }, alloc)).toHaveLength(1);
  expect(pendingErrors({ ...p, rows: p.rows.map((x) => (x.id === 'A6' ? { ...x, validate: ['flight13', 'flight15'] } : x)) }, alloc)).toHaveLength(1);
});

it('the path parser reads parameter paths and skips numbers', () => {
  expect(paths('super_heavy.dry_mass_block2（乾重）；待建：x.y_z；殘差 ≤ 1e−6、O/F 3.6')).toEqual(['super_heavy.dry_mass_block2', 'x.y_z']);
  expect(paths('無')).toEqual([]);
});

it('the flight parser ignores dates and reads lists', () => {
  expect(flights('Flight 8（2025-03-06，B15）')).toEqual(['flight8']);
  expect(flights('不校準（影片量測）：Flight 5、7')).toEqual(['flight5', 'flight7']);
  expect(flights('待定')).toEqual([]);
});
