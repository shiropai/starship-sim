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
import { readFileSync } from 'node:fs';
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

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const file = process.argv[2] ?? 'docs/SPEC.md';
  const hits = lintSpec(readFileSync(file, 'utf8'));
  for (const h of hits) console.log(`${file}:${h.line}: ${h.rule} ${h.why}: 「${h.match}」`);
  console.log(`${hits.length} hit(s)`);
  process.exit(hits.length ? 1 : 0);
}
