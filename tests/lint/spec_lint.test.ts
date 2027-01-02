// Spec lint (spec §16.5): docs/SPEC.md carries no stale wording, names its
// rev, and every lint rule still catches the wording it was written for.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
// @ts-expect-error -- plain .mjs tool without type declarations
import { RULES, checkSchedule, checkTicks, lintSpec } from '../../tools/spec_lint.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const spec = readFileSync(root + 'docs/SPEC.md', 'utf8');
const checkpoints = readFileSync(root + 'docs/CHECKPOINTS.md', 'utf8');

describe('spec lint', () => {
  it('docs/SPEC.md has no stale wording', () => {
    expect(lintSpec(spec)).toEqual([]);
  });

  it('docs/SPEC.md names the exported rev', () => {
    expect(spec).toMatch(/<!-- spec-rev: \d+ -->/);
  });

  // One known-bad line per rule (taken from past review findings).
  const bad: [string, string][] = [
    ['R1', '| C25 | 推力與 2,452 kN 差 ±3%（校正檢查） |'],
    ['R2', '有來源者附網址，無來源者標 design'],
    ['R3', 'V3 只有 Flight 15 一次官方時間軸'],
    ['R4', '海平面推力 230 tf 差 ±3%'],
    ['R5', '助推器捕捉只有 Block 2 的實例（Flight 7）'],
    ['R6', '再入 T+47:43、翻轉 T+1:06:00 差 ±3%'],
    ['R7', 'SECO、遠地點 192 km、傾角 26.5° 差 ±3%'],
    ['R8', '進入介面狀態從 Flight 11／15 官方直播疊字抄錄'],
    ['R9', '近似外形 + 跨方法比對；誤差由時間軸校正吸收'],
    ['R10', '未公開參數只用 Flight 7 校準；Flight 11 是留出驗證資料'],
    ['R11', 'MECO→熱分離間隔與飛行一致'],
    ['R12', '加入有文件說明的自訂修正係數'],
    ['R13', '頭錐上的吊點；Ship 尚無捕捉實例'],
  ];
  it.each(bad)('%s catches its stale wording', (id, line) => {
    expect(lintSpec(`### 13.3 x\n${line}\n`).map((h: { rule: string }) => h.rule)).toContain(id);
  });

  it('every rule has a counter-example', () => {
    expect(RULES.map((r: { id: string }) => r.id).sort()).toEqual(bad.map(([id]) => id).sort());
  });

  it('honours the inline exemption and the §16.5 list', () => {
    expect(lintSpec('### 14.1 x\nFlight 12 只有計畫值（已失效，見 §16.6）\n')).toEqual([]);
    // only §14/§15, and only the clause ending in the marker (spec check #9 minor fix)
    expect(lintSpec('### 13.3 x\nFlight 12 只有計畫值（已失效，見 §16.6）\n').map((h: { rule: string }) => h.rule)).toEqual(['R3']);
    expect(lintSpec('### 15.3 x\n舊句（已失效，見 §16.6）。助推器捕捉只有一次\n').map((h: { rule: string }) => h.rule)).toEqual(['R5']);
    expect(lintSpec('### 16.5 x\n- 「助推器捕捉只有」\n')).toEqual([]);
    expect(lintSpec('### 16.6 x\n| A1 | 用 Flight 7 校準 |\n')).toEqual([]);
  });
});

describe('§16.9 schedule graph (ruling 22; supervisor on rev 347)', () => {
  const sched = (rows: string) =>
    `### 16.9 x\n\n| 編號 | 優先 | 內容 | 依賴 |\n| --- | --- | --- | --- |\n${rows}\n### 17 y\n`;
  const ok = '| C01 | 完成 | a | 無 |\n| C02 | P0 | b | C01 |\n| C03 | P1 | c | C02 |\n| C04 | 併入 | d | C03 |';

  it('docs/SPEC.md: every id has one row, no cycle, no priority inversion', () => {
    expect(checkSchedule(spec)).toEqual([]);
  });

  it('accepts a valid graph', () => {
    expect(checkSchedule(sched(ok), 4)).toEqual([]);
  });

  it('catches a missing id, a duplicate, a cycle, an inversion and a merged dependency', () => {
    expect(checkSchedule(sched(ok), 5).join()).toMatch(/C05: no §16.9 row/);
    expect(checkSchedule(sched(ok + '\n| C03 | P1 | x | 無 |'), 4).join()).toMatch(/C03 listed twice/);
    const cyc = '| C01 | P1 | a | C02 |\n| C02 | P1 | b | C01 |';
    expect(checkSchedule(sched(cyc), 2).join()).toMatch(/cycle/);
    const inv = '| C01 | P0 | a | C02 |\n| C02 | P1 | b | 無 |';
    expect(checkSchedule(sched(inv), 2).join()).toMatch(/lower-priority C02/);
    const merged = '| C01 | 併入 | a | C02 |\n| C02 | P1 | b | 無 |\n| C03 | P1 | c | C01 |';
    expect(checkSchedule(sched(merged), 3).join()).toMatch(/merged C01/);
    expect(checkSchedule(sched('| C01 | P3 | a | 無 |'), 1).join()).toMatch(/priority/);
  });

  it('whatever a ticked id depends on is ticked', () => {
    expect(checkpoints).toMatch(/^\| C01 \|[^|]*\| ✅/m);
    expect(checkTicks(spec, checkpoints)).toEqual([]);
  });

  const marks = (...m: string[]) => m.map((x, i) => `| C0${i + 1} | x | ${x} | t | n |`).join('\n');

  it('catches a tick before the one it depends on', () => {
    const check = (rows: string, m: string) => checkTicks(sched(rows), m, []);
    expect(check(ok, marks('✅ 2026-12-05', '✅（含類比數據）', '進行中'))).toEqual([]);
    expect(check(ok, marks('✅', '進行中', '✅'))).toEqual(['C03 is ticked but depends on C02, which is 「進行中」']);
    expect(check(ok, marks('只報告', '✅')).join()).toMatch(/C02 .* C01, which is 「只報告」/);
    expect(check('| C01 | P1 | a | C02 |', marks('✅')).join()).toMatch(/「missing」/);
  });

  it('catches the tick that was taken back in review 2027-01-02-a, whatever the specification says', () => {
    const early = checkpoints.replace(/^(\| C122 \|[^|]*\|)[^|]*/m, '$1 ✅ ');
    const open = early.replace(/^(\| C64 \|[^|]*\|)[^|]*/m, '$1 進行中 ');
    const says = spec.replace(/^\| C64 \| M1 \| P1 \| /m, '$&不擋 C122；');
    expect(says).not.toBe(spec);
    for (const text of [spec, says]) expect(checkTicks(text, open).join()).toMatch(/C122 is ticked but depends on C64/);
  });

  it('an exception needs a review that names both ids, and goes when it is not needed', () => {
    const [rows, m] = [sched('| C01 | P1 | a | 無 |\n| C02 | P1 | b | C01 |\n| C03 | P1 | c | C01 |'), marks('進行中', '✅', '進行中')];
    const review = 'docs/reviews/x.md';
    const check = (x: object, text: string | undefined, status = m) => checkTicks(rows, status, [{ id: 'C02', before: 'C01', review, ...x }], () => text);
    expect(check({}, 'C01 與 C02')).toEqual([]);
    expect(check({}, undefined).join()).toMatch(/no review/);
    expect(check({ review: 'docs/findings/x.md' }, 'C01 C02').join()).toMatch(/no review/);
    expect(check({}, 'C02 與 C011').join()).toMatch(/does not name C01/);
    expect(check({}, 'C01 C02', marks('✅', '✅', '✅'))).toEqual(['exception C02 before C01 is not needed; take it out']);
    expect(check({}, 'C01 C02', marks('進行中', '✅', '✅'))).toEqual(['C03 is ticked but depends on C01, which is 「進行中」']);
    // The one exception there was, C112 before C105, with C105 open again as it was then.
    const open = checkpoints.replace(/^(\| C105 \|[^|]*\|)[^|]*/m, '$1 進行中 ');
    const was = { id: 'C112', before: 'C105', review: 'docs/reviews/test-review-2027-01-02-b-c63-c64.md' };
    expect(checkTicks(spec, open).join()).toMatch(/C112 is ticked but depends on C105/);
    expect(checkTicks(spec, open, [was])).toEqual([]);
    expect(checkTicks(spec, open, [{ ...was, review: 'docs/reviews/none.md' }]).join()).toMatch(/no review/);
    expect(checkTicks(spec, checkpoints, [was])).toEqual(['exception C112 before C105 is not needed; take it out']);
  });
});
