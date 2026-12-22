// C73 source-field completeness report (D-61). Report only: it never changes
// a data file. For every source of every data/*.yaml it records whether the
// five fields asked for are present: title, publisher, date, url and the date
// the source was read.
//
// The data files give each source as { title, url, kind, ... }; publisher and
// dates are usually written inside the title text, not as their own keys. So
// each field is reported two ways:
//   field  – an explicit key is present and non-empty (publisher, date, read);
//   hint   – what a fixed rule finds in the title text (rules below), or null.
// A field is listed under `missing` when it has neither. Hints are a reading
// aid for the producer, not a verification of the source.
//
// Usage: node tools/c73_source_fields.mjs           (writes the report)
//        node tools/c73_source_fields.mjs --check   (exit 1 if out of date)
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

export const FIELDS = ['title', 'publisher', 'date', 'url', 'read'];

/** Explicit keys accepted for each field (first non-empty one wins). */
export const KEYS = {
  title: ['title'],
  publisher: ['publisher', 'organization', 'author_org'],
  date: ['date', 'published', 'year'],
  url: ['url'],
  read: ['read', 'accessed', 'retrieved', 'read_date'],
};

/**
 * Publisher hint: of these names, the one that appears earliest in the title
 * as a whole word (NTRS, NASA's report server, is reported as "NASA (NTRS)"). The list is the set of publishing bodies the repository's sources
 * cite; a source naming none of them is reported without a publisher hint.
 */
export const PUBLISHERS = [
  'SpaceX', 'NASA', 'NACA', 'NTRS', 'NOAA', 'NCEI', 'NWS', 'FAA', 'FCC', 'NIST', 'AIAA', 'ESA', 'JAXA', 'DLR',
  'USAF', 'DoD', 'IERS', 'IAU', 'ICAO', 'ISO', 'CODATA', 'ECMWF', 'Copernicus', 'Wikipedia', 'Rocketdyne',
  'Blue Origin', 'ULA', 'Elsevier', 'Springer', 'Wiley', 'AMS', 'AGU', 'NRL', 'MIT', 'Caltech', 'JPL', 'Boeing',
];

const ISO_DATE = /\b(19|20)\d{2}-\d{2}(-\d{2})?\b/;
const YEAR = /(?<![\d.-])(19|20)\d{2}(?![\d.]|-\d)/;
/** Read hint: a verb of reading followed, within 80 characters, by an ISO date. */
const READ = /\b(read|accessed|retrieved|downloaded|captured|opened)\b[^\n]{0,80}?\b((?:19|20)\d{2}-\d{2}-\d{2})\b/i;

const nonEmpty = (v) => v !== undefined && v !== null && String(v).trim() !== '';

/** Hints found in a title string. */
export function titleHints(title) {
  const t = String(title ?? '');
  const read = t.match(READ);
  // The publication date is looked for with the read phrase removed, so a
  // read date is not mistaken for the publication date.
  const rest = read ? t.replace(read[0], ' ') : t;
  // The earliest date in the remaining text, ISO date or bare year.
  const dates = [rest.match(ISO_DATE), rest.match(YEAR)].filter(Boolean).sort((a, b) => a.index - b.index);
  const date = dates[0];
  // The publisher named earliest in the title.
  let pub = null;
  let at = Infinity;
  for (const p of PUBLISHERS) {
    const m = t.match(new RegExp(`(?:^|[^A-Za-z])(${p.replace(/ /g, '\\s+')})(?:[^A-Za-z]|$)`));
    if (m && m.index < at) {
      at = m.index;
      pub = p === 'NTRS' ? 'NASA (NTRS)' : p;
    }
  }
  return { publisher: pub, date: date ? date[0] : null, read: read ? read[2] : null };
}

/** Report for a list of { name, text } data files. */
export function sourceFieldsReport(files) {
  const rows = [];
  for (const { name, text } of [...files].sort((a, b) => a.name.localeCompare(b.name))) {
    const doc = parse(text);
    const sources = doc && typeof doc === 'object' ? doc.sources : undefined;
    if (!sources || typeof sources !== 'object') continue;
    for (const id of Object.keys(sources).sort()) {
      const s = sources[id] ?? {};
      const hints = titleHints(s.title);
      const fields = {};
      const missing = [];
      for (const f of FIELDS) {
        const key = KEYS[f].find((k) => nonEmpty(s[k]));
        const hint = f === 'title' || f === 'url' ? null : hints[f];
        fields[f] = { field: key ?? null, hint };
        if (!key && !hint) missing.push(f);
      }
      if (nonEmpty(s.url) && !/^https?:\/\//.test(String(s.url))) missing.push('url_not_http');
      rows.push({ file: name, id, fields, missing });
    }
  }
  const count = (f) => rows.filter((r) => r.missing.includes(f)).length;
  return {
    note: 'C73 source-field report (D-61): report only, data files are not changed. field = explicit key; hint = found in the title by the rules in tools/c73_source_fields.mjs; missing = neither.',
    total: rows.length,
    missing_counts: Object.fromEntries([...FIELDS, 'url_not_http'].map((f) => [f, count(f)])),
    complete: rows.filter((r) => r.missing.length === 0).length,
    sources: rows,
  };
}

export function dataFiles(root) {
  return readdirSync(`${root}data`)
    .filter((f) => f.endsWith('.yaml'))
    .map((f) => ({ name: `data/${f}`, text: readFileSync(`${root}data/${f}`, 'utf8') }));
}

export const REPORT = 'data/reports/source_fields.json';
export const render = (report) => JSON.stringify(report, null, 1) + '\n';

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const root = fileURLToPath(new URL('../', import.meta.url));
  const text = render(sourceFieldsReport(dataFiles(root)));
  if (process.argv.includes('--check')) {
    const old = readFileSync(root + REPORT, 'utf8');
    if (old !== text) {
      console.error(`${REPORT} is out of date: run node tools/c73_source_fields.mjs`);
      process.exit(1);
    }
  } else {
    writeFileSync(root + REPORT, text);
  }
  const r = JSON.parse(text);
  console.log(`${r.total} sources, ${r.complete} complete; missing: ${JSON.stringify(r.missing_counts)}`);
}
