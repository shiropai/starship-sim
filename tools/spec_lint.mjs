#!/usr/bin/env node
// Spec lint (spec §16.5): stale-wording checks for docs/SPEC.md.
// Each rule is a regular expression for a wording type that a review found
// to be wrong. A hit fails CI. Exemptions:
//   - §16.5 itself (it lists the rule types in prose);
//   - in the historical sections §14 and §15 only, the one sentence or table
//     cell that ends in the inline marker 「已失效，見 §16.6」 (spec check #9
//     minor fix); the rest of the line is still checked;
//   - allocation rules (R10) do not apply inside §16.4 and §16.6, where
//     the allocation is defined or indexed.
// Usage: node tools/spec_lint.mjs [docs/SPEC.md]   (exit 1 on any hit)
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const S = '[^。；|\\n]'; // stay inside one clause / table cell
export const RULES = [
  { id: 'R1', why: '±3% on thrust or calibration reproduction; must be solver convergence (≤ 1e−6), not validation', re: new RegExp(`(推力|thrust)${S}{0,25}相?差\\s*±\\s*3\\s*%`) },
  { id: 'R2', why: 'unsourced value labelled design', re: /無來源者?標\s*`?design/ },
  { id: 'R3', why: 'stale V3 flight facts (V3 flew Flights 12, 13, 15)', re: new RegExp(`Flight 12\\s*只有計畫|V3\\s*(只有|僅)${S}{0,6}Flight 15|V3\\s*對\\s*Flight 12`) },
  { id: 'R4', why: '230 tf / 347 s as a gate, or C26 compared with 349.6 s', re: new RegExp(`(230 tf|347 s)${S}{0,30}(門檻|差\\s*±)|C26${S}{0,30}349\\.6 s${S}{0,10}比對`) },
  { id: 'R5', why: 'booster catches were Flights 7 and 8 (Block 2)', re: /助推器捕捉只有/ },
  { id: 'R6', why: '±% gate on an absolute T+ time; gate intervals, report absolute times', re: new RegExp(`T\\+\\d{1,2}:\\d{2}(:\\d{2})?${S}{0,40}差\\s*±`) },
  { id: 'R7', why: 'apogee/inclination gate: they are guidance inputs (self-validation)', re: new RegExp(`(遠地點|傾角)${S}{0,30}差\\s*±`) },
  { id: 'R8', why: 'Block 2 and V3 flights mixed in one item', re: /Flight (5|7|8|10|11)\s*[／/]\s*(12|13|15)\b/ },
  { id: 'R9', why: 'error "absorbed by calibration": only §16.6 tunables may be calibrated', re: new RegExp(`誤差由${S}{0,12}吸收`) },
  { id: 'R10', why: 'flight allocation restated outside §16.6', re: new RegExp(`(用|以)\\s*Flight \\d+${S}{0,12}(校準|校正)|Flight \\d+${S}{0,8}留出驗證`), allocation: true },
  { id: 'R11', why: 'agreement gate without a number', re: /與飛行一致|與(實驗|風洞)(數據|資料)?吻合/ },
  { id: 'R13', why: 'Ship catch: Ship 42 was caught on Flight 15 (Pad 2 tower)', re: /Ship\s*(尚無|沒有|還沒有?)[^。；|\n]{0,4}捕捉/ },
  { id: 'R12', why: 'custom correction factor (first principle)', re: /(?<!不得用|不得使用|撤回「)自訂修正係數/ },
];

const EXEMPT = '已失效，見 §16.6';
const HISTORICAL = /^1[45](\.|$)/;

// Remove each exempted clause: from the last 。；| (or line start) before the
// marker through the marker and a closing bracket.
export function stripExempt(line) {
  let out = line;
  for (let k = out.indexOf(EXEMPT); k >= 0; k = out.indexOf(EXEMPT)) {
    const head = out.slice(0, k);
    const start = Math.max(head.lastIndexOf('。'), head.lastIndexOf('；'), head.lastIndexOf('|')) + 1;
    let end = k + EXEMPT.length;
    const close = out.slice(end).search(/[）)]/);
    if (close >= 0 && !/[。；|]/.test(out.slice(end, end + close))) end += close + 1;
    out = out.slice(0, start) + out.slice(end);
  }
  return out;
}

export function lintSpec(text) {
  const hits = [];
  let section = '';
  text.split('\n').forEach((line, i) => {
    const h = /^#{1,6}\s+(\d+(?:\.\d+)*)/.exec(line);
    if (h) section = h[1];
    if (section === '16.5') return;
    const body = HISTORICAL.test(section) ? stripExempt(line) : line;
    for (const r of RULES) {
      if (r.allocation && (section === '16.6' || section === '16.4')) continue;
      const m = r.re.exec(body);
      if (m) hits.push({ line: i + 1, rule: r.id, why: r.why, match: m[0] });
    }
  });
  return hits;
}

// Schedule graph (spec §16.9 structure rules 1–3, ruling 22, supervisor on
// rev 347): every id C01..C{TOTAL} has exactly one row in a §16.9 table whose
// first column is 編號 and that has 優先 and 依賴 columns. 優先 is P0, P1, P2,
// 完成, 只報告 or 併入. 依賴 is 無 or a list of ids. A 併入 row names its owner
// in 依賴. No dependency on a 併入 id, no cycle, and no dependency on a lower
// priority (完成 and 只報告 count as satisfied).
export const SCHEDULE_TOTAL = 140;
const PRIORITIES = ['P0', 'P1', 'P2', '完成', '只報告', '併入'];
const RANK = { P0: 0, P1: 1, P2: 2, 完成: -1, 只報告: -1 };

export function scheduleRows(text) {
  const lines = text.split('\n');
  const start = lines.findIndex((l) => /^###\s+16\.9\b/.test(l));
  if (start < 0) return [];
  const rows = [];
  let cols = null;
  for (let i = start + 1; i < lines.length; i++) {
    const l = lines[i];
    if (/^#{1,3}\s/.test(l)) break; // next ### or higher section
    if (!l.startsWith('|')) { cols = null; continue; }
    const cells = l.split(/(?<!\\)\|/).slice(1, -1).map((c) => c.trim());
    if (!cols) { cols = cells; continue; }
    if (/^-+$/.test(cells[0].replace(/[:\s]/g, ''))) continue;
    const pi = cols.indexOf('優先');
    const di = cols.indexOf('依賴');
    if (cols[0] !== '編號' || pi < 0 || di < 0) continue;
    const m = /^C(\d+)$/.exec(cells[0]);
    rows.push({
      line: i + 1,
      id: cells[0],
      n: m ? Number(m[1]) : NaN,
      priority: cells[pi],
      deps: cells[di] === '無' ? [] : [...cells[di].matchAll(/C\d+/g)].map((x) => x[0]),
      depsRaw: cells[di],
    });
  }
  return rows;
}

export function checkSchedule(text, total = SCHEDULE_TOTAL) {
  const errs = [];
  const rows = scheduleRows(text);
  const byId = new Map();
  for (const r of rows) {
    if (!Number.isInteger(r.n) || r.n < 1 || r.n > total) errs.push(`line ${r.line}: bad id ${r.id}`);
    if (byId.has(r.id)) errs.push(`line ${r.line}: ${r.id} listed twice`);
    byId.set(r.id, r);
    if (!PRIORITIES.includes(r.priority)) errs.push(`${r.id}: priority 「${r.priority}」 not one of ${PRIORITIES.join(' ')}`);
    if (r.depsRaw !== '無' && r.deps.length === 0) errs.push(`${r.id}: 依賴 must be 無 or ids`);
    if (r.priority === '併入' && r.deps.length === 0) errs.push(`${r.id}: 併入 row names no owner`);
  }
  for (let n = 1; n <= total; n++) {
    const id = `C${String(n).padStart(2, '0')}`;
    if (!byId.has(id)) errs.push(`${id}: no §16.9 row`);
  }
  for (const r of rows) {
    for (const d of r.deps) {
      const t = byId.get(d);
      if (!t) { errs.push(`${r.id}: depends on unknown ${d}`); continue; }
      if (d === r.id) errs.push(`${r.id}: depends on itself`);
      if (t.priority === '併入') errs.push(`${r.id}: depends on merged ${d}; name its owner`);
      const a = RANK[r.priority];
      const b = RANK[t.priority];
      if (a !== undefined && a >= 0 && b !== undefined && b > a) errs.push(`${r.id} (${r.priority}) depends on lower-priority ${d} (${t.priority})`);
    }
  }
  // Cycle check (DFS, colours) over every row.
  const colour = new Map();
  const visit = (id, path) => {
    colour.set(id, 1);
    for (const d of byId.get(id)?.deps ?? []) {
      if (!byId.has(d)) continue;
      if (colour.get(d) === 1) errs.push(`cycle: ${[...path, id, d].join(' → ')}`);
      else if (!colour.get(d)) visit(d, [...path, id]);
    }
    colour.set(id, 2);
  };
  for (const id of byId.keys()) if (!colour.get(id)) visit(id, []);
  return errs;
}

// §16.9 完成 and 只報告 rows agree with docs/CHECKPOINTS.md (supervisor on
// rev 350): a 完成 row must be ✅ there and a 只報告 row must be 只報告. The
// other direction is not checked: a ✅ id can carry new P0/P1 work (C63, C64).
function statuses(checkpointsText) {
  const status = new Map();
  for (const l of checkpointsText.split('\n')) {
    const m = /^\| (C\d{2,3}) \|/.exec(l);
    if (!m) continue;
    const c = l.split('|').slice(1, -1).map((x) => x.trim());
    if (!status.has(m[1])) status.set(m[1], c[2] ?? '');
  }
  return status;
}

export function checkStatus(specText, checkpointsText) {
  const status = statuses(checkpointsText);
  const errs = [];
  for (const r of scheduleRows(specText)) {
    const s = status.get(r.id);
    if (r.priority === '完成' && !s?.startsWith('✅')) errs.push(`${r.id}: §16.9 says 完成 but CHECKPOINTS.md says 「${s ?? 'missing'}」`);
    if (r.priority === '只報告' && !s?.startsWith('只報告')) errs.push(`${r.id}: §16.9 says 只報告 but CHECKPOINTS.md says 「${s ?? 'missing'}」`);
  }
  return errs;
}

// Ticks go in the order of the dependencies (spec §13 item 5; reviews 2027-01-02-a,
// section 3, and -b, section 4): everything in the 依賴 column of a ticked id is ticked
// too. The column of a 併入 row names its owner instead. The only way past it is a line
// here, with the review that confirmed it; nothing written in the specification counts.
// A line goes as soon as it is no longer needed.
export const TICKED_BEFORE = [
  { id: 'C112', before: 'C105', review: 'docs/reviews/test-review-2027-01-02-b-c63-c64.md' },
];

function readReview(path) {
  const file = fileURLToPath(new URL(`../${path}`, import.meta.url));
  return existsSync(file) ? readFileSync(file, 'utf8') : undefined;
}

function exceptionErrors({ id, before, review }, text) {
  if (!review.startsWith('docs/reviews/') || text === undefined) return [`exception ${id} before ${before}: no review ${review}`];
  return [id, before].filter((x) => !new RegExp(`${x}(?!\\d)`).test(text)).map((x) => `exception ${id} before ${before}: ${review} does not name ${x}`);
}

export function checkTicks(specText, checkpointsText, exceptions = TICKED_BEFORE, read = readReview) {
  const status = statuses(checkpointsText);
  const ticked = (id) => status.get(id)?.startsWith('✅') ?? false;
  const early = scheduleRows(specText)
    .filter((r) => r.priority !== '併入' && ticked(r.id))
    .flatMap((r) => r.deps.filter((d) => !ticked(d)).map((before) => ({ id: r.id, before })));
  const same = (a) => (b) => a.id === b.id && a.before === b.before;
  return [
    ...early.filter((e) => !exceptions.some(same(e))).map((e) => `${e.id} is ticked but depends on ${e.before}, which is 「${status.get(e.before) ?? 'missing'}」`),
    ...exceptions.filter((x) => !early.some(same(x))).map((x) => `exception ${x.id} before ${x.before} is not needed; take it out`),
    ...exceptions.flatMap((x) => exceptionErrors(x, read(x.review))),
  ];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const file = process.argv[2] ?? 'docs/SPEC.md';
  const hits = lintSpec(readFileSync(file, 'utf8'));
  for (const h of hits) console.log(`${file}:${h.line}: ${h.rule} ${h.why}: 「${h.match}」`);
  const graph = checkSchedule(readFileSync(file, 'utf8'));
  const cpFile = process.argv[3] ?? 'docs/CHECKPOINTS.md';
  if (existsSync(cpFile)) {
    const both = [readFileSync(file, 'utf8'), readFileSync(cpFile, 'utf8')];
    graph.push(...checkStatus(...both), ...checkTicks(...both));
  }
  for (const e of graph) console.log(`${file}: schedule: ${e}`);
  console.log(`${hits.length + graph.length} hit(s)`);
  process.exit(hits.length + graph.length ? 1 : 0);
}
