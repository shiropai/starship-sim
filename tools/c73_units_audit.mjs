// C73 unit audit (D-59). Report only: it never changes a data file.
//
// Every value object ({ value, unit, ... }) in data/*.yaml is checked for a
// unit string, and every symbol in that string is looked up in the lists
// below. A unit string is classed by its least SI-like symbol:
//   si             – SI base or coherent derived unit (NIST SP 811 ch. 4
//                    Tables 1 and 3), with an SI prefix (Table 5), or the
//                    unit one "1" (§7.10, §7.14);
//   accepted       – a non-SI unit accepted for use with the SI (SP 811
//                    ch. 5 Table 6) or the percent sign % (§7.10.2);
//   converted      – a unit outside the SI whose exact factor to SI units is
//                    stated by a source listed in CONVERSIONS;
//   nonconforming  – a symbol in none of the lists, an exponent written
//                    without ^ or a superscript, or a string that is not a
//                    unit expression;
//   missing        – no unit key, or an empty one.
// Values with class nonconforming or missing are listed in the report. The
// report also gives, for every unit string that is not plain SI, its factor to
// coherent SI units, computed from the factors below.
//
// Usage: node tools/c73_units_audit.mjs           (writes the report)
//        node tools/c73_units_audit.mjs --check   (exit 1 if out of date)
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

/** Where each list comes from. */
export const SOURCES = {
  SP811_CH4: 'NIST SP 811, NIST Guide to the SI, Chapter 4: The Two Classes of SI Units and the SI Prefixes, Tables 1, 3, 5. NIST Physical Measurement Laboratory, created 2016-01-28, updated 2025-08-18. https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-4-two-classes-si-units-and-si-prefixes (read 2026-12-15)',
  SP811_CH5: 'NIST SP 811, NIST Guide to the SI, Chapter 5: Units Outside the SI, Table 6 (§5.1.1) and Table 11 (§5.3.2). NIST, created 2016-01-28, updated 2025-12-08. https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-5-units-outside-si (read 2026-12-15)',
  SP811_CH7: 'NIST SP 811, NIST Guide to the SI, Chapter 7: Rules and Style Conventions for Expressing Values of Quantities, §7.10, §7.10.2, §7.14. NIST, created 2016-01-28, updated 2025-08-18. https://nist.gov/pml/special-publication-811/nist-guide-si-chapter-7-rules-and-style-conventions-expressing-values (read 2026-12-15)',
  SP811_APPB: 'NIST SP 811, NIST Guide to the SI, Appendix B: Conversion Factors, §B.3 and §B.6 (boldface factors are exact). NIST, created 2016-02-01, updated 2025-08-18. https://www.nist.gov/node/777686 (read 2026-12-15)',
  SWPC_F107: 'F10.7 cm Radio Emissions. NOAA / NWS Space Weather Prediction Center, no date on the page. https://www.spaceweather.gov/phenomena/f107-cm-radio-emissions (read 2026-12-15)',
};

/** SP 811 Table 1. */
export const SI_BASE = ['m', 'kg', 's', 'A', 'K', 'mol', 'cd'];
/** SP 811 Table 3 (the 22 coherent derived units with special names). */
export const SI_DERIVED = ['rad', 'sr', 'Hz', 'N', 'Pa', 'J', 'W', 'C', 'V', 'F', 'Ω', 'S', 'Wb', 'T', 'H', '°C', 'lm', 'lx', 'Bq', 'Gy', 'Sv', 'kat'];
/** SP 811 Table 5: prefix symbol → power of ten. */
export const PREFIXES = {
  Q: 30, R: 27, Y: 24, Z: 21, E: 18, P: 15, T: 12, G: 9, M: 6, k: 3, h: 2, da: 1,
  d: -1, c: -2, m: -3, μ: -6, n: -9, p: -12, f: -15, a: -18, z: -21, y: -24, r: -27, q: -30,
};

/**
 * Accepted units: SP 811 Table 6, and % (§7.10.2). `deg` is the ASCII
 * spelling the data files use for the degree; Table 6 writes it °.
 * 【推導】 reading deg as °: SP 811 does not list the spelling deg.
 */
export const ACCEPTED = {
  min: { factor: 60, source: 'SP811_CH5' },
  h: { factor: 3600, source: 'SP811_CH5' },
  d: { factor: 86400, source: 'SP811_CH5' },
  '°': { factor: Math.PI / 180, source: 'SP811_CH5' },
  deg: { factor: Math.PI / 180, source: 'SP811_CH5', flag: '【推導】 deg = ° (SP 811 Table 6 writes the symbol °)' },
  '′': { factor: Math.PI / 10800, source: 'SP811_CH5' },
  '″': { factor: Math.PI / 648000, source: 'SP811_CH5' },
  ha: { factor: 1e4, source: 'SP811_CH5' },
  L: { factor: 1e-3, source: 'SP811_CH5' },
  l: { factor: 1e-3, source: 'SP811_CH5' },
  t: { factor: 1e3, source: 'SP811_CH5' },
  '%': { factor: 0.01, source: 'SP811_CH7' },
};

/**
 * Units outside the SI with an exact factor to SI units from a cited source.
 * atm is listed in SP 811 Table 11 as a unit not accepted for use with the SI;
 * it stays in the data because the Sutton–Graves constant is published in it.
 */
export const CONVERSIONS = {
  ft: { factor: 0.3048, si: 'm', source: 'SP811_APPB', exact: true },
  atm: { factor: 101325, si: 'Pa', source: 'SP811_APPB', exact: true },
  sfu: { factor: 1e-22, si: 'W m^-2 Hz^-1', source: 'SWPC_F107', exact: true },
};

const CLASS_ORDER = ['si', 'accepted', 'converted', 'nonconforming'];
const SUP = { '⁰': '0', '¹': '1', '²': '2', '³': '3', '⁴': '4', '⁵': '5', '⁶': '6', '⁷': '7', '⁸': '8', '⁹': '9', '⁻': '-' };

/** Look a single symbol up: { class, factor, source?, flag?, issue? }. */
export function classifySymbol(sym) {
  if (sym === '1') return { class: 'si', factor: 1, source: 'SP811_CH7' };
  if (SI_BASE.includes(sym) || SI_DERIVED.includes(sym)) return { class: 'si', factor: 1, source: 'SP811_CH4' };
  if (ACCEPTED[sym]) return { class: 'accepted', ...ACCEPTED[sym] };
  if (CONVERSIONS[sym]) return { class: 'converted', factor: CONVERSIONS[sym].factor, source: CONVERSIONS[sym].source };
  // A prefixed SI unit (the kilogram takes no further prefix; gram multiples
  // follow SP 811 §6.2.7, which this audit did not read, so they are not accepted).
  for (const [p, e] of Object.entries(PREFIXES).sort((a, b) => b[0].length - a[0].length)) {
    if (sym.length > p.length && sym.startsWith(p)) {
      const u = sym.slice(p.length);
      if (u !== 'kg' && (SI_BASE.includes(u) || SI_DERIVED.includes(u))) return { class: 'si', factor: 10 ** e, source: 'SP811_CH4' };
    }
  }
  return { class: 'nonconforming', factor: NaN, issue: `symbol "${sym}" is in no list` };
}

/** Split a unit string into tokens; throws on a character outside the grammar. */
function tokenize(s) {
  const out = [];
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === ' ' || c === '·' || c === '*' || c === '⋅') {
      out.push({ t: 'mul' });
      i++;
    } else if (c === '/' || c === '(' || c === ')' || c === '^') {
      out.push({ t: c });
      i++;
    } else if (SUP[c]) {
      let j = i;
      let v = '';
      while (j < s.length && SUP[s[j]]) v += SUP[s[j++]];
      out.push({ t: 'sup', v: Number(v) });
      i = j;
    } else if (/[0-9.\-]/.test(c)) {
      const m = s.slice(i).match(/^-?[0-9]+(\.[0-9]+)?/);
      if (!m) throw new Error(`"${s.slice(i)}" is not a unit expression`);
      out.push({ t: 'num', v: m[0] });
      i += m[0].length;
    } else if (/[A-Za-zΩμ°′″%]/.test(c)) {
      const m = s.slice(i).match(/^(°C|[A-Za-zΩμ]+|[°′″%])/);
      out.push({ t: 'sym', v: m[0] });
      i += m[0].length;
    } else {
      throw new Error(`character "${c}" is not part of a unit expression`);
    }
  }
  // Collapse runs of mul (e.g. " · ") and drop mul around / ^ ( ).
  const tidy = [];
  for (const tk of out) {
    const prev = tidy[tidy.length - 1];
    if (tk.t === 'mul' && (!prev || prev.t === 'mul' || prev.t === '/' || prev.t === '(' || prev.t === '^')) continue;
    if ((tk.t === '/' || tk.t === ')' || tk.t === '^') && prev && prev.t === 'mul') tidy.pop();
    tidy.push(tk);
  }
  if (tidy.length && tidy[tidy.length - 1].t === 'mul') tidy.pop();
  return tidy;
}

/**
 * Parse a unit string into [{ sym, exp }] (exponents combined), plus the
 * issues found. Grammar: product := factor (('mul' | '/') factor)*;
 * factor := (sym | '1' | 'sqrt' '(' product ')' | '(' product ')') exponent?;
 * exponent := '^' number | superscript.
 */
export function parseUnit(str) {
  const issues = [];
  let tk;
  try {
    tk = tokenize(str);
  } catch (e) {
    return { factors: [], issues: [String(e.message)] };
  }
  let i = 0;
  const peek = () => tk[i];
  const fail = (m) => {
    throw new Error(m);
  };
  const exponent = () => {
    const t = peek();
    if (t && t.t === '^') {
      i++;
      const n = peek();
      if (!n || n.t !== 'num') fail('^ without a number');
      i++;
      return Number(n.v);
    }
    if (t && t.t === 'sup') {
      i++;
      return t.v;
    }
    if (t && t.t === 'num') {
      issues.push(`exponent ${t.v} written without ^ or a superscript`);
      i++;
      return Number(t.v);
    }
    return 1;
  };
  const factor = () => {
    const t = peek();
    if (!t) fail('unit expression ends early');
    let f;
    if (t.t === 'sym' && t.v === 'sqrt' && tk[i + 1] && tk[i + 1].t === '(') {
      i += 2;
      f = product().map((x) => ({ ...x, exp: x.exp / 2 }));
      if (!peek() || peek().t !== ')') fail('unclosed sqrt(');
      i++;
    } else if (t.t === 'sym') {
      i++;
      f = [{ sym: t.v, exp: 1 }];
      // A digit glued to a symbol (m2) is an exponent without ^.
    } else if (t.t === 'num' && t.v === '1') {
      i++;
      f = [];
    } else if (t.t === '(') {
      i++;
      f = product();
      if (!peek() || peek().t !== ')') fail('unclosed (');
      i++;
    } else {
      fail(`unexpected ${t.v ?? t.t}`);
    }
    const e = exponent();
    return f.map((x) => ({ ...x, exp: x.exp * e }));
  };
  const product = () => {
    let out = factor();
    for (;;) {
      const t = peek();
      if (!t || t.t === ')') return out;
      if (t.t === 'mul') {
        i++;
        out = out.concat(factor());
      } else if (t.t === '/') {
        i++;
        out = out.concat(factor().map((x) => ({ ...x, exp: -x.exp })));
      } else {
        // Two symbols with nothing between them cannot happen after tidy; any
        // other token here is outside the grammar.
        fail(`unexpected ${t.v ?? t.t}`);
      }
    }
  };
  let factors;
  try {
    // A lone "1" is the unit one.
    if (tk.length === 1 && tk[0].t === 'num' && tk[0].v === '1') return { factors: [{ sym: '1', exp: 1 }], issues };
    factors = product();
    if (i !== tk.length) fail(`unexpected ${tk[i].v ?? tk[i].t}`);
  } catch (e) {
    return { factors: [], issues: [...issues, String(e.message)] };
  }
  const merged = new Map();
  for (const { sym, exp } of factors) merged.set(sym, (merged.get(sym) ?? 0) + exp);
  return { factors: [...merged].map(([sym, exp]) => ({ sym, exp })), issues };
}

/** Class, symbols, issues and factor to coherent SI units of a unit string. */
export function classifyUnit(unit) {
  if (unit === undefined || unit === null || String(unit).trim() === '') return { class: 'missing', symbols: [], issues: ['no unit'] };
  const { factors, issues } = parseUnit(String(unit));
  if (factors.length === 0) return { class: 'nonconforming', symbols: [], issues: issues.length ? issues : ['no unit symbol'] };
  let cls = 'si';
  let factor = 1;
  const flags = [];
  const used = new Set();
  for (const { sym, exp } of factors) {
    const c = classifySymbol(sym);
    if (c.issue) issues.push(c.issue);
    if (c.flag) flags.push(c.flag);
    if (c.source) used.add(c.source);
    if (CLASS_ORDER.indexOf(c.class) > CLASS_ORDER.indexOf(cls)) cls = c.class;
    factor *= c.factor ** exp;
  }
  if (issues.length) cls = 'nonconforming';
  const out = { class: cls, symbols: factors.map((f) => (f.exp === 1 ? f.sym : `${f.sym}^${f.exp}`)), issues, sources: [...used].sort() };
  if (cls === 'accepted' || cls === 'converted') out.to_si = Number(factor.toPrecision(12));
  if (flags.length) out.flags = flags;
  return out;
}

/** Every value object of a parsed data file, with its path (as tools/c73_kind.mjs names it). */
export function valueObjects(doc) {
  const out = [];
  const visit = (node, path) => {
    if (Array.isArray(node)) {
      node.forEach((n, i) => {
        const id = n && typeof n === 'object' && !Array.isArray(n) && n.id;
        visit(n, id ? `${path}.${id}` : `${path}[${i}]`);
      });
      return;
    }
    if (!node || typeof node !== 'object') return;
    if ('value' in node) {
      out.push({ path, node });
      for (const [k, v] of Object.entries(node)) {
        if (!['value', 'unit', 'status', 'sources', 'note', 'assumptions', 'kind', 'placeholder'].includes(k)) visit(v, `${path}.${k}`);
      }
      return;
    }
    for (const [k, v] of Object.entries(node)) {
      if (path === '' && (k === 'meta' || k === 'sources')) continue;
      visit(v, path ? `${path}.${k}` : k);
    }
  };
  visit(doc, '');
  return out;
}

/** Report for a list of { name, text } data files. */
export function unitsAuditReport(files) {
  const units = {};
  const listed = [];
  const byClass = Object.fromEntries([...CLASS_ORDER, 'missing'].map((c) => [c, 0]));
  const byKind = {};
  let total = 0;
  for (const { name, text } of [...files].sort((a, b) => a.name.localeCompare(b.name))) {
    const doc = parse(text);
    if (!doc || typeof doc !== 'object') continue;
    for (const { path, node } of valueObjects(doc)) {
      total++;
      const kind = node.kind ?? null;
      byKind[kind ?? 'none'] = (byKind[kind ?? 'none'] ?? 0) + 1;
      const hasUnit = 'unit' in node && node.unit !== null && String(node.unit).trim() !== '';
      const key = hasUnit ? String(node.unit) : null;
      const c = key === null ? classifyUnit(undefined) : (units[key] ??= { ...classifyUnit(key), count: 0 });
      if (key !== null) units[key].count++;
      byClass[c.class]++;
      if (c.class === 'nonconforming' || c.class === 'missing') {
        listed.push({ file: name, path, kind, unit: key, class: c.class, issues: c.issues });
      }
    }
  }
  const sortedUnits = Object.fromEntries(Object.keys(units).sort().map((k) => [k, units[k]]));
  return {
    note: 'C73 unit audit (D-59): report only, data files are not changed. Classes and lists in tools/c73_units_audit.mjs; listed = values whose unit is missing or nonconforming.',
    sources: SOURCES,
    conversions: CONVERSIONS,
    total,
    by_kind: Object.fromEntries(Object.keys(byKind).sort().map((k) => [k, byKind[k]])),
    by_class: byClass,
    units: sortedUnits,
    listed,
  };
}

export function dataFiles(root) {
  return readdirSync(`${root}data`)
    .filter((f) => f.endsWith('.yaml'))
    .map((f) => ({ name: `data/${f}`, text: readFileSync(`${root}data/${f}`, 'utf8') }));
}

export const REPORT = 'data/reports/units_audit.json';
export const render = (report) => JSON.stringify(report, null, 1) + '\n';

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const root = fileURLToPath(new URL('../', import.meta.url));
  const text = render(unitsAuditReport(dataFiles(root)));
  if (process.argv.includes('--check')) {
    const old = readFileSync(root + REPORT, 'utf8');
    if (old !== text) {
      console.error(`${REPORT} is out of date: run node tools/c73_units_audit.mjs`);
      process.exit(1);
    }
  } else {
    writeFileSync(root + REPORT, text);
  }
  const r = JSON.parse(text);
  console.log(`${r.total} values; by class ${JSON.stringify(r.by_class)}; listed ${r.listed.length}`);
}
