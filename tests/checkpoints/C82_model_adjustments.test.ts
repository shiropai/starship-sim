// C82 / spec §16.1 rule 9 — model adjustments are recorded and flagged.
// Pass: every entry of data/reports/model_adjustments.json states the gap, the
// change, the physical reason with sources, conservation, that no hold-out data
// was used, a decision record that exists, and the affected checkpoints; every
// affected checkpoint is in docs/CHECKPOINTS.md, and each that is ticked carries
// 「✅（含模型調整）」. How the list was found: docs/findings/C82_model_adjustment_list.md.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../', import.meta.url));
const rep = JSON.parse(readFileSync(`${root}data/reports/model_adjustments.json`, 'utf8'));
const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');

/** Status of every checkpoint: the third column of its first row. */
function statuses(text: string): Map<string, string> {
  const found = new Map<string, string>();
  for (const line of text.split('\n')) {
    const [, id, , status] = line.split('|').map((cell) => cell.trim());
    if (/^C\d{2,3}$/.test(id ?? '') && !found.has(id)) found.set(id, status ?? '');
  }
  return found;
}

/** Affected checkpoints that the table does not have, or that are ticked without the label. */
function unlabelled(adjustments: { id: string; affected_checkpoints: string[] }[], text: string): string[] {
  const status = statuses(text);
  return adjustments.flatMap((a) => a.affected_checkpoints.flatMap((c) => {
    const st = status.get(c);
    if (st === undefined) return [`${a.id}: ${c} is not in the table`];
    return st.startsWith('✅') && !st.includes('含模型調整') ? [`${a.id}: ${c} has no label`] : [];
  }));
}

it('C82 every model adjustment is documented and its ticks are labelled', () => {
  expect(rep.adjustments.length).toBeGreaterThan(0);
  for (const a of rep.adjustments) {
    for (const f of ['id', 'date', 'decision', 'trigger_checkpoint', 'gap', 'change', 'physical_reason', 'conservation']) expect(String(a[f] ?? '').length, `${a.id}.${f}`).toBeGreaterThan(2);
    expect(a.sources.length).toBeGreaterThan(0);
    expect(a.holdout_data_used).toBe(false);
    expect(existsSync(`${root}${a.decision}`), a.decision).toBe(true);
    expect(a.affected_checkpoints.length, a.id).toBeGreaterThan(0);
  }
  expect(unlabelled(rep.adjustments, log)).toEqual([]);
});

it('C82 counterexamples: a number of three digits without its label, and one that is not there, are seen', () => {
  const bare = log.split('\n').map((l) => (l.startsWith('| C112 |') ? l.replace('（含模型調整）', '') : l)).join('\n');
  expect(bare).not.toBe(log);
  expect(unlabelled(rep.adjustments, bare)).toEqual(['MA-001: C112 has no label', 'MA-005: C112 has no label']);
  expect(unlabelled([{ id: 'MA-x', affected_checkpoints: ['C112', 'C999'] }], log)).toEqual(['MA-x: C999 is not in the table']);
  // not ticked: no label is asked for
  expect(unlabelled([{ id: 'MA-x', affected_checkpoints: ['C100'] }], '| C100 | x | 進行中 |')).toEqual([]);
});
