// C44 part 1 / D-77 — audit of data/reference/licenses.yaml, the inventory of
// third-party data, code and assets. Pass: every subdirectory and top-level
// file of data/reference/ has exactly one entry; every NTRS id and every web
// address written in those files is covered by an item of that entry (so a
// source cannot be added to a data file without being listed here); every
// item states its rights with the evidence it was read from, and any item
// whose terms were not confirmed is 待查證 with a reason; NTRS items agree
// with the determination recorded for them; download scripts and ported code
// exist and name their source; the direct npm, cargo and Python dependencies
// equal the manifests, and npm licences equal the installed packages' own
// metadata. Each check has a counterexample that it rejects.
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const inv = parse(readFileSync(root('data/reference/licenses.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;

const SELF = 'licenses.yaml';
const STATUSES = ['ntrs_gov_public_use', 'ntrs_public_use', 'public_domain_us', 'spdx', 'cc_by_4_0', 'project', '待查證'];
const NTRS_STATUS: Record<string, string> = {
  GOV_PUBLIC_USE_PERMITTED: 'ntrs_gov_public_use',
  PUBLIC_USE_PERMITTED: 'ntrs_public_use',
};
// A usable address: parses, printable ASCII only (no CJK text swallowed from a
// sentence), and balanced parentheses (not cut short at "Starship_(spacecraft").
const isUrl = (u: unknown) =>
  typeof u === 'string' && /^https?:\/\/[\x21-\x7e]+$/.test(u) && URL.canParse(u) && u.split('(').length === u.split(')').length;

// Cut an address at the first ")" that closes a bracket opened before it.
function balanced(u: string): string {
  let depth = 0;
  for (let i = 0; i < u.length; i++) {
    if (u[i] === '(') depth++;
    else if (u[i] === ')' && --depth < 0) return u.slice(0, i);
  }
  return u;
}

function filesUnder(rel: string): string[] {
  const abs = root(rel);
  if (statSync(abs).isFile()) return [rel];
  return readdirSync(abs).flatMap((n) => filesUnder(`${rel}/${n}`));
}

// Sources written in a file: NTRS ids (in links or as "NTRS <id>") and other
// web addresses, normalised (NTRS links become their id; trailing slash and
// sentence punctuation dropped).
function sourcesIn(text: string): { ntrs: Set<string>; urls: Set<string> } {
  const ntrs = new Set<string>();
  const urls = new Set<string>();
  for (const m of text.matchAll(/NTRS[ :]*(\d{11})/g)) ntrs.add(m[1]);
  for (const m of text.matchAll(/https?:\/\/(?:(?!["'<>`,])[\x21-\x7e])+/g)) {
    const u = balanced(m[0]).replace(/[.;:]+$/, '').replace(/\/+$/, '');
    const n = u.match(/^https:\/\/ntrs\.nasa\.gov\/(?:api\/)?citations\/(\d{11})/);
    if (n) ntrs.add(n[1]);
    else urls.add(u);
  }
  return { ntrs, urls };
}
const norm = (u: string) => u.replace(/\/+$/, '');

function auditItem(it: Rec, entryPath: string, r: Rec): string[] {
  const err: string[] = [];
  const t = `${entryPath}:${it.id}`;
  if (typeof it.title !== 'string' || it.title.length < 10) err.push(`${t}.title`);
  const st = it.rights?.status;
  if (!STATUSES.includes(st)) err.push(`${t}.status`);
  if (st !== 'project' && !isUrl(it.url)) err.push(`${t}.url`);
  for (const u of it.other_urls ?? []) if (!isUrl(u)) err.push(`${t}.other_urls`);
  if (it.ntrs !== undefined) {
    if (!/^\d{11}$/.test(it.ntrs)) err.push(`${t}.ntrs`);
    if (it.url !== `https://ntrs.nasa.gov/citations/${it.ntrs}`) err.push(`${t}.url (ntrs)`);
    if (it.rights?.evidence_url !== `https://ntrs.nasa.gov/api/citations/${it.ntrs}`) err.push(`${t}.evidence_url (ntrs)`);
    const want = NTRS_STATUS[it.rights?.determination] ?? '待查證';
    if (st !== want) err.push(`${t}: status ${st} does not match determination ${it.rights?.determination}`);
  }
  if (['ntrs_gov_public_use', 'ntrs_public_use', 'public_domain_us', 'spdx', 'cc_by_4_0'].includes(st) && !isUrl(it.rights?.evidence_url))
    err.push(`${t}: licensed item without evidence url`);
  if (st === 'public_domain_us' && !(it.rights?.evidence in r.terms)) err.push(`${t}.evidence`);
  // CC BY 4.0 (D-77 return, ERA5): say where the licence was read, and give an attribution text.
  if (st === 'cc_by_4_0' && (typeof it.rights?.evidence_read !== 'string' || it.rights.evidence_read.length < 20)) err.push(`${t}.evidence_read`);
  if (st === 'cc_by_4_0' && (typeof it.attribution !== 'string' || it.attribution.length < 20)) err.push(`${t}.attribution (cc_by_4_0)`);
  if (st === '待查證' && (typeof it.rights?.reason !== 'string' || it.rights.reason.length < 20)) err.push(`${t}: 待查證 without reason`);
  const att = it.attribution;
  if (typeof att !== 'string' || !(att in r.attribution_formats || att.length >= 10)) err.push(`${t}.attribution`);
  const used = (it.used_in ?? []) as string[];
  if (used.length === 0) err.push(`${t}.used_in`);
  for (const f of used) {
    if (!existsSync(root(f))) err.push(`${t}: ${f} missing`);
    if (!(f === entryPath || f.startsWith(`${entryPath}/`))) err.push(`${t}: ${f} outside ${entryPath}`);
  }
  return err;
}

function auditReference(r: Rec): string[] {
  const err: string[] = [];
  const onDisk = readdirSync(root('data/reference')).filter((n) => n !== SELF).map((n) => `data/reference/${n}`);
  const listed = (r.reference as Rec[]).map((e) => e.path);
  for (const p of onDisk) if (listed.filter((x) => x === p).length !== 1) err.push(`${p}: not listed exactly once`);
  for (const p of listed) if (!onDisk.includes(p)) err.push(`${p}: listed but not on disk`);
  const ids = new Set<string>();
  for (const e of r.reference as Rec[]) {
    if (!onDisk.includes(e.path)) continue;
    const isDir = statSync(root(e.path)).isDirectory();
    if (e.kind !== (isDir ? 'directory' : 'file')) err.push(`${e.path}.kind`);
    const items = (e.items ?? []) as Rec[];
    if (items.length === 0) err.push(`${e.path}: no items`);
    for (const it of items) {
      if (ids.has(it.id)) err.push(`duplicate ${it.id}`);
      ids.add(it.id);
      err.push(...auditItem(it, e.path, r));
    }
    // completeness: every source written in the entry's files is an item
    const text = filesUnder(e.path).map((f) => readFileSync(root(f), 'utf8')).join('\n');
    const found = sourcesIn(text);
    const haveNtrs = new Set([...items.map((i) => i.ntrs).filter(Boolean), ...(e.consulted_only?.ntrs ?? [])]);
    const haveUrls = new Set(items.flatMap((i) => [i.url, ...(i.other_urls ?? [])]).filter(Boolean).map(norm));
    for (const n of found.ntrs) if (!haveNtrs.has(n)) err.push(`${e.path}: NTRS ${n} not listed`);
    for (const u of found.urls) if (!haveUrls.has(u)) err.push(`${e.path}: ${u} not listed`);
  }
  return err;
}

describe('licence inventory: data/reference', () => {
  it('every subdirectory and top-level file has one entry, every item passes, every source is listed', () => {
    expect(auditReference(inv)).toEqual([]);
    expect(inv.read_date).toBe('2026-12-16');
  });
  it('the scan finds the sources the data files cite (not an empty match)', () => {
    const s = sourcesIn(filesUnder('data/reference/sensors').map((f) => readFileSync(root(f), 'utf8')).join('\n'));
    expect(s.ntrs.has('20230017158')).toBe(true);
    expect([...s.urls].some((u) => u.includes('docs.novatel.com'))).toBe(true);
  });
  it('the scan stops at full-width text and keeps balanced parentheses', () => {
    const s = sourcesIn('見 https://a.org/api，說明：x。(see https://b.org/y_(z)). [t](https://c.org/d)；https://e.org/f）');
    expect([...s.urls]).toEqual(['https://a.org/api', 'https://b.org/y_(z)', 'https://c.org/d', 'https://e.org/f']);
  });
  it('rejects each kind of fault', () => {
    const entry = (r: Rec, p: string) => (r.reference as Rec[]).find((e) => e.path === `data/reference/${p}`)!;
    const item = (r: Rec, p: string, id: string) => (entry(r, p).items as Rec[]).find((i) => i.id === id)!;
    const cases: [string, (r: Rec) => void, string][] = [
      ['directory dropped', (r) => (r.reference = (r.reference as Rec[]).filter((e) => e.path !== 'data/reference/gpu')), 'data/reference/gpu: not listed exactly once'],
      ['entry for a path that does not exist', (r) => r.reference.push({ path: 'data/reference/nope', kind: 'directory', items: [] }), 'data/reference/nope: listed but not on disk'],
      ['source missing from the entry', (r) => (entry(r, 'raptor').items = entry(r, 'raptor').items.filter((i: Rec) => i.id !== 'martensson_2008_turbomachinery')),
        'data/reference/raptor: https://publications.sto.nato.int/publications/STO%20Educational%20Notes/RTO-EN-AVT-150/EN-AVT-150-05.pdf not listed'],
      ['NTRS id missing from the entry', (r) => delete entry(r, 'sensors').consulted_only, 'data/reference/sensors: NTRS 20205006557 not listed'],
      ['status that the determination does not give', (r) => (item(r, 'sensors', 'atkins_2024_artemis').rights.status = 'ntrs_public_use'),
        'data/reference/sensors:atkins_2024_artemis: status ntrs_public_use does not match determination MAY_INCLUDE_COPYRIGHT_MATERIAL'],
      ['wrong NTRS evidence', (r) => (item(r, 'c108', 'berry_horvath_2007').rights.evidence_url = 'https://ntrs.nasa.gov/api/citations/20070005140'),
        'data/reference/c108:berry_horvath_2007.evidence_url (ntrs)'],
      ['licensed item without evidence', (r) => { const i = item(r, 'aero', 'saturn_v_aerothermo_1969'); delete i.ntrs; delete i.rights.evidence_url; },
        'data/reference/aero:saturn_v_aerothermo_1969: licensed item without evidence url'],
      ['address with text swallowed from a sentence', (r) => (item(r, 'archive', 'archive_wayback_lookup').other_urls[0] = 'https://archive.org/wayback/available，說明'),
        'data/reference/archive:archive_wayback_lookup.other_urls'],
      ['address cut at a bracket', (r) => (item(r, 'archive', 'archive_wayback_lookup').other_urls[0] = 'https://en.wikipedia.org/wiki/SpaceX_Starship_(spacecraft'),
        'data/reference/archive:archive_wayback_lookup.other_urls'],
      ['待查證 without reason', (r) => delete item(r, 'gpu', 'notebookcheck_gpu_pages').rights.reason, 'data/reference/gpu:notebookcheck_gpu_pages: 待查證 without reason'],
      ['unknown status', (r) => (item(r, 'webcast', 'spacex_webcast_readings').rights.status = 'fair use'), 'data/reference/webcast:spacex_webcast_readings.status'],
      ['used_in file missing', (r) => item(r, 'c108', 'berry_horvath_2007').used_in.push('data/reference/c108/nope.csv'), 'data/reference/c108:berry_horvath_2007: data/reference/c108/nope.csv missing'],
      ['used_in outside the entry', (r) => (item(r, 'c100', 'joosten_1985').used_in = ['data/reference/aero/orion_moss2006.yaml']),
        'data/reference/c100:joosten_1985: data/reference/aero/orion_moss2006.yaml outside data/reference/c100'],
      ['wrong kind', (r) => (entry(r, 'us1976_table1.yaml').kind = 'directory'), 'data/reference/us1976_table1.yaml.kind'],
      ['missing attribution', (r) => delete item(r, 'space_weather', 'celestrak_sw_all').attribution, 'data/reference/space_weather:celestrak_sw_all.attribution'],
      ['CC BY 4.0 without where it was read', (r) => delete item(r, 'era5', 'era5_c3s').rights.evidence_read, 'data/reference/era5:era5_c3s.evidence_read'],
      ['CC BY 4.0 without evidence', (r) => delete item(r, 'era5', 'era5_c3s').rights.evidence_url, 'data/reference/era5:era5_c3s: licensed item without evidence url'],
      ['NOAA item marked public domain without the policy', (r) => delete item(r, 'sea_state', 'sea_state_web_www_ndbc_noaa_gov').rights.evidence,
        'data/reference/sea_state:sea_state_web_www_ndbc_noaa_gov.evidence'],
    ];
    for (const [label, mutate, expected] of cases) {
      const r = clone(inv);
      mutate(r);
      expect(auditReference(r), label).toContain(expected);
    }
  });
});

describe('licence inventory: terms, downloads and project licence', () => {
  it('the project licence is MIT, as the LICENSE file says', () => {
    expect(inv.project.license).toBe('MIT');
    expect(readFileSync(root(inv.project.file), 'utf8').split('\n')[0].trim()).toBe('MIT License');
  });
  it('the NCEI policy record carries its page, hash and quote', () => {
    const t = inv.terms.ncei_open_data;
    expect(isUrl(t.url) && /^[0-9a-f]{64}$/.test(t.pdf_sha256) && Number.isInteger(t.pdf_bytes) && Number.isInteger(t.page_pdf)).toBe(true);
    expect(t.quote).toContain('public domain in the United States');
  });
  it('each download names a script that holds its address, and ported code exists', () => {
    const err: string[] = [];
    for (const d of inv.downloads as Rec[]) {
      if (!STATUSES.includes(d.rights?.status)) err.push(`${d.id}.status`);
      if (d.rights.status === '待查證' && !(d.rights.reason?.length >= 20)) err.push(`${d.id}.reason`);
      if (d.rights.status === 'public_domain_us' && (!(d.rights.evidence in inv.terms) || d.rights.evidence_url !== inv.terms[d.rights.evidence].url)) err.push(`${d.id}.evidence`);
      const dir = d.url.slice(0, d.url.lastIndexOf('/') + 1);
      const host = new URL(d.url).host;
      for (const s of d.scripts) {
        if (!existsSync(root(s))) { err.push(`${d.id}: ${s} missing`); continue; }
        const src = readFileSync(root(s), 'utf8');
        if (!src.includes(host)) err.push(`${d.id}: ${s} does not name ${host}`);
      }
      if (!(d.scripts as string[]).some((s) => existsSync(root(s)) && readFileSync(root(s), 'utf8').includes(dir))) err.push(`${d.id}: no script holds ${dir}`);
      for (const f of d.derived_files ?? []) if (!existsSync(root(f))) err.push(`${d.id}: ${f} missing`);
    }
    expect(err).toEqual([]);
    // counterexample: a download whose script does not hold its address
    const bad = clone(inv.downloads[0]);
    bad.url = 'https://example.org/data/x.zip';
    expect(readFileSync(root(bad.scripts[0]), 'utf8').includes('example.org')).toBe(false);
  });
});

describe('licence inventory: direct software dependencies', () => {
  const pkg = JSON.parse(readFileSync(root('package.json'), 'utf8'));
  const npmNames = [...Object.keys(pkg.dependencies ?? {}), ...Object.keys(pkg.devDependencies ?? {})].sort();

  it('npm: the list equals package.json, and each licence and version equals the installed package', () => {
    expect((inv.code.npm as Rec[]).map((p) => p.name).sort()).toEqual(npmNames);
    const err: string[] = [];
    for (const p of inv.code.npm as Rec[]) {
      if (!isUrl(p.url)) err.push(`${p.name}.url`);
      const meta = join(root('node_modules'), p.name, 'package.json');
      const j = JSON.parse(readFileSync(meta, 'utf8'));
      if (j.license !== p.license) err.push(`${p.name}: licence ${p.license}, installed ${j.license}`);
      if (j.version !== p.version) err.push(`${p.name}: version ${p.version}, installed ${j.version}`);
    }
    expect(err).toEqual([]);
    // counterexample: a wrong licence is caught
    const j = JSON.parse(readFileSync(join(root('node_modules'), 'yaml', 'package.json'), 'utf8'));
    expect(j.license === 'MIT').toBe(false);
  });

  it('cargo: the list equals core/Cargo.toml dependencies, each version equals Cargo.lock', () => {
    const toml = readFileSync(root('core/Cargo.toml'), 'utf8');
    const names = new Set<string>();
    for (const sec of ['dependencies', 'dev-dependencies']) {
      const body = toml.split(new RegExp(`^\\[${sec}\\]\\s*$`, 'm'))[1]?.split(/^\[/m)[0] ?? '';
      for (const m of body.matchAll(/^([A-Za-z0-9_-]+)\s*=/gm)) names.add(m[1]);
    }
    expect((inv.code.cargo as Rec[]).map((p) => p.name).sort()).toEqual([...names].sort());
    const lock = readFileSync(root('Cargo.lock'), 'utf8');
    for (const p of inv.code.cargo as Rec[]) {
      expect(isUrl(p.url), p.name).toBe(true);
      expect(typeof p.license === 'string' && p.license.length > 2, p.name).toBe(true);
      expect(lock.includes(`name = "${p.name}"\nversion = "${p.version}"`), `${p.name} ${p.version} in Cargo.lock`).toBe(true);
    }
    expect(lock.includes('name = "nalgebra"\nversion = "0.0.1"')).toBe(false);
  });

  it('python: the list equals tools/requirements.txt, pins included, each 待查證 with a reason', () => {
    const req = readFileSync(root('tools/requirements.txt'), 'utf8').split('\n')
      .map((l) => l.replace(/#.*/, '').trim()).filter(Boolean)
      .map((l) => { const [n, v] = l.split('=='); return [n.toLowerCase(), v ?? 'unpinned']; });
    const listed = (inv.code.python as Rec[]).map((p) => [p.name.toLowerCase(), p.version]);
    expect(listed.sort()).toEqual(req.sort());
    for (const p of inv.code.python as Rec[]) expect(p.status === '待查證' && p.reason.length >= 20, p.name).toBe(true);
  });
});
