// Writes the overview at the top of docs/CHECKPOINTS.md (counts by status and,
// for every checkpoint in progress, its Duet jobs) and the generated status line
// of README.md (only how many are done, so that a new spec rev or status does not
// change README; spec §16.9 流程改善, 建議 5). Both come from the files
// that hold them (the rows of CHECKPOINTS.md, the dispatch tables of Duet.md
// and its archive docs/duet/ARCHIVE.md, the spec-rev mark of SPEC.md), so run it after any of these changes, in the
// same commit (and after merging Duet or Gemini pull requests):
//   node tools/checkpoint_overview.mjs
// The overview's table rows do not start with "| Cnn |": that form is reserved
// for the register rows the audits (C56, C97) count.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const BEGIN = '<!-- overview:begin (tools/checkpoint_overview.mjs) -->';
const END = '<!-- overview:end -->';
const cells = (l) => l.split('|').slice(1, -1).map((c) => c.trim());

/** Checkpoints as { id, name, status }, one per id. */
export function registerRows(doc) {
  const rows = doc.split('\n').filter((l) => /^\| C\d{2,3} \|/.test(l)).map(cells);
  const known = /^(✅|待補依據|進行中|只報告|待做|卡住|併入)/;
  const out = new Map();
  for (const c of rows) {
    const plan = /^(P\d|—)$/.test(c[1]);
    const status = plan ? c[3] : c[2];
    if (out.has(c[0]) || !known.test(status ?? '')) continue;
    out.set(c[0], { id: c[0], name: plan ? c[2] : c[1], status });
  }
  return [...out.values()].sort((a, b) => Number(a.id.slice(1)) - Number(b.id.slice(1)));
}

/**
 * The dispatch table (## 派工表) of Duet.md and of its archive as one table, in
 * the order of the ids. The archive holds only jobs that are 已整合, and a job
 * is in one of the two: anything else could hide an open job, so it throws.
 */
export function dispatchTable(live, archive, { letter = 'D', status = 5, name = 'Duet.md', folder = 'duet' } = {}) {
  const rows = (text) => {
    const at = text.indexOf('\n## 派工表');
    if (at < 0) throw new Error('no 派工表 found');
    return text.slice(at).split('\n').filter((l) => new RegExp(`^\\| ${letter}-\\d+ \\|`).test(l));
  };
  const file = `docs/${folder}/ARCHIVE.md`;
  const old = rows(archive);
  for (const r of old) if (cells(r)[status] !== '已整合') throw new Error(`${file}: ${cells(r)[0]} is not 已整合`);
  const n = (r) => Number(/\d+/.exec(r)[0]);
  const all = [...rows(live), ...old].sort((a, b) => n(a) - n(b));
  all.forEach((r, i) => { if (i && n(r) === n(all[i - 1])) throw new Error(`${cells(r)[0]} is listed twice in ${name} and ${file}`); });
  return `\n## 派工表\n\n${all.join('\n')}\n`;
}

/** The same for Gemini.md, whose table has one column less before the status. */
export const geminiTable = (live, archive) => dispatchTable(live, archive, { letter: 'G', status: 4, name: 'Gemini.md', folder: 'gemini' });

/** Dispatch table (## 派工表) as { id, ch, status }. */
export function dispatchJobs(duet) {
  return duet.slice(duet.indexOf('\n## 派工表')).split('\n').filter((l) => /^\| D-\d+ \|/.test(l)).map(cells)
    .map((c) => ({ id: c[0], ch: c[1].match(/C\d{2,3}/g) ?? [], status: c[5] }));
}

export function overview(doc, duet, spec, date) {
  const rows = registerRows(doc);
  const jobs = dispatchJobs(duet);
  const rev = /<!-- spec-rev: (\d+) -->/.exec(spec)[1];
  const group = (s) => rows.filter((r) => r.status.startsWith(s));
  const line = (label, s) => { const g = group(s); return `| ${label} | ${g.length} | ${g.map((r) => r.id).join('、') || '無'} |`; };
  const jobText = (id) => {
    const own = jobs.filter((j) => j.ch.includes(id));
    const merged = own.filter((j) => j.status === '已整合').map((j) => j.id);
    const open = own.filter((j) => j.status !== '已整合').map((j) => `${j.id}（${j.status}）`);
    return `${merged.join('、') || '無'} | ${open.join('、') || '無'}`;
  };
  return [BEGIN, '## 總覽', '',
    `更新：${date}，規格書 rev ${rev}，共 ${rows.length} 個；通過的項目中有 ${flaggedCount(rows.filter((r) => r.status.startsWith('✅')))} 個含非正規或模擬數據。本節由 \`node tools/checkpoint_overview.mjs\` 產生，不要手改。`, '',
    '| 狀態 | 數量 | 編號 |', '|---|---|---|',
    line('✅ 通過', '✅'), line('進行中', '進行中'), line('待補依據', '待補依據'), line('只報告', '只報告'), line('待做', '待做'), line('卡住', '卡住'), line('併入其他編號', '併入'), '',
    '進行中、待補依據與只報告的項目，對應的 Duet 派工（狀態取自 Duet.md）：', '',
    '| 狀態 | 編號 | 已合併 | 未合併 |', '|---|---|---|---|',
    ...rows.filter((r) => /^(進行中|待補依據|只報告)/.test(r.status)).map((r) => `| ${/^(進行中|待補依據|只報告)/.exec(r.status)[1]} | ${r.id} | ${jobText(r.id)} |`),
    '', END].join('\n');
}

const README_BEGIN = '<!-- generated:start (tools/checkpoint_overview.mjs) -->';
const README_END = '<!-- generated:end -->';

/** How many of these rows are marked as using unofficial or simulated data. */
const flaggedCount = (rows) => rows.filter((r) => /非正規|模擬/.test(r.status)).length;

/** README status line: how many checkpoints are ticked, read from CHECKPOINTS.md. */
export function readmeBlock(doc) {
  const rows = registerRows(doc);
  const done = rows.filter((r) => r.status.startsWith('✅'));
  const unverified = done.filter((r) => r.status.startsWith('✅（未驗證')).length;
  return [README_BEGIN,
    `- Checkpoint 已完成 ${done.length}／${rows.length}（其中 ${flaggedCount(done)} 個含非正規或模擬數據${unverified ? `；其中 ${unverified} 個未驗證` : ''}）。各狀態的數量與完整總表見 [docs/CHECKPOINTS.md](docs/CHECKPOINTS.md)。`,
    README_END].join('\n');
}

export function withReadmeBlock(readme, block) {
  const i = readme.indexOf(README_BEGIN);
  if (i >= 0) return readme.slice(0, i) + block + readme.slice(readme.indexOf(README_END) + README_END.length);
  throw new Error('README.md: generated block not found');
}

export function withOverview(doc, block) {
  const i = doc.indexOf(BEGIN);
  if (i >= 0) return doc.slice(0, i) + block + doc.slice(doc.indexOf(END) + END.length);
  const at = doc.indexOf('\n| 編號 | 內容 | 狀態 |');
  if (at < 0) throw new Error('CHECKPOINTS.md: register table not found');
  return `${doc.slice(0, at)}\n${block}\n${doc.slice(at)}`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL('../', import.meta.url));
  const read = (p) => readFileSync(root + p, 'utf8');
  const doc = read('docs/CHECKPOINTS.md');
  const date = new Date().toLocaleDateString('sv-SE', { timeZone: 'Asia/Taipei' });
  const spec = read('docs/SPEC.md');
  writeFileSync(`${root}docs/CHECKPOINTS.md`, withOverview(doc, overview(doc, dispatchTable(read('Duet.md'), read('docs/duet/ARCHIVE.md')), spec, date)));
  writeFileSync(`${root}README.md`, withReadmeBlock(read('README.md'), readmeBlock(doc)));
}
