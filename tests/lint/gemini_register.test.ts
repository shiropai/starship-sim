// Gemini.md and docs/gemini/ARCHIVE.md (review 2026-12-29-b, section 3). Pass:
//  (1) no job is lost or listed twice, and the archive holds only 已整合;
//  (2) every 已整合 job is named by a file in data/, core/src/ or tests/ (a name
//      alone does not prove use: the archive's table says what was used where);
//  (3) no job outside the archive says 已整合.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
// @ts-expect-error -- plain .mjs tool without type declarations
import { geminiTable } from '../../tools/checkpoint_overview.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const live = readFileSync(`${root}Gemini.md`, 'utf8');
const archive = readFileSync(`${root}docs/gemini/ARCHIVE.md`, 'utf8');
const ids = (t: string): string[] => [...t.slice(t.indexOf('\n## 派工表')).matchAll(/^\| (G-\d\d) \|/gm)].map((m) => m[1]);

const text = (dir: string): string[] => readdirSync(root + dir).flatMap((f) => {
  const p = `${dir}/${f}`;
  if (statSync(root + p).isDirectory()) return text(p);
  return /\.(ya?ml|json|md|rs|ts|tsx|py|csv)$/.test(f) && f !== 'gemini_register.test.ts' ? [readFileSync(root + p, 'utf8')] : [];
});
const uncited = (jobs: string[], files: string[]): string[] => jobs.filter((id) => !files.some((t) => new RegExp(`${id}(?!\\d)`).test(t)));

describe('Gemini register', () => {
  it('(1) holds every job once, the archive only integrated ones', () => {
    expect(ids(geminiTable(live, archive))).toEqual(Array.from({ length: 40 }, (_, i) => `G-${String(i + 1).padStart(2, '0')}`));
  });

  it('(2) an integrated job is named where it is used', () => {
    const files = ['data', 'core/src', 'tests'].flatMap(text);
    expect(uncited(ids(archive), files)).toEqual([]);
    expect(uncited(['G-34', 'G-39'], files)).toEqual(['G-34', 'G-39']); // counterexample: still 通過
  });

  it('(3) a job in Gemini.md is not integrated', () => {
    expect(live.slice(live.indexOf('\n## 派工表')).split('\n').filter((l) => /^\| G-\d\d \|.*\| 已整合 \|/.test(l))).toEqual([]);
  });

  it('counterexamples: an open or doubled job', () => {
    const row = (id: string, status: string): string => `\n## 派工表\n\n| ${id} | C44 | a | b | ${status} | d | e |\n`;
    expect(() => geminiTable(row('G-02', '通過'), row('G-01', '通過'))).toThrow('docs/gemini/ARCHIVE.md: G-01 is not 已整合');
    expect(() => geminiTable(row('G-01', '通過'), row('G-01', '已整合'))).toThrow('G-01 is listed twice');
  });
});
