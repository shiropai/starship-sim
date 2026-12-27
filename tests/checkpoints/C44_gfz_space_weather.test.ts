// D-110 (C44, C105): GFZ Potsdam's Kp, ap, Ap and F10.7 against the CelesTrak
// rows the repository uses. Pass: every CelesTrak day has a GFZ row and a
// comparison entry; the committed report is what tools/c44_gfz_compare.mjs
// writes from the stored files; the stored rows carry no sunspot number (its
// CC BY-NC 4.0 licence differs from the file's CC BY 4.0); the manifest gives the
// URL, download time and SHA-256. Counterexamples: GFZ rows shifted by one day
// must show differences, and a sunspot column must be caught.
//
// D-111: data/entry.yaml space_weather cites GFZ. Pass: the second download's
// manifest gives URL, time, size, SHA-256 and the last day in the file
// (2026-12-24); its rows carry no sunspot number and hold all 81 days of the
// window centred on every msis_day; every entry.yaml f107 (previous day,
// observed) and ap (daily Ap) equal the GFZ rows exactly and every f107a the
// mean observed F10.7 of the window to 0.05 sfu, with days that GFZ leaves
// without F10.7 (-1) left out and named; Flight 15's 81 days are all
// observed; the D-104 window's predicted CelesTrak rows are reported apart;
// CelesTrak's CENTER81 agrees with the GFZ mean to its 0.05 print wherever
// the window has no gap. Counterexamples: a window short of a day throws; a
// predicted day mixed into the Flight 15 window, and the 1 AU adjusted flux,
// both move f107a by more than 0.05.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error untyped .mjs tool
import { celestrakRows, compare, compareD104, flightDays, flights, gfzRows, GFZ_COLUMNS, GFZ_ROWS, GFZ_ROWS_D111, MANIFEST, MANIFEST_D111, msisInputs, parseGfzLine, report, REPORT, windowDays } from '../../tools/c44_gfz_compare.mjs';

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

const sw = () => parse(readFileSync(root('data/entry.yaml'), 'utf8')).space_weather;

describe('D-111 entry.yaml space weather from GFZ', () => {
  it('manifest of the second download', () => {
    const m = parse(readFileSync(root(MANIFEST_D111), 'utf8'));
    expect(m.url).toMatch(/^https:\/\/kp\.gfz\.de\/.+Kp_ap_Ap_SN_F107_since_1932\.txt$/);
    expect(m.retrieved).toMatch(/^2026-12-2[5-9]T\d{2}:\d{2}:\d{2}Z$/);
    expect(m.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(Number.isInteger(m.bytes)).toBe(true);
    expect(String(m.last_row_in_file)).toMatch(/^2026-12-24/);
    expect(m.licence).toContain('CC BY 4.0');
    expect(readFileSync(root(GFZ_ROWS_D111), 'utf8')).toContain(m.sha256);
  });

  it('rows have no sunspot number and cover every window', () => {
    const lines = readFileSync(root(GFZ_ROWS_D111), 'utf8').split('\n').filter((l) => l && !l.startsWith('#'));
    expect(lines[0].split(',')).toEqual(GFZ_COLUMNS);
    for (const l of lines.slice(1)) expect(l.split(',')).toHaveLength(GFZ_COLUMNS.length);
    const g = gfzRows(root(GFZ_ROWS_D111));
    for (const [k, day] of Object.entries(flightDays(root('data/entry.yaml')))) for (const d of windowDays(day)) expect(g.has(d), `${k} ${d}`).toBe(true);
  });

  it('every flight day: f107 and ap exact, f107a the observed 81-day mean', () => {
    const g = gfzRows(root(GFZ_ROWS_D111));
    const doc = sw();
    const days = flightDays(root('data/entry.yaml'));
    expect(Object.keys(days).sort()).toEqual(['flight10', 'flight10_liftoff', 'flight11', 'flight11_liftoff', 'flight12', 'flight13', 'flight14', 'flight15', 'flight15_liftoff', 'flight7', 'flight8', 'flight9']);
    for (const [k, day] of Object.entries(days)) {
      const r = msisInputs(day, g);
      expect(doc[k].f107.value, k).toBe(r.f107);
      expect(doc[k].ap.value, k).toBe(r.ap);
      expect(Math.abs(doc[k].f107a.value - r.f107a), k).toBeLessThanOrEqual(0.05);
      for (const x of ['f107', 'f107a', 'ap']) expect(doc[k][x].sources, `${k}.${x}`).toContain('GFZ_KP_AP_F107');
      if (r.observed_days < 81) for (const d of r.missing_days) expect(doc[k].f107a.note, k).toContain(d);
    }
    const f15 = msisInputs(days.flight15, g);
    expect(f15.observed_days).toBe(81);
    expect(doc.flight15.f107a.note).not.toContain('模型調整');
  });

  it('the D-104 window and CelesTrak CENTER81 against GFZ', () => {
    process.chdir(root('.'));
    try {
      const g = gfzRows(GFZ_ROWS_D111);
      const d = compareD104(g);
      expect(d.summary).toEqual({ days: 81, identical: 76, differs: 0, celestrak_predicted: 5, missing_in_gfz: 0 });
      for (const f of flights(g)) {
        expect(f.celestrak_center81, f.flight).not.toBeNull();
        if (f.observed_days === 81) expect(Math.abs(f.celestrak_center81.minus_gfz), f.flight).toBeLessThanOrEqual(0.05);
      }
    } finally {
      process.chdir(cwd);
    }
  });

  it('counterexamples: a short window, a predicted day, the adjusted flux', () => {
    const g = gfzRows(root(GFZ_ROWS_D111));
    const day = String(sw().flight15.msis_day);
    const f107a = sw().flight15.f107a.value;
    const short = new Map(g);
    short.delete('2026-12-24');
    expect(() => msisInputs(day, short)).toThrow();
    // CelesTrak's prediction for 2026-12-24 in the D-104 download (type PRD).
    const ct = readFileSync(root('data/reference/space_weather/celestrak/sw_rows_d104.csv'), 'utf8').trim().split('\n');
    const head = ct[0].split(',');
    const last = Object.fromEntries(ct[ct.length - 1].split(',').map((c, i) => [head[i], c]));
    expect(last.DATE).toBe('2026-12-24');
    expect(last['F10.7_DATA_TYPE']).toBe('PRD');
    const mixed = new Map(g);
    for (const r of ct.slice(1).map((l) => Object.fromEntries(l.split(',').map((c, i) => [head[i], c])))) {
      if (r['F10.7_DATA_TYPE'] === 'PRD') mixed.set(r.DATE, { ...g.get(r.DATE), F107obs: r['F10.7_OBS'] });
    }
    expect(Math.abs(msisInputs(day, mixed).f107a - f107a)).toBeGreaterThan(0.05);
    const adjusted = new Map([...g].map(([d, r]) => [d, { ...r, F107obs: r.F107adj }]));
    expect(Math.abs(msisInputs(day, adjusted).f107a - f107a)).toBeGreaterThan(0.05);
  });
});
