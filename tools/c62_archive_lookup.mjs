// C62 part 1 (Duet D-60): source archive lookup.
// Lists every source in the `sources` map of each data/*.yaml and writes one
// record per (file, source id) to data/reference/archive/source_archive.yaml.
//
// The lookup only reads existing Internet Archive snapshots; it never submits
// a save request. On 2026-12-16 this environment could not reach archive.org
// (agent proxy refused the host, HTTP 403), so no snapshot query was run:
// - a source whose own URL is already a Wayback Machine snapshot
//   (https://web.archive.org/web/<timestamp>/<original>) is recorded as
//   `archived`, with the snapshot URL and the timestamp read from the URL;
// - every other source is recorded as `unverified`, label 【找不到】, with the
//   reason. `no_snapshot` is reserved for a query that ran and found nothing.
//
// Usage:
//   node tools/c62_archive_lookup.mjs          write the file
//   node tools/c62_archive_lookup.mjs --check  exit 1 if the file is stale
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { parse, stringify } from 'yaml';

const OUT = 'data/reference/archive/source_archive.yaml';
const LOOKUP = {
  date: '2026-12-16',
  status: 'unverified',
  label: '【找不到】',
  result: 'archive.org 經本環境代理被拒（HTTP 403，連線未建立），未送出任何快照查詢。',
  next_step: '使用者開放 archive.org 後，在本工具加上只讀既有快照的查詢並重跑，把 unverified 紀錄改成 archived 或 no_snapshot。',
};

const WAYBACK = /^https:\/\/web\.archive\.org\/web\/(\d{4,14})\/(.+)$/;

export function snapshotDate(ts) {
  const d = ts.slice(0, 8);
  if (ts.length >= 8) return `${d.slice(0, 4)}-${d.slice(4, 6)}-${d.slice(6, 8)}`;
  return ts; // year-only (or partial) timestamp: Wayback redirects to the nearest capture
}

export function collect(dir = 'data') {
  const out = [];
  for (const f of readdirSync(dir).filter((x) => x.endsWith('.yaml')).sort()) {
    const v = parse(readFileSync(`${dir}/${f}`, 'utf8'));
    const s = v?.sources;
    if (!s || typeof s !== 'object') continue;
    for (const [id, e] of Object.entries(s)) out.push({ file: `${dir}/${f}`, id, url: e?.url ?? null });
  }
  return out;
}

export function record({ file, id, url }) {
  if (!url) return { file, id, url: null, status: 'unverified', label: '【找不到】', reason: '來源沒有網址，無從查詢存檔。' };
  const m = WAYBACK.exec(url);
  if (m) {
    const r = { file, id, url, status: 'archived', snapshot_url: url, snapshot_date: snapshotDate(m[1]), original_url: m[2], how: '來源網址本身就是 Wayback Machine 快照，日期取自網址中的時間戳。' };
    if (m[1].length < 8) r.note = '網址只有年份，Wayback 會轉到該年最接近的快照；確切日期要等能連上 archive.org 再查。';
    return r;
  }
  return { file, id, url, status: 'unverified', label: '【找不到】', reason: '2026-12-16 連不到 archive.org，未查詢。' };
}

export function build(dir = 'data') {
  const records = collect(dir).map(record);
  const counts = {};
  for (const r of records) counts[r.status] = (counts[r.status] ?? 0) + 1;
  return { lookup: LOOKUP, source_files: [...new Set(records.map((r) => r.file))], counts, records };
}

const header = '# 由 tools/c62_archive_lookup.mjs 產生（Duet D-60，C62 第 1 部分）。不要手改；改來源後重跑工具。\n';

if (import.meta.url === `file://${process.argv[1]}`) {
  const text = header + stringify(build(), { lineWidth: 0 });
  if (process.argv.includes('--check')) {
    const cur = readFileSync(OUT, 'utf8');
    if (cur !== text) { console.error(`${OUT} is stale; rerun node tools/c62_archive_lookup.mjs`); process.exit(1); }
    console.log('up to date');
  } else {
    writeFileSync(OUT, text);
    const b = build();
    console.log(`${b.records.length} records`, JSON.stringify(b.counts));
  }
}
