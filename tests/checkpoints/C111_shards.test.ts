// C111 part 9: joining the shares of the calculation, and the workflow that
// runs it (ruling 103).
//
// Pass (fixed before the first run): the joined rows are the same bytes for one
// share and for four, whatever the order of the files; a share that is missing,
// repeated, cut off, changed, or from another commit, compiler, input or plan
// stops the joining; every named input exists; the workflow starts only by hand, reads
// only, uses no secret, checks out the full commit id it was given, and joins
// only when every share worked. The summary counts made-up rows as they were put in.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error plain JavaScript tool
import { FLAG, INPUTS, joinShares, seal } from '../../tools/c111_shards.mjs';

const COMMIT = 'a'.repeat(40);
const COUNT = 10;
const origin = { commit: COMMIT, rustc: 'rustc 1', data_tree: 'b'.repeat(40), inputs: { x: '1' } };
const raw = (share: number, shares: number, count = COUNT, plan = 'made-up') => {
  const bases = Array.from({ length: count }, (_, i) => i).filter((i) => i % shares === share);
  const rows = bases.flatMap((base) => [{ base, wind: 'W0' }, { base, wind: 'W1' }]);
  return [{ plan, count, share, shares }, ...rows].map((r) => `${JSON.stringify(r)}\n`).join('');
};
const sealed = (shares: number, change: Record<number, string> = {}) =>
  Object.fromEntries(Array.from({ length: shares }, (_, i) => [`share-${i}.jsonl`, change[i] ?? seal(raw(i, shares), origin)]));

describe('C111 shares', () => {
  it('gives the same bytes for one share and for four', () => {
    const [one, four] = [joinShares(sealed(1)), joinShares(sealed(4))];
    const turned = joinShares(Object.fromEntries(Object.entries(sealed(4)).reverse()));
    expect(four.rows).toBe(one.rows);
    expect(turned.rows).toBe(one.rows);
    const head = JSON.parse(one.rows.split('\n')[0]);
    expect(head).toEqual({ flag: FLAG, ...origin, plan: 'made-up', count: COUNT });
    expect(JSON.parse(four.manifest)).toMatchObject({ flag: FLAG, commit: COMMIT, inputs: origin.inputs, shares: 4 });
  });

  it('refuses an incomplete or mixed batch', () => {
    const all = sealed(4);
    const { 'share-2.jsonl': _, ...three } = all;
    expect(() => joinShares(three)).toThrow('shares 0, 1, 3 of 4');
    expect(() => joinShares({ ...all, 'again.jsonl': all['share-1.jsonl'] })).toThrow('of 4');
    expect(() => joinShares({})).toThrow('no shares');
    const cut = all['share-1.jsonl'].split('\n').slice(0, -2).join('\n');
    expect(() => joinShares(sealed(4, { 1: `${cut}\n` }))).toThrow('cut off');
    expect(() => joinShares(sealed(4, { 1: all['share-1.jsonl'].replace('W0', 'W9') }))).toThrow('changed');
    for (const other of [{ ...origin, commit: 'c'.repeat(40) }, { ...origin, inputs: { x: '2' } }, { ...origin, rustc: 'rustc 2' }]) {
      expect(() => joinShares(sealed(4, { 1: seal(raw(1, 4), other) }))).toThrow('another commit');
    }
    expect(() => joinShares(sealed(4, { 1: seal(raw(1, 4, COUNT, 'formal'), origin) }))).toThrow('another commit');
    const lacking = raw(1, 4).split('\n').filter((l) => !l.includes('"base":5')).join('\n');
    expect(() => joinShares(sealed(4, { 1: seal(lacking, origin) }))).toThrow('1 base cases are missing, first 5');
    const foreign = raw(1, 4).replaceAll('"base":5', '"base":6');
    expect(() => joinShares(sealed(4, { 1: seal(foreign, origin) }))).toThrow('does not belong');
    expect(() => seal(raw(0, 1), { ...origin, commit: 'main' })).toThrow('full commit id');
  });

  it('names inputs that exist', () => {
    expect(INPUTS.filter((p: string) => !existsSync(p))).toEqual([]);
  });

  it('has a workflow that only a person starts and that can only read', () => {
    const text = readFileSync('.github/workflows/c111.yml', 'utf8');
    const flow = parse(text);
    expect(Object.keys(flow.on)).toEqual(['workflow_dispatch']);
    expect(flow.permissions).toEqual({ contents: 'read', actions: 'read' });
    expect(text).not.toMatch(/secrets\.|github\.token|GITHUB_TOKEN/);
    const { gate, ...rest } = flow.jobs;
    expect(gate).toEqual({ uses: './.github/workflows/formal_run_gate.yml', with: { commit: '${{ github.sha }}' } });
    expect(rest.fly.needs).toEqual('gate');
    for (const job of Object.values<any>(rest)) {
      expect(job.permissions).toBeUndefined();
      const checkout = job.steps.find((s: any) => s.uses?.startsWith('actions/checkout'));
      expect(checkout.with).toMatchObject({ ref: '${{ github.sha }}', 'persist-credentials': false });
      // inputs reach the shell as variables, never inside the script
      for (const step of job.steps) expect(step.run ?? '').not.toContain('${{');
    }
    expect(flow.jobs.join.needs).toEqual('fly');
    expect(flow.jobs.join.if).toBeUndefined();
    expect(flow.jobs.fly.strategy.matrix.share).toEqual(Array.from({ length: Number(flow.env.C111_SHARES) }, (_, i) => i));
  });
});

describe('C111 summary of the rows', () => {
  it('counts made-up rows as they were put in, and refuses rows of another manifest', () => {
    const r = spawnSync('python3', ['-I', 'tools/c111_stage1_summary.py', '--check'], { encoding: 'utf8' });
    expect(`${r.stdout}${r.stderr}`).toBe('ok\n');
  });
});
