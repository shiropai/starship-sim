// C111 part 9: joining the shares of the calculation, and the workflow that
// runs it (ruling 103).
//
// Pass (fixed before the first run): the joined rows are the same bytes for one
// share and for four, whatever the order of the files, read from texts or from files; a share that is missing,
// repeated, cut off, changed, or from another commit, compiler, input or plan
// stops the joining; every named input exists; the workflow starts only by hand, reads
// only, uses no secret, checks out the full commit id it was given, and joins
// only when every share worked. Stage 2 waits for every check of stage 1 and for the line
// of the release; a flight that has to pass and did not ends the run (ruling 157). The summary counts made-up rows as they were put in.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error plain JavaScript tool
import { FLAG, INPUTS, joinDirectory, joinShares, seal, sha256 } from '../../tools/c111_shards.mjs';
// @ts-expect-error plain JavaScript tool
import { releaseOf } from '../../tools/c111_release.mjs';
// @ts-expect-error plain JavaScript tool
import { approvals } from '../../tools/guard/lib.mjs';
// @ts-expect-error plain JavaScript tool
import { CHECKED_FLIGHTS, ofDraws, ofGains, ofRows } from '../../tools/c111_verdict.mjs';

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

  it('joins files piece by piece to the same bytes, and writes nothing when one is missing', () => {
    const folder = mkdtempSync(join(tmpdir(), 'c111-'));
    // rows longer than one piece that is read, so that a line goes over its end
    const long = (share: number) => raw(share, 4).replaceAll('"W1"', `"${'風'.repeat(200_000)}"`);
    const texts = Object.fromEntries([0, 1, 2, 3].map((i) => [`share-${i}.jsonl`, seal(long(i), origin)]));
    const put = (name: string, which: [string, string][]) => {
      mkdirSync(join(folder, name));
      for (const [n, text] of which) writeFileSync(join(folder, name, n), text);
      return join(folder, name);
    };
    joinDirectory(put('whole', Object.entries(texts)), join(folder, 'joined'));
    const wanted = joinShares(texts);
    expect(readFileSync(join(folder, 'joined/rows.jsonl'), 'utf8') === wanted.rows).toBe(true);
    expect(readFileSync(join(folder, 'joined/manifest.json'), 'utf8')).toBe(wanted.manifest);
    expect(JSON.parse(wanted.manifest).rows_sha256).toBe(sha256(wanted.rows));
    expect(() => joinDirectory(put('three', Object.entries(texts).slice(0, 3)), join(folder, 'none'))).toThrow('shares 0, 1, 2 of 4');
    expect(existsSync(join(folder, 'none'))).toBe(false);
    const turned = raw(1, 4).split('\n').filter(Boolean);
    const disordered = [turned[0], ...turned.slice(1).reverse()].map((l) => `${l}\n`).join('');
    expect(() => joinShares(sealed(4, { 1: seal(disordered, origin) }))).toThrow('out of order');
    rmSync(folder, { recursive: true });
  });

  it('joins more shares than there are base cases', () => {
    expect(joinShares(sealed(80)).rows).toBe(joinShares(sealed(1)).rows);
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

  it('goes on to stage 2 only after every check of stage 1 and the release', () => {
    const flow = parse(readFileSync('.github/workflows/c111.yml', 'utf8'));
    const order = ['gate', 'fly', 'join', 'check', 'draws', 'held', 'release', 'fly_two', 'join_two', 'checks_two'];
    expect(Object.keys(flow.jobs)).toEqual(order);
    order.slice(1).forEach((name, i) => expect(flow.jobs[name].needs, name).toEqual(order[i]));
    expect(flow.jobs.fly_two.strategy['max-parallel']).toBe(20);
    expect(flow.jobs.fly_two.strategy.matrix.share).toEqual(Array.from({ length: Number(flow.env.C111_SHARES_TWO) }, (_, i) => i));
    expect(flow.env.C111_SHARES_TWO).toBe(80);
    const steps = (name: string): any[] => flow.jobs[name].steps;
    for (const name of order.slice(1)) for (const s of steps(name)) expect([s.if, s['continue-on-error']]).toEqual([undefined, undefined]);
    // the verdicts again, then the line; what stage 2 needs is kept as long as a review may take
    expect(steps('release').slice(-5, -1).map((s) => s.run?.split(' ')[2])).toEqual(['rows', 'gains', 'draws', '"$C111_PLAN"']);
    for (const s of Object.values<any>(flow.jobs).flatMap((j) => j.steps ?? [])) {
      if (s.uses?.startsWith('actions/upload-artifact') && !s.with.name.includes('share')) expect(s.with['retention-days'], s.with.name).toBe(90);
    }
    // what was found is kept before the verdict can end the job
    for (const name of ['join', 'check', 'draws', 'join_two', 'checks_two']) {
      expect(steps(name).at(-1).run, name).toContain('node tools/c111_verdict.mjs');
      expect(steps(name).at(-2).uses, name).toMatch(/^actions\/upload-artifact@/);
    }
  });

  it('uses one compiler and one system for every step and for the margins', () => {
    const version = (text: string) => Object.values<any>(parse(text).jobs).filter((j) => j.steps).flatMap((j) => [['system', j['runs-on']], ...j.steps.filter((s: any) => s.uses?.startsWith('dtolnay/')).map((s: any) => ['compiler', s.with?.toolchain])]);
    const all = ['c111', 'c111_margins'].flatMap((f) => version(readFileSync(`.github/workflows/${f}.yml`, 'utf8')));
    expect(new Set(all.map((v) => v.join(' ')))).toEqual(new Set(['system ubuntu-24.04', 'compiler 1.101.0']));
  });
});

describe('C111 release of stage 2', () => {
  it('needs the line with exactly this commit', () => {
    const all = { 第二階段放行: [{ sha: 'b'.repeat(40) }, { sha: COMMIT }], 假箭身第二階段放行: [{ sha: COMMIT }] };
    const ask = (plan: string, approved: Record<string, { sha: string }[]>, commit = COMMIT) => releaseOf(plan, commit, (word: string) => approved[word] ?? []);
    expect(ask('formal', all)).toBe(`第二階段放行：${COMMIT}\n`);
    expect(ask('made-up', all)).toBe(`假箭身第二階段放行：${COMMIT}\n`);
    expect(ask('formal', {})).toBeNull();
    expect(ask('formal', { 第二階段放行: [{ sha: 'b'.repeat(40) }] })).toBeNull();
    // neither takes the line of the other
    expect(ask('formal', { 假箭身第二階段放行: [{ sha: COMMIT }] })).toBeNull();
    expect(ask('made-up', { 第二階段放行: [{ sha: COMMIT }] })).toBeNull();
    expect(() => ask('formal', all, 'main')).toThrow('full commit id');
    expect(() => ask('other', all)).toThrow('unknown plan');
  });

  it('finds the lines of a review, each only for its own words', () => {
    const folder = mkdtempSync(join(tmpdir(), 'c111-'));
    const git = (...args: string[]) => spawnSync('git', args, { cwd: folder, encoding: 'utf8' });
    git('init', '-q');
    mkdirSync(join(folder, 'docs/reviews'), { recursive: true });
    writeFileSync(join(folder, 'docs/reviews/r.md'), `# r\n假箭身第二階段放行：${COMMIT}\nnot yet: 第二階段放行：${COMMIT}\n`);
    git('add', '.');
    git('-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'r');
    git('update-ref', 'refs/remotes/origin/claude/review', 'HEAD');
    const ask = (plan: string) => releaseOf(plan, COMMIT, (word: string) => approvals(folder, 'HEAD', word));
    expect([ask('formal'), ask('made-up')]).toEqual([null, `假箭身第二階段放行：${COMMIT}\n`]);
    rmSync(folder, { recursive: true });
  });
});

describe('C111 verdict between the steps', () => {
  const row = (more: object = {}, wind = 'W1') => ({ base: 0, wind, result: { verdict: 'Passed', roll_at_rate_limit_s: 0, alpha_above_1_kpa_deg_mach: { below_mach_0_4: [19.9, 0.3], from_mach_0_4: [10, 0.5] }, ...more } });
  const rows = (stage: number, plan: string, ...all: object[]) => ofRows([{ plan, stage, commit: COMMIT }, { base: 0, chosen: [] }, ...all].map((r) => JSON.stringify(r)));
  const fails = { verdict: 'NoOrbit' };
  const steep = [{ below_mach_0_4: [19.91, 0.3], from_mach_0_4: [1, 0.5] }, { below_mach_0_4: null, from_mach_0_4: [10.1, 0.5] }].map((a) => ({ alpha_above_1_kpa_deg_mach: a }));

  it('goes on only when every flight passed inside the angles that were looked at', () => {
    expect(rows(1, 'formal', row(), row())).toMatchObject({ flights: 2, judged: true, stop: [] });
    expect(rows(1, 'formal', row(), row(fails)).stop).toEqual(['1 flights did not pass']);
    expect(rows(2, 'formal', row(fails)).stop).toEqual(['1 flights did not pass']);
    for (const s of steep) expect(rows(1, 'formal', row(s)).stop).toHaveLength(1);
    expect(rows(2, 'formal', row(steep[0]))).toMatchObject({ too_steep: { count: 1 }, owed: ['linear margins at the angles of too_steep'], stop: [] });
    expect(rows(2, 'formal', row()).owed).toEqual([]);
    expect(rows(1, 'made-up', row(fails))).toMatchObject({ judged: false, not_passed: { count: 1 }, stop: [] });
    expect(() => rows(1, 'formal')).toThrow('no flights');
    expect(() => rows(1, 'formal', row({ roll_at_rate_limit_s: undefined }))).toThrow('ruling 156');
  });

  it('refuses a flight without its angles, and takes null for a side it never was on', () => {
    const angles = (alpha: unknown) => () => rows(1, 'formal', row({ alpha_above_1_kpa_deg_mach: alpha }));
    expect(angles(undefined)).toThrow('no angle of attack below_mach_0_4');
    expect(angles(null)).toThrow('no angle of attack below_mach_0_4');
    expect(angles({ below_mach_0_4: [1, 0.3] })).toThrow('no angle of attack from_mach_0_4');
    expect(angles({ from_mach_0_4: [1, 0.5] })).toThrow('no angle of attack below_mach_0_4');
    for (const bad of [[NaN, 0.5], [1, NaN], ['11', 0.5], [1], 1]) {
      expect(angles({ below_mach_0_4: null, from_mach_0_4: bad }), JSON.stringify(bad)).toThrow('no angle of attack from_mach_0_4');
    }
    expect(angles({ below_mach_0_4: null, from_mach_0_4: null })().stop).toEqual([]);
    expect(() => rows(1, 'formal', row(), { base: 3, wind: 'W1' })).toThrow('neither a flight nor a choice');
  });

  it('lists a roll that stays at the rate limit, apart without wind', () => {
    const long = { roll_at_rate_limit_s: 0.6 };
    expect(rows(1, 'formal', row(long, 'W0'), row(long), row({ roll_at_rate_limit_s: 0.5 }))).toMatchObject({ long_roll_without_wind: { count: 1 }, long_roll_in_wind: { count: 1 }, stop: [] });
  });

  it('stops for a flight of the check that has to pass, and for a void choice', () => {
    const flight = (must_pass: boolean, passed: boolean) => ({ way: 'w', cell: 'c', must_pass, again: { passed, factor: 1, flight: { base: 1 } } });
    const all = Array.from({ length: CHECKED_FLIGHTS }, () => flight(true, true));
    expect(ofGains('formal', all).stop).toEqual([]);
    expect(ofGains('formal', [flight(false, false), ...all.slice(1)])).toMatchObject({ listed_only_not_passed: 1, stop: [] });
    expect(ofGains('formal', [flight(true, false), ...all.slice(1)]).stop).toEqual(['1 flights that have to pass did not']);
    expect(ofGains('formal', all.slice(1)).stop).toHaveLength(1);
    expect(ofGains('made-up', [])).toMatchObject({ judged: false, stop: [] });
    const report = (gone: object[], checks = 'formal') => ({ head: { checks, jobs: 1 }, void: gone, worse_by: [], finer: [{ base: 1, how: 'Steps', changes: [0.02], send_first: true }, { send_first: false }] });
    expect(ofDraws(report([]))).toMatchObject({ send_first: [{ base: 1, how: 'Steps' }], stop: [] });
    expect(ofDraws(report([{ base: 1 }])).stop).toHaveLength(1);
    expect(ofDraws(report([{ base: 1 }], 'made-up')).stop).toEqual([]);
  });
});

describe('C111 summary of the rows', () => {
  it('counts made-up rows as they were put in, and refuses rows of another manifest', () => {
    const r = spawnSync('python3', ['-I', 'tools/c111_stage1_summary.py', '--check'], { encoding: 'utf8' });
    expect(`${r.stdout}${r.stderr}`).toBe('ok\n');
  });
});
