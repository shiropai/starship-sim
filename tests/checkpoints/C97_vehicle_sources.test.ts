// C97 — vehicle overall data (spec §16.9 C97; Gemini G-01, supervisor review
// G-01-review-2). Pass: (1) every value still unofficial in data/vehicle.yaml
// has a search log that records the C97 re-check of the four primary documents
// (SpaceX pages, FAA 2025/04 Tiered EA, 2026/01 LC-39A EIS, 2026/02 RTLS EA),
// or, for the pad and Flight 11 values, the G-03 / G-02 search; (2) the
// README counts and spec revision match docs/CHECKPOINTS.md and the spec; (3)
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
  'flights.flight11.orbit.apogee_altitude': /G-02/,
  'flights.flight11.orbit.inclination': /G-02/,
};

function statusCounts() {
  const seen = new Set<string>();
  const n = { done: 0, flagged: 0, pending: 0, progress: 0, report: 0 };
  for (const line of checkpoints.split('\n')) {
    const m = /^\| (C\d+) \|[^|]*\| ([^|]*)\|/.exec(line);
    if (!m || seen.has(m[1])) continue;
    seen.add(m[1]);
    const s = m[2].trim();
    if (s.startsWith('✅')) { n.done++; if (/非正規|模擬/.test(s)) n.flagged++; }
    else if (s.startsWith('待補依據')) n.pending++;
    else if (s.startsWith('進行中')) n.progress++;
    else if (s.startsWith('只報告')) n.report++;
  }
  return { ids: seen.size, ...n };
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

  it('README counts and spec revision match CHECKPOINTS.md and SPEC.md', () => {
    const c = statusCounts();
    const rev = /<!-- spec-rev: (\d+) -->/.exec(spec)![1];
    const m = /共 (\d+) 個 checkpoint（規格書 rev (\d+) §16\.9.*?✅ (\d+) 個（其中 (\d+) 個用到非正規或模擬數據），待補依據 (\d+) 個，進行中 (\d+) 個，只報告 (\d+) 個/.exec(readme);
    expect(m, 'README status line').not.toBeNull();
    expect(m!.slice(1).map(Number)).toEqual([c.ids, Number(rev), c.done, c.flagged, c.pending, c.progress, c.report]);
  });

  it('§13 states the 140 total and C23 names C99 for the inlet temperature', () => {
    expect(spec).toMatch(/外部稽核後擴充為 140 個/);
    const c23 = spec.split('\n').find((l) => l.startsWith('| C23 | Cantera 與 NASA CEA'))!;
    expect(c23).toMatch(/C99/);
    expect(c23).not.toMatch(/由 C75 改找/);
  });
});
