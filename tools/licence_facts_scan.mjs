// C44 part 2 (Duet D-107, supervisor test-review-2026-12-19-c §3): "facts
// only" scan of the licence inventory. Report only: it never changes
// data/reference/licenses.yaml or any other file.
//
// For every entry of data/reference/licenses.yaml whose rights.status is
// 待查證 (in `reference` items and in `downloads`) it lists, for each file the
// entry names (used_in; for a download also derived_files and scripts):
//   1. the file type (extension), and whether it is binary or media: image,
//      video, raster, 3-D model, archive or other binary (by extension, or by
//      a NUL byte in the first 8 KiB);
//   2. every quoted passage in the file longer than one sentence or longer
//      than 200 characters (the screening threshold of the review, not a pass
//      condition), in full, for the supervisor to read;
//   3. whether the file refers to an image or video path or embeds a link
//      (markdown image, <img>/<video>/<iframe>, a video-site watch/embed URL).
// Class: A if any file is binary or media, or the file itself was downloaded:
// the entry is in `downloads`; or the file says in its first 40 lines that it
// is an unmodified or verbatim copy, or was downloaded from somewhere; or the
// entry's URL is a data file (DATA_EXT) and the file has the same extension.
// Otherwise B candidate. These are screening rules for the supervisor.
//
// Quoted passages:
// - In YAML and JSON files, the whole value of a key named `quote`, `quoted`
//   or ending in `_quote` is one passage (each string of a list value is one
//   passage): this is how the repo stores quotes (D-107 review 2, item 1).
// - Inside every other string value of a YAML or JSON file, and in other
//   text files, text between “ ” or ‘ ’, between " " (YAML and JSON are read
//   with the parser, so scalar delimiters are not quotes), and between ' '
//   after a non-word character and before one (so apostrophes such as "isn't"
//   are not quotes). YAML comments are searched as raw text.
// - Program files (CODE_EXT) are not searched for quotes: their strings are
//   paths, patterns and messages (review 2, item 2). Their type and media
//   references are still listed.
// A passage has more than one sentence when it holds a sentence end
// (. ! ? 。 ！ ？) followed by more text. Each passage is listed once per file
// (review 2, item 3), in `quotes_by_file`, with the ids of the records that
// use it (the nearest enclosing `id`) and the `source` next to it, if any.
//
// Usage: node tools/licence_facts_scan.mjs           (writes the report)
//        node tools/licence_facts_scan.mjs --check   (exit 1 if out of date)
import { existsSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';

export const LONG_CHARS = 200;
export const MEDIA = {
  image: ['.png', '.jpg', '.jpeg', '.gif', '.bmp', '.webp', '.svg', '.ico', '.heic'],
  video: ['.mp4', '.mov', '.webm', '.avi', '.mkv', '.m4v'],
  raster: ['.tif', '.tiff', '.nc', '.grib', '.grb', '.grb2', '.hgt', '.dem', '.exr', '.hdr', '.ktx2', '.dds'],
  model: ['.glb', '.gltf', '.obj', '.stl', '.fbx', '.usdz', '.blend', '.ply', '.3ds'],
  archive: ['.zip', '.gz', '.tgz', '.tar', '.7z', '.xz', '.bz2', '.rar'],
  binary: ['.pdf', '.bin', '.wasm', '.dat', '.mp3', '.wav', '.ogg', '.flac'],
};
const MEDIA_REF = /[\w./%-]+\.(?:png|jpe?g|gif|webp|svg|bmp|tiff?|mp4|mov|webm|avi|mkv|m4v)\b/gi;
const EMBED = /!\[[^\]]*\]\([^)]*\)|<(?:img|video|iframe|embed|source)\b[^>]*>|(?:youtube\.com\/(?:watch|embed)|youtu\.be\/|vimeo\.com\/)[^\s"')]*/gi;
const DOWNLOADED = /\bunmodified\b|\bverbatim cop|\bcopied verbatim|\brows (?:are )?copied\b|\bas downloaded\b|\bdownloaded (?:\d{4}-\d\d-\d\d )?from\b/i;
/** Data-file extensions: a file of the same type as the source URL is taken as a copy of the download. */
export const DATA_EXT = ['.csv', '.tsv', '.txt', '.dat', '.json', '.nc', '.zip', '.gz', '.for', '.f'];
/** Program files: strings in them are not quotes (review 2, item 2). */
export const CODE_EXT = ['.py', '.rs', '.mjs', '.js', '.cjs', '.ts', '.tsx', '.sh'];
/** Keys whose whole value is a quote (review 2, item 1). */
export const QUOTE_KEY = /^(?:quote|quoted)$|_quote$/;

export function mediaKind(file, bytes) {
  const ext = extname(file).toLowerCase();
  for (const [k, list] of Object.entries(MEDIA)) if (list.includes(ext)) return k;
  if (bytes && bytes.subarray(0, 8192).includes(0)) return 'binary';
  return null;
}

/** Quoted passages inside one piece of text (quotes searched literally). */
export function quotesIn(text, withDouble) {
  const out = [];
  const pats = [/“([^”]+)”/g, /‘([^’]+)’/g, /(?<![\w])'([^'\n]{2,}?)'(?![\w])/g];
  if (withDouble) pats.push(/"([^"\n]+)"/g);
  for (const re of pats) for (const m of text.matchAll(re)) out.push(m[1]);
  return out;
}

export function sentences(q) {
  const ends = q.match(/[.!?。！？](?=\s+\S|[^\s.!?。！？\d)\]"'”’])/g);
  return (ends ? ends.length : 0) + 1;
}

/**
 * Walk a parsed YAML or JSON document. Returns pieces [text, whole, id, source]:
 * `whole` is true for the value of a quote key (the text is itself a passage),
 * false for any other string (searched for quote marks). `id` is the nearest
 * enclosing record id, `source` the `source` next to a quote key.
 */
export function pieces(v, acc = [], id = null, source = null, whole = false) {
  if (typeof v === 'string') acc.push([v, whole, id, source]);
  else if (Array.isArray(v)) v.forEach((x) => pieces(x, acc, id, source, whole));
  else if (v && typeof v === 'object') {
    const here = typeof v.id === 'string' || typeof v.id === 'number' ? String(v.id) : id;
    const src = typeof v.source === 'string' ? v.source : null;
    for (const [k, x] of Object.entries(v)) {
      const q = QUOTE_KEY.test(k);
      pieces(x, acc, here, q ? src : source, whole || q);
    }
  }
  return acc;
}

/** Facts of one file, or { exists: false }. */
export function scanFile(root, file) {
  const p = join(root, file);
  if (!existsSync(p) || statSync(p).isDirectory()) return { file, exists: false };
  const bytes = readFileSync(p);
  const ext = extname(file).toLowerCase() || '(none)';
  const kind = mediaKind(file, bytes);
  if (kind) return { file, exists: true, type: ext, binary_media: kind, program: false, downloaded: false, long_quotes: [], media_refs: [] };
  const text = bytes.toString('utf8');
  let parts = [];
  if (CODE_EXT.includes(ext)) {
    parts = [];
  } else if (ext === '.yaml' || ext === '.yml' || ext === '.json') {
    let doc = null;
    try {
      doc = ext === '.json' ? JSON.parse(text) : parse(text);
    } catch {
      doc = null;
    }
    parts = doc === null ? [[text, false, null, null]] : pieces(doc);
    // YAML comments are not values: search them as raw text too.
    if (ext !== '.json') parts.push([text.split('\n').filter((l) => /^\s*#/.test(l)).join('\n'), false, null, null]);
  } else {
    parts = [[text, false, null, null]];
  }
  const byText = new Map();
  for (const [s, whole, id, source] of parts) {
    for (const q of whole ? [s.trim()] : quotesIn(s, true)) {
      const n = sentences(q);
      if (!(q.length > LONG_CHARS || n > 1)) continue;
      const e = byText.get(q) ?? { chars: q.length, sentences: n, text: q, ids: [], sources: [] };
      if (id !== null && !e.ids.includes(id)) e.ids.push(id);
      if (source !== null && !e.sources.includes(source)) e.sources.push(source);
      byText.set(q, e);
    }
  }
  const long = [...byText.values()];
  const refs = [...new Set([...(text.match(MEDIA_REF) ?? []), ...(text.match(EMBED) ?? [])])].sort();
  const head = text.split('\n').slice(0, 40).join('\n');
  return { file, exists: true, type: ext, binary_media: null, program: CODE_EXT.includes(ext), downloaded: DOWNLOADED.test(head), long_quotes: long, media_refs: refs };
}

/** All 待查證 entries of an inventory with their files. */
export function pending(inv) {
  const out = [];
  for (const e of inv.reference ?? []) {
    for (const it of e.items ?? []) {
      if (it?.rights?.status !== '待查證') continue;
      out.push({ section: 'reference', path: e.path, id: it.id, title: it.title ?? null, urls: [it.url, ...(it.other_urls ?? [])].filter(Boolean), files: [...(it.used_in ?? [])] });
    }
  }
  for (const it of inv.downloads ?? []) {
    if (it?.rights?.status !== '待查證') continue;
    out.push({ section: 'downloads', path: null, id: it.id, title: it.title ?? null, urls: [it.url].filter(Boolean), files: [...(it.derived_files ?? []), ...(it.scripts ?? [])] });
  }
  return out;
}

export function scan(inv, root) {
  const cache = new Map();
  const scanned = (f) => {
    if (!cache.has(f)) cache.set(f, scanFile(root, f));
    return cache.get(f);
  };
  const entries = pending(inv).map((e) => {
    const facts = e.files.map(scanned);
    const reasons = [];
    if (e.section === 'downloads') reasons.push('downloaded data (licenses.yaml downloads section)');
    for (const f of facts) {
      if (f.binary_media) reasons.push(`${f.file}: ${f.binary_media}`);
      if (f.downloaded) reasons.push(`${f.file}: says it is an unmodified, verbatim or downloaded copy`);
      const same = e.urls.find((u) => DATA_EXT.includes(extname(new URL(u).pathname).toLowerCase()) && extname(new URL(u).pathname).toLowerCase() === f.type);
      if (f.exists && same) reasons.push(`${f.file}: same data type as the source file ${same}`);
    }
    // Quotes are listed once per file in quotes_by_file; an entry keeps the count.
    const files = facts.map(({ long_quotes, ...f }) => (f.exists ? { ...f, long_quotes: long_quotes.length } : f));
    return { ...e, files, class: reasons.length ? 'A' : 'B candidate', class_reasons: reasons };
  });
  const quotes_by_file = {};
  for (const f of [...cache.keys()].sort()) {
    const q = cache.get(f).long_quotes ?? [];
    if (q.length) quotes_by_file[f] = q;
  }
  return {
    note:
      'C44 part 2 (D-107), facts-only scan of the 待查證 entries of data/reference/licenses.yaml; report only, it changes no status. ' +
      'Long quotes (over 200 characters or more than one sentence) are a screening list for the supervisor, not a pass condition; ' +
      'each is listed once per file in quotes_by_file with the record ids that use it and its source. Program files are not searched for quotes. ' +
      'Generated by tools/licence_facts_scan.mjs; do not edit.',
    long_chars: LONG_CHARS,
    counts: {
      entries: entries.length,
      A: entries.filter((e) => e.class === 'A').length,
      B_candidate: entries.filter((e) => e.class !== 'A').length,
      files_missing: entries.reduce((n, e) => n + e.files.filter((f) => !f.exists).length, 0),
      files_with_long_quotes: Object.keys(quotes_by_file).length,
      long_quotes: Object.values(quotes_by_file).reduce((n, q) => n + q.length, 0),
      long_quotes_over_200_chars: Object.values(quotes_by_file).reduce((n, q) => n + q.filter((x) => x.chars > LONG_CHARS).length, 0),
    },
    entries,
    quotes_by_file,
  };
}

const ROOT = fileURLToPath(new URL('..', import.meta.url));
export const REPORT = join(ROOT, 'data/reports/licence_facts_scan.json');

export function build() {
  const inv = parse(readFileSync(join(ROOT, 'data/reference/licenses.yaml'), 'utf8'));
  return JSON.stringify(scan(inv, ROOT), null, 1) + '\n';
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const s = build();
  if (process.argv.includes('--check')) {
    const ok = existsSync(REPORT) && readFileSync(REPORT, 'utf8') === s;
    console.log(ok ? 'report matches' : `${REPORT} is out of date: run node tools/licence_facts_scan.mjs`);
    process.exit(ok ? 0 : 1);
  }
  writeFileSync(REPORT, s);
  const r = JSON.parse(s);
  console.log(JSON.stringify(r.counts));
}
