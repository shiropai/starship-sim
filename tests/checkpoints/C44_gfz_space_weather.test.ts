// D-110 (C44, C105): GFZ Potsdam's Kp, ap, Ap and F10.7 against the CelesTrak
// rows the repository uses. Pass: every CelesTrak day has a GFZ row and a
// comparison entry; the committed report is what tools/c44_gfz_compare.mjs
// writes from the stored files; the stored rows carry no sunspot number (its
// CC BY-NC 4.0 licence differs from the file's CC BY 4.0); the manifest gives the
// URL, download time and SHA-256. Counterexamples: GFZ rows shifted by one day
// must show differences, and a sunspot column must be caught.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error untyped .mjs tool
import { celestrakRows, compare, gfzRows, GFZ_COLUMNS, GFZ_ROWS, MANIFEST, parseGfzLine, report, REPORT } from '../../tools/c44_gfz_compare.mjs';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const cwd = process.cwd();

describe('D-110 GFZ space weather', () => {
  it('manifest gives the URL, retrieval time, size, SHA-256, licence and citation', () => {
    const m = parse(readFileSync(root(MANIFEST), 'utf8'));
    expect(m.url).toMatch(/^https:\/\/kp\.gfz\.de\/.+Kp_ap_Ap_SN_F107_since_1932\.txt$/);
    expect(m.retrieved).toMatch(/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/);
    expect(m.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(Number.isInteger(m.bytes)).toBe(true);
    expect(m.licence).toContain('CC BY 4.0');
    expect(m.citation).toContain('10.1029/2020SW002641');
  });

  it('stored rows have no sunspot number', () => {
    const lines = readFileSync(root(GFZ_ROWS), 'utf8').split('\n').filter((l) => l && !l.startsWith('#'));
    expect(lines[0].split(',')).toEqual(GFZ_COLUMNS);
    expect(lines[0]).not.toMatch(/SN/);
    for (const l of lines.slice(1)) expect(l.split(',')).toHaveLength(GFZ_COLUMNS.length);
    // Counterexample: a line of the downloaded format still holds SN at field 25;
    // the parser must drop it (SN 42 below must not appear).
    const line = '2026 12 19 34686 34686.5 2637  1  0.333  0.667  1.000  2.000  0.667  1.000  2.333  1.667    2    3    4    7    3    4    9    6     5  42     83.9     81.2 0';
    const r = parseGfzLine(line);
    expect(r).toHaveLength(GFZ_COLUMNS.length);
    expect(r).not.toContain('42');
    expect(r.slice(-3)).toEqual(['83.9', '81.2', '0']);
  });

  it('every CelesTrak day has a GFZ row and a comparison entry', () => {
    process.chdir(root('.'));
    try {
      const ct = celestrakRows();
      const g = gfzRows();
      for (const d of ct.keys()) expect(g.has(d), d).toBe(true);
      const c = compare(ct, g);
      expect(c.days.map((d: { date: string }) => d.date)).toEqual([...ct.keys()].sort());
      expect(c.summary.missing_in_gfz).toBe(0);
    } finally {
      process.chdir(cwd);
    }
  });

  it('the committed report is what the tool writes', () => {
    process.chdir(root('.'));
    try {
      expect(readFileSync(root(REPORT), 'utf8')).toBe(JSON.stringify(report(), null, 1) + '\n');
    } finally {
      process.chdir(cwd);
    }
  });

  it('counterexample: GFZ rows shifted by one day show differences', () => {
    process.chdir(root('.'));
    try {
      const ct = celestrakRows();
      const g = gfzRows();
      const dates = [...g.keys()].sort();
      const shifted = new Map(dates.slice(1).map((d, i) => [dates[i], { ...g.get(d), date: dates[i] }]));
      const c = compare(ct, shifted);
      expect(c.summary.differs).toBeGreaterThan(0);
    } finally {
      process.chdir(cwd);
    }
  });
});
