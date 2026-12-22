// C73 unit audit (D-59): data/reports/units_audit.json is what
// tools/c73_units_audit.mjs computes from data/*.yaml now (a changed data file
// without a regenerated report fails), every value object is counted once, and
// the rules list what they exist to list. Report only: nothing here requires
// the data to conform.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error -- plain .mjs tool without type declarations
import { REPORT, classifyUnit, dataFiles, render, unitsAuditReport } from '../../tools/c73_units_audit.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));

type Listed = { file: string; path: string; kind: string | null; unit: string | null; class: string; issues: string[] };

/** Value objects counted without the tool's walker: every map holding a `value` key outside top-level meta and sources. */
function countValues(node: unknown, top = true): number {
  if (Array.isArray(node)) return node.reduce((n, x) => n + countValues(x, false), 0);
  if (!node || typeof node !== 'object') return 0;
  let n = 'value' in (node as object) ? 1 : 0;
  for (const [k, v] of Object.entries(node as Record<string, unknown>)) {
    if (top && (k === 'meta' || k === 'sources')) continue;
    if (n === 1 && ['value', 'unit', 'status', 'sources', 'note', 'assumptions', 'kind', 'placeholder'].includes(k)) continue;
    n += countValues(v, false);
  }
  return n;
}

describe('C73 unit audit report', () => {
  it('the committed report equals a fresh recomputation', () => {
    const fresh = render(unitsAuditReport(dataFiles(root)));
    expect(readFileSync(root + REPORT, 'utf8'), 'run node tools/c73_units_audit.mjs').toBe(fresh);
  });

  it('a data change without a regenerated report is caught', () => {
    const files = dataFiles(root);
    const committed = readFileSync(root + REPORT, 'utf8');
    const changed = files.map((f: { name: string; text: string }) =>
      f.name === 'data/vehicle.yaml' ? { ...f, text: f.text.replace('unit: "kg m^2"', 'unit: "kg·m^2"') } : f,
    );
    expect(render(unitsAuditReport(changed))).not.toBe(committed);
  });

  it('every value object is counted once and the counts add up', () => {
    const want = dataFiles(root).reduce((n: number, f: { text: string }) => n + countValues(parse(f.text)), 0);
    const r = JSON.parse(readFileSync(root + REPORT, 'utf8'));
    expect(r.total).toBe(want);
    const classes = Object.values(r.by_class as Record<string, number>).reduce((a, b) => a + b, 0);
    expect(classes).toBe(r.total);
    const perUnit = Object.values(r.units as Record<string, { count: number }>).reduce((a, u) => a + u.count, 0);
    expect(perUnit + r.by_class.missing).toBe(r.total);
    expect((r.listed as Listed[]).length).toBe(r.by_class.nonconforming + r.by_class.missing);
    console.log(`C73 units: ${r.total} values ${JSON.stringify(r.by_class)}; listed ${r.listed.map((x: Listed) => `${x.path} "${x.unit}"`).join(', ')}`);
  });

  it('counterexample: values without a unit or with a unit outside the lists are listed', () => {
    const text = [
      'sources: { X: { title: "t", url: "https://example.org" } }',
      'meta: { version: { value: 3 } }',
      'a:',
      '  no_unit: { value: 1.0, kind: physical }',
      '  empty_unit: { value: 1.0, unit: "", kind: physical }',
      '  glued: { value: 1.0, unit: "kg m2", kind: physical }',
      '  furlong: { value: 1.0, unit: "furlong/s", kind: physical }',
      '  dash: { value: null, unit: "-", kind: physical }',
      '  ok_si: { value: 1.0, unit: "kg·m^2", kind: physical }',
      '  ok_ft: { value: 1.0, unit: "1/ft", kind: physical }',
      'list:',
      '  - { id: s1, rate: { value: 10, kind: physical } }',
    ].join('\n');
    const r = unitsAuditReport([{ name: 'data/x.yaml', text }]);
    expect(r.total).toBe(8);
    const by = Object.fromEntries((r.listed as Listed[]).map((x) => [x.path, x.class]));
    expect(by).toEqual({
      'a.no_unit': 'missing',
      'a.empty_unit': 'missing',
      'a.glued': 'nonconforming',
      'a.furlong': 'nonconforming',
      'a.dash': 'nonconforming',
      'list.s1.rate': 'missing',
    });
    expect(r.by_class).toEqual({ si: 1, accepted: 0, converted: 1, nonconforming: 3, missing: 3 });
  });

  it('factors to SI units match the source factors worked out by hand', () => {
    // NIST SP 811 Appendix B: 1 ft = 0.3048 m, 1 atm = 101 325 Pa (exact);
    // Table 6: 1 h = 3600 s, 1° = π/180 rad; NOAA SWPC: 1 sfu = 1e-22 W m^-2 Hz^-1.
    const cases: [string, string, number][] = [
      ['1/ft', 'converted', 1 / 0.3048],
      ['kg/(s·m^1.5·atm^0.5)', 'converted', 1 / Math.sqrt(101325)],
      ['deg/sqrt(h)', 'accepted', Math.PI / 180 / 60],
      ['deg/s', 'accepted', Math.PI / 180],
      ['km/h', 'accepted', 1000 / 3600],
      ['%', 'accepted', 0.01],
      ['sfu', 'converted', 1e-22],
    ];
    for (const [u, cls, f] of cases) {
      const c = classifyUnit(u);
      expect(c.class, u).toBe(cls);
      expect(Math.abs(c.to_si / f - 1), u).toBeLessThan(1e-11);
    }
    for (const u of ['W·s³/(m²·m³)·(m⁴/kg)^0.5', 'J/(kg K)', 'm^3/s^2', 'kg/m^3', 'MPa', '1']) {
      expect(classifyUnit(u).class, u).toBe('si');
    }
    // A gram multiple (SP 811 §6.2.7 not read) and a prefixed kilogram are not accepted.
    expect(classifyUnit('mg').class).toBe('nonconforming');
    expect(classifyUnit('kkg').class).toBe('nonconforming');
    expect(classifyUnit('m^').class).toBe('nonconforming');
  });
});
