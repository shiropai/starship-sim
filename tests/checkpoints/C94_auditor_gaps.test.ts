// C94 — auditor gaps (spec §16.9 C94; external audit §2.3, supervisor
// verification #15–#18). One counterexample per reported gap, each of which
// passed silently through the old auditor; thresholds are exact (each gap
// must be caught).
// Pass: (1) array paths such as sensors[13].noise_sigma resolve; (2) a
// simulated value with a derived_from that does not exist is an error;
// (3) a sourced value whose depends_on rests on an unofficial value is
// flagged, also across files (entry.yaml space weather → launch time);
// (4) a simulated value records what it rests on (via); (5) a source of kind
// primary_cited_not_yet_read counts as secondary; (6) the secondary-only and
// flagged reports cover every data file and name the items of the external
// audit; the flagged report has entries with a non-empty via; (7) the
// analog design criteria in code_constants.yaml are labelled analog and the
// supervisor's 1.0 deg arms-closed threshold is registered.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams, lookup } from '../../web/src/data/audit';
import { auditDataFile } from '../support/data_audit';
import { auditWithContext } from '../../web/src/data/allData';

const root = fileURLToPath(new URL('../../', import.meta.url));
const S = { P: { url: 'https://example.org/p', kind: 'primary' }, W: { url: 'https://example.org/w', kind: 'secondary' }, U: { url: 'https://example.org/u', kind: 'primary_cited_not_yet_read' } };
const unofficial = { value: 1, unit: 's', status: 'unofficial', kind: 'physical', sources: ['W'], retrieved: '2026-12-05', search_log: 'searched X for the launch time' };
const sim = (from: string[], log: string) => ({ value: 2, unit: 's', status: 'simulated', kind: 'physical', method: 'm', derived_from: from, uncertainty: 'u', replace_with: 'r', search_log: log });

describe('C94 auditor gaps', () => {
  it('resolves array paths (sensors[N].field)', () => {
    const doc = { sensors: [{ noise_sigma: { value: 3 } }] };
    expect(lookup(doc, 'sensors[0].noise_sigma')).toEqual({ value: 3 });
    expect(lookup(doc, 'sensors.0.noise_sigma')).toEqual({ value: 3 });
  });

  it('a simulated value with a missing derived_from input is an error', () => {
    const r = auditParams({ sources: S, a: unofficial, b: sim(['nowhere.value'], 'log b') });
    expect(r.errors.some((e) => e.includes('b: unknown input nowhere.value'))).toBe(true);
  });

  it('a sourced value resting on an unofficial one through depends_on is flagged, across files', () => {
    const other = { sources: S, launch: unofficial };
    const doc = { sources: S, f107: { value: 100, unit: 'sfu', status: 'sourced', kind: 'physical', sources: ['P'], depends_on: ['launch'] } };
    const r = auditParams(doc, { 'other.yaml': other });
    expect(r.errors).toEqual([]);
    expect(r.flagged).toEqual([{ path: 'f107', status: 'sourced (inherits)', via: ['launch'] }]);
  });

  it('a simulated value records the flagged inputs it rests on', () => {
    const r = auditParams({ sources: S, a: unofficial, b: sim(['a'], 'log b') });
    expect(r.flagged.find((f) => f.path === 'b')?.via).toEqual(['a']);
  });

  it('a cited primary that was not read counts as secondary', () => {
    const r = auditParams({ sources: S, x: { value: 1, unit: 'm', status: 'sourced', kind: 'physical', sources: ['W', 'U'] }, y: { value: 1, unit: 'm', status: 'sourced', kind: 'physical', sources: ['W', 'P'] } });
    expect(r.secondaryOnly).toEqual(['x']);
  });

  // Re-audit #19–#23 (review 16 R16-1): each case passed the old auditor.
  const der = (extra: object) => ({ value: 1, unit: 'm', status: 'derived', kind: 'physical', formula: 'x', derived_from: ['src'], ...extra });
  const src = { value: 1, unit: 'm', status: 'sourced', kind: 'physical', sources: ['P'] };
  it('#19 a broken depends_on / analog_of of a derived or calibrated value is an error', () => {
    for (const extra of [{ depends_on: ['missing.value'] }, { analog_of: 'missing.value' }]) {
      const r = auditParams({ sources: S, src, d: der(extra) });
      expect(r.errors.some((e) => e.includes('d: unknown input missing.value')), JSON.stringify(extra)).toBe(true);
    }
  });

  it('#20 restsOnUnverified follows depends_on and analog_of', () => {
    const unv = { value: null, unit: 'm', status: 'unverified', kind: 'physical' };
    for (const extra of [{ depends_on: ['u'] }, { analog_of: 'u' }]) {
      const r = auditParams({ sources: S, src, u: unv, d: der(extra) });
      expect(r.restsOnUnverified.map((x) => x.path), JSON.stringify(extra)).toContain('d');
    }
  });

  it('#21 only primary and standard sources count as primary', () => {
    const S2 = { ...S, X: { url: 'https://example.org/x', kind: 'unofficial' }, N: { url: 'https://example.org/n' }, T: { url: 'https://example.org/t', kind: 'standard' } };
    const r = auditParams({ sources: S2, a: { ...src, sources: ['X'] }, b: { ...src, sources: ['N'] }, c: { ...src, sources: ['T'] } });
    expect(r.secondaryOnly).toEqual(['a', 'b']);
  });

  it('#22 cross-file paths: explicit file names resolve, ambiguous bare paths are errors', () => {
    const v = { sources: S, x: src };
    const w = { sources: S, x: src };
    const named = auditParams({ sources: S, d: der({ derived_from: ['v.yaml:x'] }) }, { 'v.yaml': v });
    expect(named.errors).toEqual([]);
    const amb = auditParams({ sources: S, d: der({ derived_from: ['x'] }) }, { 'v.yaml': v, 'w.yaml': w });
    expect(amb.errors.some((e) => e.includes('x: ambiguous path'))).toBe(true);
  });

  it('#23 an instrument basis is a product choice or a sourced/unofficial/analog statement', () => {
    const bad = auditParams({ sources: S, s: [{ id: 'a', basis: { status: 'design', note: 'n' } }] });
    expect(bad.errors.some((e) => e.includes('basis: status must be'))).toBe(true);
    const noTs = auditParams({ sources: S, s: [{ id: 'a', basis: { status: 'unofficial', sources: ['P'], note: 'n', retrieved: 'r', search_log: 'l' } }] });
    expect(noTs.errors.some((e) => e.includes('unofficial basis states no timestamp'))).toBe(true);
    const ok = auditParams({ sources: S, s: [{ id: 'a', basis: { status: 'product_choice', note: 'n' } }] });
    expect(ok.errors).toEqual([]);
  });

  it('the reports cover every data file and name the audited items', () => {
    const sec: string[] = JSON.parse(readFileSync(`${root}data/reports/secondary_only.json`, 'utf8')).paths;
    // #15 (b), (c): the perigee range (ascent.yaml, not scanned before) and
    // the Flight 11 orbit (S5b not read) were listed here until C130 (Gemini
    // G-02) relabelled them unofficial; they may not be sourced again.
    const asc = parse(readFileSync(`${root}data/ascent.yaml`, 'utf8')).target;
    expect(asc.perigee_min.status).toBe('unofficial');
    expect(asc.perigee_max.status).toBe('unofficial');
    const orb = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8')).flights.flight11.orbit;
    expect(orb.inclination.status).toBe('unofficial');
    for (const p of ['ascent.yaml:target.perigee_min', 'vehicle.yaml:flights.flight11.orbit.inclination']) expect(sec).not.toContain(p);
    // #15 (a): the Flight 7 event times were listed here until C96 measured
    // them from the webcast; none may be sourced on S6/S6a again.
    const ev = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8')).flights.flight7.events as Record<string, { status: string; sources: string[] }>;
    for (const [k, e] of Object.entries(ev)) if (e.status === 'sourced') expect(e.sources.some((x) => x === 'S6' || x === 'S6a'), k).toBe(false);
    const tile = (parse(readFileSync(`${root}data/sensors.yaml`, 'utf8')).sensors as { id: string }[]).findIndex((s) => s.id === 'ss_tile_temp_windward');
    // TV news only: since D-84 (G-12 review 1 items 1 and 2) the basis is
    // labelled unofficial, so it is flagged (C86) and no longer secondary-only.
    expect(sec).not.toContain(`sensors.yaml:sensors[${tile}].basis`);
    const flagged: { file: string; path: string; via: string[] }[] = JSON.parse(readFileSync(`${root}data/reports/flagged_values.json`, 'utf8')).values;
    expect(flagged.some((f) => f.file === 'data/sensors.yaml' && f.path === `sensors[${tile}].basis`)).toBe(true);
    const files = new Set(flagged.map((f) => f.file));
    for (const f of ['data/vehicle.yaml', 'data/entry.yaml', 'data/ascent.yaml', 'data/sensors.yaml']) expect(files.has(f), f).toBe(true);
    // Cross-file depends_on is followed: Flight 15's launch time is still
    // unofficial (GCAT), so its indices are flagged with a via; Flights 10, 11
    // and 13 got primary launch times in C130 and are no longer flagged.
    const sw = flagged.filter((f) => f.path.startsWith('space_weather.') && !f.path.endsWith('launch_utc_seconds_of_day'));
    expect(sw.length).toBe(6); // f107, f107a, ap of the entry and the liftoff day of the one flight with an unofficial launch time
    for (const f of sw) expect(f.via, f.path).toEqual([f.path.replace(/(_liftoff)?\.[^.]+$/, '.launch_utc_seconds_of_day')]);
    for (const fl of [10, 11, 13]) expect(flagged.some((f) => f.path.startsWith(`space_weather.flight${fl}.`)), `flight${fl}`).toBe(false);
    expect(flagged.filter((f) => f.via.length > 0).length).toBeGreaterThan(0);
    console.log(`C94: secondary-only ${sec.length}, flagged ${flagged.length} (${flagged.filter((f) => f.via.length > 0).length} with via)`);
  });

  it('every data file passes the cross-file audit (no dangling dependency)', () => {
    for (const f of ['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties']) expect(auditDataFile(f).errors, f).toEqual([]);
  });

  it('code constants: analog criteria labelled analog, supervisor 1.0 registered', () => {
    const cc = parse(readFileSync(`${root}data/code_constants.yaml`, 'utf8'));
    expect(cc.literals['core/src/fluid/pipe.rs']['1200.0'].kind).toBe('analog');
    for (const v of ['0.84', '4.0', '0.48', '4.7', '3.8']) expect(cc.literals['core/src/fluid/settling.rs'][v].kind, v).toBe('analog');
    // The 1.0 deg arms-closed threshold is registered while it exists; C90 replaced it by tower.yaml arms.closed_tolerance.
    const sup = readFileSync(`${root}core/src/tower/supervisor.rs`, 'utf8');
    const registered = (cc.manual as { file: string; pattern: string }[]).some((m) => m.file === 'core/src/tower/supervisor.rs' && m.pattern.includes('1.0'));
    expect(registered || !/< 1\.0/.test(sup)).toBe(true);
  });

  it('no stale "Sample rate stays unverified" notes on sensors whose rate has a basis', () => {
    const s = parse(readFileSync(`${root}data/sensors.yaml`, 'utf8')).sensors as Record<string, { status?: string; note?: string }>[];
    for (const x of s) if (x.sample_rate?.status !== 'unverified') expect(JSON.stringify(x)).not.toContain('Sample rate stays unverified');
  });

  it('R17-1: the page audits with every data file as context and its flags match the report', () => {
    for (const f of ['web/src/config.ts', 'web/src/engine-ui/EnginePanel.tsx']) {
      const src = readFileSync(`${root}${f}`, 'utf8');
      expect(src, f).not.toMatch(/auditParams\(/);
      expect(src, f).toContain("auditWithContext('vehicle.yaml')");
    }
    const report = (JSON.parse(readFileSync(`${root}data/reports/flagged_values.json`, 'utf8')).values as { file: string; path: string; status: string; via: string[] }[])
      .filter((v) => v.file === 'data/vehicle.yaml')
      .map(({ path, status, via }) => ({ path, status, via }));
    expect(auditWithContext('vehicle.yaml').flagged).toEqual(report);
  });
});
