// C97 — vehicle overall data (spec §16.9 C97; Gemini G-01, supervisor review
// G-01-review-2). Pass: (1) every value still unofficial in data/vehicle.yaml
// has a search log that records the C97 re-check of the four primary documents
// (SpaceX pages, FAA 2025/04 Tiered EA, 2026/01 LC-39A EIS, 2026/02 RTLS EA),
// or, for the pad and Flight 11 values, the G-03 / G-02 search; (2) the
// README count and the overview of docs/CHECKPOINTS.md (counts, spec revision)
// match the register rows and the spec; (3)
// §13 states the 140 total and the C23 note names C99 (not C75) as the
// source of the propellant inlet temperature.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const read = (p: string) => readFileSync(root(p), 'utf8');
const vehicle = parse(read('data/vehicle.yaml'));
const spec = read('docs/SPEC.md');
const readme = read('README.md');
const checkpoints = read('docs/CHECKPOINTS.md');

type Entry = { status?: string; search_log?: string };
function unofficial(node: unknown, path = ''): [string, Entry][] {
  if (!node || typeof node !== 'object') return [];
  const e = node as Entry;
  if (e.status === 'unofficial') return [[path, e]];
  return Object.entries(node).flatMap(([k, v]) => unofficial(v, path ? `${path}.${k}` : k));
}

const C97_LOG = /C97 2026-12-11: G-01 row #\d+ .*FAA 2025\/04 Boca Chica Tiered EA.*2026\/01 LC-39A Final EIS.*2026\/02 .*RTLS Final Tiered EA/;
const OTHER_SEARCH: Record<string, RegExp> = {
  'launch_site.pad2_site_latitude': /^G-03 /,
  'launch_site.pad2_site_longitude': /^G-03 /,
  'flights.flight10.orbit.apogee_altitude': /^Ruling 37 section 6/,
  'flights.flight10.orbit.inclination': /^Ruling 37 section 6/,
  'flights.flight11.orbit.apogee_altitude': /G-02/,
  'flights.flight11.orbit.inclination': /G-02/,
};

/** Counts from the register rows themselves (not from the generator). */
function statusCounts(doc: string) {
  const status = new Map<string, string>();
  for (const line of doc.split('\n')) {
    if (!/^\| C\d+ \|/.test(line)) continue;
    const [, id, group, third, fourth] = line.split('|').map((c) => c.trim());
    // Planning rows are "id | P1 | name | status"; all others "id | … | status".
    const value = /^(P\d|—)$/.test(group) ? fourth : third;
    if (!status.has(id)) status.set(id, value);
  }
  const all = [...status.values()];
  const start = (s: string) => all.filter((x) => x.startsWith(s));
  const done = start('✅');
  return {
    ids: all.length,
    done: done.length,
    flagged: done.filter((s) => /非正規|模擬/.test(s)).length,
    unverified: done.filter((s) => /^✅（未驗證/.test(s)).length,
    pending: start('待補依據').length,
    progress: start('進行中').length,
    report: start('只報告').length,
    todo: start('待做').length,
  };
}

/** Every number of README and of the overview that differs from its source. */
function wrongNumbers(readmeText: string, doc: string, specText: string): string[] {
  const c = statusCounts(doc);
  const num = (re: RegExp, text: string) => Number(re.exec(text)?.[1] ?? NaN);
  const line = /^- Checkpoint 已完成 .*$/m.exec(readmeText)?.[0] ?? '';
  const row = (label: string) => num(new RegExp(`^\\| ${label} \\| (\\d+) \\|`, 'm'), doc);
  const checks: [string, number, number][] = [
    ['README done', num(/已完成 (\d+)／/, line), c.done],
    ['README total', num(/／(\d+)（/, line), c.ids],
    ['README flagged', num(/其中 (\d+) 個含非正規或模擬數據/, line), c.flagged],
    // Written only when there is such a row; an absent number counts as 0.
    ['README unverified', /未驗證/.test(line) ? num(/其中 (\d+) 個未驗證/, line) : 0, c.unverified],
    ['overview rev', num(/^更新：.*規格書 rev (\d+)，/m, doc), num(/<!-- spec-rev: (\d+) -->/, specText)],
    ['overview total', num(/^更新：.*共 (\d+) 個；/m, doc), c.ids],
    ['overview flagged', num(/^更新：.*通過的項目中有 (\d+) 個含非正規或模擬數據/m, doc), c.flagged],
    ['overview ✅', row('✅ 通過'), c.done],
    ['overview 待補依據', row('待補依據'), c.pending],
    ['overview 進行中', row('進行中'), c.progress],
    ['overview 只報告', row('只報告'), c.report],
    ['overview 待做', row('待做'), c.todo],
  ];
  return checks.filter(([, shown, source]) => shown !== source).map(([name]) => name);
}

describe('C97 vehicle sources and document numbers', () => {
  it('every unofficial vehicle value has the C97 (or G-02/G-03) search log', () => {
    const list = unofficial(vehicle);
    expect(list.length).toBeGreaterThan(0);
    for (const [path, e] of list) {
      const re = OTHER_SEARCH[path] ?? C97_LOG;
      expect(e.search_log ?? '', path).toMatch(re);
    }
  });

  it('a value without the re-check is caught', () => {
    const bad = unofficial({ x: { status: 'unofficial', search_log: 'Wikipedia only.' } });
    expect(bad[0][1].search_log).not.toMatch(C97_LOG);
  });

  it('README and the CHECKPOINTS.md overview match the register rows and SPEC.md', () => {
    expect(statusCounts(checkpoints).ids).toBe(140);
    expect(wrongNumbers(readme, checkpoints, spec)).toEqual([]);
  });

  it('counterexamples: one wrong number in README or the overview is caught', () => {
    const bump = (text: string, re: RegExp) => {
      const out = text.replace(re, (_, a: string, n: string) => `${a}${Number(n) + 1}`);
      expect(out).not.toBe(text);
      return out;
    };
    expect(wrongNumbers(bump(readme, /(已完成 )(\d+)/), checkpoints, spec)).toEqual(['README done']);
    expect(wrongNumbers(bump(readme, /(已完成 \d+／\d+（其中 )(\d+)/), checkpoints, spec)).toEqual(['README flagged']);
    expect(wrongNumbers(readme, bump(checkpoints, /^(更新：.*規格書 rev )(\d+)/m), spec)).toEqual(['overview rev']);
    for (const label of ['待補依據', '進行中', '只報告', '待做']) {
      const doc = bump(checkpoints, new RegExp(`^(\\| ${label} \\| )(\\d+)`, 'm'));
      expect(wrongNumbers(readme, doc, spec)).toEqual([`overview ${label}`]);
    }
  });

  it('a checkpoint ticked as 未驗證 must be named in README', () => {
    const doc = checkpoints.replace(/^\| C43 \| G \| 待做 \|/m, '| C43 | G | ✅（未驗證：測試） |');
    expect(doc).not.toBe(checkpoints);
    expect(wrongNumbers(readme, doc, spec)).toContain('README unverified');
    const named = readme.replace('個含非正規或模擬數據）', '個含非正規或模擬數據；其中 1 個未驗證）');
    expect(named).not.toBe(readme);
    expect(wrongNumbers(named, doc, spec)).not.toContain('README unverified');
  });

  it('§13 states the 140 total and C23 names C99 for the inlet temperature', () => {
    expect(spec).toMatch(/外部稽核後擴充為 140 個/);
    const c23 = spec.split('\n').find((l) => l.startsWith('| C23 | Cantera 與 NASA CEA'))!;
    expect(c23).toMatch(/C99/);
    expect(c23).not.toMatch(/由 C75 改找/);
  });
});
