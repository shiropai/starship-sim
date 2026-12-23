// C62 part 1 (Duet D-60): source archive lookup.
// Lists every source in the `sources` map of each data/*.yaml and writes one
// record per (file, source id) to data/reference/archive/source_archive.yaml.
//
// The lookup only reads existing Internet Archive snapshots through the
// Wayback Availability JSON API (https://archive.org/wayback/available,
// documented at https://archive.org/help/wayback_api.php). It never submits a
// save request.
// - archived: the API returned a closest capture that is available with an
//   HTTP 2xx capture status, or the source URL is itself a Wayback snapshot;
// - no_snapshot: the API answered without error and returned no capture, or
//   only a capture whose status is not 2xx (kept in closest_capture);
// - unverified (【找不到】): no URL, or the API kept failing (reason given).
// The API returns only one capture (the most recent, or the one closest to a
// timestamp); no_snapshot means "this API returned nothing on the lookup
// date", not proof that no capture exists.
//
// Usage:
//   node tools/c62_archive_lookup.mjs --query  query archive.org for every source without a stored snapshot, write the file
//   node tools/c62_archive_lookup.mjs          rebuild from the stored results
//   node tools/c62_archive_lookup.mjs --retry  query again only the records still unverified
//   node tools/c62_archive_lookup.mjs --check  exit 1 if the file is stale
// Without --query or --retry nothing touches the network: stored results are reused for
// a source whose URL is unchanged, and a new or changed source is unverified.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { parse, stringify } from 'yaml';

const OUT = 'data/reference/archive/source_archive.yaml';
const API = 'https://archive.org/wayback/available';
const DOC = 'https://archive.org/help/wayback_api.php';

export const WAYBACK = /^https?:\/\/web\.archive\.org\/web\/(\d{4,14})\/(.+)$/;

export function snapshotDate(ts) {
  if (ts.length >= 8) return `${ts.slice(0, 4)}-${ts.slice(4, 6)}-${ts.slice(6, 8)}`;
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

// One API call through curl (curl honours the environment's proxy settings).
function availability(url, timestamp) {
  const args = ['-sS', '--max-time', '40', '--get', '--data-urlencode', `url=${url}`];
  if (timestamp) args.push('--data-urlencode', `timestamp=${timestamp}`);
  args.push(API);
  return JSON.parse(execFileSync('curl', args, { encoding: 'utf8' }));
}

const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

// Query with retries. Returns { answer } or { error }.
function query(url, timestamp) {
  let last = 'unknown';
  for (let i = 0; i < 4; i++) {
    if (i) sleep(5000 * i);
    try {
      const a = availability(url, timestamp);
      if (a.error) { last = `${a.error.code}: ${a.error.message}`; continue; }
      return { answer: a };
    } catch (e) { last = String(e.message).split('\n')[0]; }
  }
  return { error: last };
}

// Turn an API answer into a record (pure; used by --query and by the tests).
export function fromAnswer(base, answer, queried, date) {
  const c = answer?.archived_snapshots?.closest;
  const q = { queried_url: queried.url, ...(queried.timestamp ? { queried_timestamp: queried.timestamp } : {}), lookup_date: date };
  if (c && c.available === true && /^2\d\d$/.test(String(c.status))) {
    const m = WAYBACK.exec(String(c.url));
    if (m && m[1] === String(c.timestamp)) {
      return { ...base, status: 'archived', snapshot_url: c.url, snapshot_date: snapshotDate(m[1]), original_url: m[2], capture_status: String(c.status), how: 'Wayback Availability API 回傳的最近快照。', ...q };
    }
  }
  const r = { ...base, status: 'no_snapshot', how: 'Wayback Availability API 沒有回傳 HTTP 2xx 的快照。', ...q };
  if (c) r.closest_capture = { url: c.url, timestamp: String(c.timestamp), status: String(c.status), available: c.available };
  return r;
}

function fromUrl(base, m) {
  const r = { ...base, status: 'archived', snapshot_url: base.url, snapshot_date: snapshotDate(m[1]), original_url: m[2], how: '來源網址本身就是 Wayback Machine 快照，日期取自網址中的時間戳。' };
  if (m[1].length < 8) r.note = '網址只有年份，Wayback 會轉到該年最接近的快照。';
  return r;
}

// A stored archived snapshot is kept by --query too: it is closer to the date the
// source was read, and a newer capture may no longer show the quoted figure. `ask` and `pause`
// are replaced in the tests.
export function record(src, previous, live, date, ask = query, pause = 1500) {
  const base = { file: src.file, id: src.id, url: src.url };
  if (!src.url) return { ...base, status: 'unverified', label: '【找不到】', reason: '來源沒有網址，無從查詢存檔。' };
  const m = WAYBACK.exec(src.url);
  if (m && m[1].length >= 8) return fromUrl(base, m);
  const keep = previous && previous.url === src.url && previous.status !== 'unverified';
  if (live === 'retry' && keep) return previous;
  if (live && keep && previous.status === 'archived') return previous;
  if (live) {
    const queried = m ? { url: m[2], timestamp: m[1] } : { url: src.url };
    const res = ask(queried.url, queried.timestamp);
    sleep(pause);
    if (res.error) return { ...base, status: 'unverified', label: '【找不到】', reason: `${date} 查詢 archive.org 失敗四次（${res.error}）。` };
    const r = fromAnswer(base, res.answer, queried, date);
    if (m) r.how = `來源網址是只有年份的 Wayback 快照（${m[1]}），以原網址與該年份查詢最接近的快照。`;
    return r;
  }
  if (previous && previous.url === src.url) return previous;
  if (m) return fromUrl(base, m);
  return { ...base, status: 'unverified', label: '【找不到】', reason: '新增或改過網址的來源，尚未查詢；執行 --query 更新。' };
}

export function build({ dir = 'data', previous = [], live = false, date, lookupDate } = {}) {
  const prev = new Map(previous.map((r) => [`${r.file}#${r.id}`, r]));
  const records = collect(dir).map((s) => {
    const r = record(s, prev.get(`${s.file}#${s.id}`), live, date);
    if (live) process.stderr.write(`${r.status.padEnd(12)} ${s.file}#${s.id}\n`);
    return r;
  });
  const counts = {};
  for (const r of records) counts[r.status] = (counts[r.status] ?? 0) + 1;
  const lookup = {
    date: lookupDate,
    status: 'ran',
    method: `Wayback Availability JSON API（${API}，說明：${DOC}），每個網址查一次最近的快照；只讀既有快照，不送出存檔請求。`,
    limits: 'API 只回傳一個快照；no_snapshot 表示查詢當天這個 API 沒有回傳 2xx 快照，不代表 Internet Archive 一定沒有存檔。',
  };
  return { lookup, source_files: [...new Set(records.map((r) => r.file))], counts, records };
}

const header = '# 由 tools/c62_archive_lookup.mjs 產生（Duet D-60，C62 第 1 部分）。不要手改；改來源後重跑工具。\n';

if (import.meta.url === `file://${process.argv[1]}`) {
  const old = existsSync(OUT) ? parse(readFileSync(OUT, 'utf8')) : null;
  const previous = old?.records ?? [];
  const retry = process.argv.includes('--retry');
  if (process.argv.includes('--query') || retry) {
    const today = new Date().toISOString().slice(0, 10);
    const b = build({ previous, live: retry ? 'retry' : true, date: today, lookupDate: today });
    writeFileSync(OUT, header + stringify(b, { lineWidth: 0 }));
    console.log(`${b.records.length} records`, JSON.stringify(b.counts));
  } else {
    const b = build({ previous, lookupDate: old?.lookup?.date });
    const text = header + stringify(b, { lineWidth: 0 });
    if (process.argv.includes('--check')) {
      if (readFileSync(OUT, 'utf8') !== text) { console.error(`${OUT} is stale; rerun node tools/c62_archive_lookup.mjs`); process.exit(1); }
      console.log('up to date');
    } else {
      writeFileSync(OUT, text);
      console.log(`${b.records.length} records`, JSON.stringify(b.counts));
    }
  }
}
