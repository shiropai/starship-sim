// C82 / spec §16.1 rule 9 — model adjustments are recorded and flagged.
// Pass: every entry of data/reports/model_adjustments.json states the gap, the
// change, the physical reason with sources, conservation, that no hold-out data
// was used, a decision record that exists, and the affected checkpoints; every
// affected checkpoint that is ticked carries 「✅（含模型調整）」.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../', import.meta.url));
const rep = JSON.parse(readFileSync(`${root}data/reports/model_adjustments.json`, 'utf8'));
const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
const status = new Map<string, string>();
for (const l of log.split('\n')) if (/^\| C\d\d \|/.test(l) && !status.has(l.split('|')[1].trim())) status.set(l.split('|')[1].trim(), l.split('|')[3].trim());

it('C82 every model adjustment is documented and its ticks are labelled', () => {
  expect(rep.adjustments.length).toBeGreaterThan(0);
  for (const a of rep.adjustments) {
    for (const f of ['id', 'date', 'decision', 'trigger_checkpoint', 'gap', 'change', 'physical_reason', 'conservation']) expect(String(a[f] ?? '').length, `${a.id}.${f}`).toBeGreaterThan(2);
    expect(a.sources.length).toBeGreaterThan(0);
    expect(a.holdout_data_used).toBe(false);
    expect(existsSync(`${root}${a.decision}`), a.decision).toBe(true);
    for (const c of a.affected_checkpoints) {
      const st = status.get(c) ?? '';
      if (st.startsWith('✅')) expect(st, `${c} uses ${a.id}`).toContain('含模型調整');
    }
  }
});
