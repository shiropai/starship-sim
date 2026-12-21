// Checks of data/reference/licenses.yaml, shared by the lint test
// (tests/lint/licenses_inventory.test.ts) and the release checkpoint
// (tests/checkpoints/C44_release.test.ts), so both run the same code.
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

export const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
export const inv = parse(readFileSync(root('data/reference/licenses.yaml'), 'utf8'));
export const clone = <T>(x: T): T => structuredClone(x);
export type Rec = Record<string, any>;

const SELF = 'licenses.yaml';
export const STATUSES = ['ntrs_gov_public_use', 'ntrs_public_use', 'public_domain_us', 'spdx', 'cc_by_4_0', 'project', '待查證'];
const NTRS_STATUS: Record<string, string> = {
  GOV_PUBLIC_USE_PERMITTED: 'ntrs_gov_public_use',
  PUBLIC_USE_PERMITTED: 'ntrs_public_use',
};
// A usable address: parses, printable ASCII only (no CJK text swallowed from a
// sentence), and balanced parentheses (not cut short at "Starship_(spacecraft").
export const isUrl = (u: unknown) =>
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

export function filesUnder(rel: string): string[] {
  const abs = root(rel);
  if (statSync(abs).isFile()) return [rel];
  return readdirSync(abs).flatMap((n) => filesUnder(`${rel}/${n}`));
}

// Sources written in a file: NTRS ids (in links or as "NTRS <id>") and other
// web addresses, normalised (NTRS links become their id; trailing slash and
// sentence punctuation dropped).
export function sourcesIn(text: string): { ntrs: Set<string>; urls: Set<string> } {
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

export function auditReference(r: Rec): string[] {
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

// Every entry whose terms were not confirmed (待查證), wherever it is listed
// (data items, downloads, packages), as "path:id". `rights` may carry
// facts_only_confirmed: the supervisor review that confirmed the repository
// and the page hold only facts, values, short quotes and addresses of it.
export function unverifiedEntries(node: unknown, path = ''): { id: string; confirmed?: string }[] {
  if (!node || typeof node !== 'object') return [];
  const n = node as Rec;
  const here = n.path ?? n.id ?? n.name;
  const at = here ? (path ? `${path}:${here}` : String(here)) : path;
  const r = n.rights ?? n;
  if (r.status === '待查證') return [{ id: at, confirmed: r.facts_only_confirmed }];
  return Object.values(n).flatMap((v) => unverifiedEntries(v, at));
}

const REVIEW = /^docs\/reviews\/[\w.-]+\.md$/;
// Entries that block publication: neither resolved nor confirmed in a review that exists.
export function publicationBlockers(r: Rec): string[] {
  return unverifiedEntries(r)
    .filter((e) => !(typeof e.confirmed === 'string' && REVIEW.test(e.confirmed) && existsSync(root(e.confirmed))))
    .map((e) => e.id);
}
