// Writes the overview at the top of docs/CHECKPOINTS.md (counts by status and,
// for every checkpoint in progress, its Duet jobs) and the generated status line
// of README.md (spec rev and counts; spec §16.9 流程改善, 建議 5). Both come from the files
// that hold them (the rows of CHECKPOINTS.md, the dispatch table of Duet.md,
// the spec-rev mark of SPEC.md), so run it after any of these changes, in the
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

/** Duet.md dispatch table (## 派工表) as { id, ch, status }. */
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
    `更新：${date}，規格書 rev ${rev}，共 ${rows.length} 個。本節由 \`node tools/checkpoint_overview.mjs\` 產生，不要手改。`, '',
    '| 狀態 | 數量 | 編號 |', '|---|---|---|',
    line('✅ 通過', '✅'), line('進行中', '進行中'), line('待補依據', '待補依據'), line('只報告', '只報告'), line('待做', '待做'), line('卡住', '卡住'), line('併入其他編號', '併入'), '',
    '進行中、待補依據與只報告的項目，對應的 Duet 派工（狀態取自 Duet.md）：', '',
    '| 狀態 | 編號 | 已合併 | 未合併 |', '|---|---|---|---|',
    ...rows.filter((r) => /^(進行中|待補依據|只報告)/.test(r.status)).map((r) => `| ${/^(進行中|待補依據|只報告)/.exec(r.status)[1]} | ${r.id} | ${jobText(r.id)} |`),
    '', END].join('\n');
}

const README_BEGIN = '<!-- generated:start (tools/checkpoint_overview.mjs) -->';
const README_END = '<!-- generated:end -->';

/** README status line: spec rev and counts, read from SPEC.md and CHECKPOINTS.md. */
export function readmeBlock(doc, spec) {
  const rows = registerRows(doc);
  const rev = /<!-- spec-rev: (\d+) -->/.exec(spec)[1];
  const n = (s) => rows.filter((r) => r.status.startsWith(s));
  const done = n('✅');
  const flagged = done.filter((r) => r.status.startsWith('✅（含非正規／模擬數據）'));
  const merged = n('併入').map((r) => r.id).join('、');
  return [README_BEGIN,
    `- 共 ${rows.length} 個 checkpoint（規格書 rev ${rev} §16.9，C88–C140 為外部稽核、覆檢與 3D 流程重構新增；${merged} 已併入其他編號）：✅ ${done.length} 個（其中 ${flagged.length} 個用到非正規或模擬數據），待補依據 ${n('待補依據').length} 個，進行中 ${n('進行中').length} 個，只報告 ${n('只報告').length} 個，其餘待做。最新數字以 \`docs/CHECKPOINTS.md\` 為準（C56 的稽核會核對）。`,
    README_END].join('\n');
}

export function withReadmeBlock(readme, block) {
  const i = readme.indexOf(README_BEGIN);
  if (i >= 0) return readme.slice(0, i) + block + readme.slice(readme.indexOf(README_END) + README_END.length);
  const line = /^- 共 \d+ 個 checkpoint（規格書 rev .*$/m.exec(readme);
  if (!line) throw new Error('README.md: status line not found');
  return readme.slice(0, line.index) + block + readme.slice(line.index + line[0].length);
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
  writeFileSync(`${root}docs/CHECKPOINTS.md`, withOverview(doc, overview(doc, read('Duet.md'), spec, date)));
  writeFileSync(`${root}README.md`, withReadmeBlock(read('README.md'), readmeBlock(doc, spec)));
}
