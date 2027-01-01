// Batches 5 and 6 of C136 (ruling 149, section 5).
//
// Pass: the tool that joins the shares expects as many flights as the lists of the flight
// program have, by the counts its own test holds them to; the workflow flies both batches
// of one commit, keeps them apart and joins only when every share worked; the made-up
// flights of the tools that join and judge come out as they should.
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = new URL('../../', import.meta.url).pathname;
const text = (path: string) => readFileSync(root + path, 'utf8');

/** A sum of products of whole numbers and brackets, as the test of the flight program writes it. */
function worth(sum: string): number {
  if (!/^[\d_+*() ]+$/.test(sum)) throw new Error(`not a sum: ${sum}`);
  const plain = sum.replaceAll('_', '');
  const inner = /\(([^()]*)\)/.exec(plain);
  if (inner) return worth(plain.replace(inner[0], String(worth(inner[1]))));
  return plain.split('+').reduce((all, part) => all + part.split('*').reduce((p, n) => p * Number(n), 1), 0);
}

/** Flights of batches 5 and 6: in the test of the flight program, and in the tool. */
function counts(rust: string, python: string): { flown: number[]; joined: number[] } {
  const lists = /assert_eq!\(\[judged\.len\(\), reported\.len\(\)\], \[([^,\]]+), ([^,\]]+)\]\);/.exec(rust);
  const sizes = /^BATCHES = \{.*\b5: (\d+), 6: (\d+)\}/m.exec(python);
  if (!lists || !sizes) throw new Error('the counts are not where they were');
  return { flown: [worth(lists[1]), worth(lists[2])], joined: [Number(sizes[1]), Number(sizes[2])] };
}

describe('C136 batches 5 and 6', () => {
  const [rust, python] = [text('tests/checkpoints/C136_closed_loop.rs'), text('tools/c136_shards.py')];

  it('the tool that joins expects what the program flies', () => {
    const { flown, joined } = counts(rust, python);
    expect(flown).toEqual([1160, 1589]);
    expect(joined).toEqual(flown);
  });

  it('counterexamples: a list or a count that changed alone is seen', () => {
    const longer = counts(rust.replace('328 + 81', '328 + 82'), python);
    const older = counts(rust, python.replace('5: 1160', '5: 683'));
    for (const c of [longer, older]) expect(c.joined).not.toEqual(c.flown);
    expect(() => counts(rust.replace('judged.len(), reported.len()', 'judged.len()'), python)).toThrow();
  });

  it('the workflow flies both of one commit and keeps them apart', () => {
    const { jobs, env } = parse(text('.github/workflows/c136_fly.yml'));
    const shares = Array.from({ length: env.C136_SHARES }, (_, i) => i);
    expect(env).toMatchObject({ C136_COMMIT: '${{ github.sha }}', C136_EVERY: 1 });
    expect(jobs.fly.strategy.matrix).toEqual({ batch: [5, 6], share: shares });
    expect(jobs.split.strategy.matrix).toEqual({ batch: [5, 6] });
    for (const j of [jobs.fly, jobs.split]) expect(j.env.C136_BATCH).toBe('${{ matrix.batch }}');
    expect(jobs.join.needs).toEqual(['split', 'fly']);
    expect(jobs.join.if).toBeUndefined();
    const names = jobs.fly.steps.flatMap((s: { with?: { name?: string } }) => s.with?.name ?? []);
    expect(names).toEqual(['c136-${{ matrix.batch }}-share-${{ matrix.share }}', 'c136-${{ matrix.batch }}-incomplete-${{ matrix.share }}']);
    const patterns = jobs.join.steps.flatMap((s: { with?: { pattern?: string } }) => s.with?.pattern ?? []);
    expect(patterns).toEqual(['c136-5-share-*', 'c136-6-share-*']);
  });

  it('the flights after the repair are batch 5 and number 192, and are flown apart', () => {
    const size = Number(/^BATCH, FLIGHTS = 7, (\d+)$/m.exec(text('tools/c136_repair_compare.py'))?.[1]);
    expect(size).toBe(counts(rust, python).flown[0] + 1);
    const { on, jobs, env } = parse(text('.github/workflows/c136_repair.yml'));
    expect(on).toEqual({ push: { branches: ['c136-repair'] } });
    expect(env).toMatchObject({ C136_COMMIT: '${{ github.sha }}', C136_BATCH: 7, C136_EVERY: 1 });
    expect(jobs.fly.strategy.matrix.share).toEqual(Array.from({ length: env.C136_SHARES }, (_, i) => i));
    expect(jobs.join.needs).toBe('fly');
    expect(jobs.join.if).toBeUndefined();
  });

  it('the flights that must stay the same are as many in the program, the tool and the workflow', () => {
    const size = Number(/^BATCH, FLIGHTS = 8, (\d+)$/m.exec(text('tools/c136_same_flights.py'))?.[1]);
    const flown = /let all = entry_closed_same::flights\(world\(\)\);\s*assert_eq!\(all\.len\(\), (\d+)\);/.exec(rust)?.[1];
    expect(Number(flown)).toBe(size);
    const { on, jobs, env } = parse(text('.github/workflows/c136_same.yml'));
    expect(on).toEqual({ push: { branches: ['c136-same'] } });
    expect(env).toMatchObject({ C136_COMMIT: '${{ github.sha }}', C136_BATCH: 8, C136_EVERY: 1 });
    expect(jobs.fly.strategy.matrix.share).toEqual(Array.from({ length: env.C136_SHARES }, (_, i) => i));
    expect(jobs.join.needs).toBe('fly');
    expect(jobs.join.if).toBeUndefined();
  });

  it('the tools judge and join made-up flights as they should', () => {
    for (const tool of ['c136_new_verdicts.py', 'c136_shards.py', 'c136_repair_compare.py', 'c136_rescore.py', 'c136_same_flights.py']) {
      const r = spawnSync('python3', [`tools/${tool}`, '--check'], { cwd: root, encoding: 'utf8' });
      expect(`${r.stdout}${r.stderr}`, tool).toBe('ok\n');
    }
  });

  it('scored again, batch 5 has the numbers of ruling 155, and by the old score those it had', () => {
    const file = 'data/reports/c136_batch_5_reach.json';
    const r = spawnSync('python3', ['tools/c136_rescore.py', 'counts', file], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 26 });
    expect(r.stderr).toBe('');
    const found = JSON.parse(r.stdout)[file].batch_5;
    type Side = { old: number; new: number };
    const line = (g: { flights: number; reachable: Side; missed: Side }) => [g.flights, g.reachable.old, g.reachable.new, g.missed.old, g.missed.new];
    const judged = found['belly_62.5_deg'];
    expect(line(judged.table)).toEqual([163, 120, 130, 3, 3]);
    expect(line(judged.opposite)).toEqual([265, 190, 209, 2, 2]);
    expect(line(judged.changing)).toEqual([198, 147, 162, 16, 19]);
    expect(line(judged.all)).toEqual([626, 457, 501, 21, 24]);
    expect(judged.all.missed_only_by_the_new_score.map((x: [string, number]) => x[1])).toEqual([4649, 4748, 4789]);
    expect(judged.all.labels.within_reach_flown.old.border - judged.all.labels.within_reach_flown.new.border).toBe(44);
    expect(judged.all.with_and_without_attitude_errors_apart).toEqual([]);
    expect(line(found.table_without_the_flown_before)).toEqual([148, 108, 118, 3, 3]);
    expect(line(found.belly_90_deg_not_judged)).toEqual([215, 155, 165, 103, 109]);
    expect(Object.values(found.belly_90_deg_not_judged.errors).flat()).toHaveLength(3);
    expect(Object.values(found.half_step_moved)).toEqual([13, 8, 7, 1]);
    const far = found.distances_of_the_reachable_m;
    expect([far.median, far.nine_of_ten_within, far.largest].map(Math.round)).toEqual([31, 208, 2469]);
  });
});
