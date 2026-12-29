// Formal calculations (docs/decisions/0010-automatic-checks.md, part 3): their
// workflows start with the gate, and new reports say what they come from.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const GATE = './.github/workflows/formal_run_gate.yml';
const CHECKS = ['ci.yml', 'guard.yml', 'formal_run_gate.yml']; // these compute no result

const SHA = '${{ github.sha }}';

interface Step { uses?: string; run?: string; with?: Record<string, unknown> }
interface Job { uses?: string; needs?: string | string[]; if?: unknown; 'continue-on-error'?: unknown; with?: Record<string, unknown>; steps?: Step[] }
/** A step that can bring in another commit than the one of the run. */
const otherCode = (s: Step): boolean => (/^actions\/checkout@/.test(s.uses ?? '') && ((s.with?.ref !== undefined && s.with.ref !== SHA) || s.with?.repository !== undefined))
  // results of another run can come from another commit
  || (/download-artifact/.test(s.uses ?? '') && (!/^actions\/download-artifact@/.test(s.uses ?? '') || ['run-id', 'repository', 'github-token'].some((k) => s.with?.[k] !== undefined)))
  || /\bgh\s+run\s+download\b|\bactions\/(artifacts|runs)\b/.test(s.run ?? '')
  || /^\.{1,2}\//.test(s.uses ?? '') // a local action can check out what it likes
  || /\bgit\b[^\n]*\b(checkout|switch|fetch|pull|reset|clone|worktree|restore|apply|merge|cherry-pick|archive)\b|\bgh\s+(pr\s+checkout|repo\s+clone)\b/.test(s.run ?? '');
/** Jobs that can start although the gate did not pass, or that can run another commit than it checked. */
function ungated(jobs: Record<string, Job>): string[] {
  const reaches = (name: string, seen: string[] = []): boolean => {
    if (seen.includes(name)) return false;
    const j = jobs[name];
    // No condition of its own at all: any status function could replace success().
    if (!j || j.if !== undefined) return false;
    if (j.uses === GATE) return j.with?.commit === SHA && !j['continue-on-error'];
    if (j.uses !== undefined || (j.steps ?? []).some(otherCode)) return false;
    return [j.needs ?? []].flat().some((n) => reaches(n, [...seen, name]));
  };
  return Object.keys(jobs).filter((n) => !reaches(n));
}

// Reports from before 2026-12-29.
const EARLIER = `branch_stability.json c102_gnss_sensitivity.json c105_entry_site_density.json c105_era5_vs_sounding.json
c105_igra_vs_us1976.json c105_virtual_temperature.json c112_ascent.json c112_ship_dry_mass_range.json
c127_starship_noise.json c137_ins_ekf.json c138_ship_to_seco.json c28_calibration.json c44_gfz_compare.json
c49_dry_mass_range.json c49_launch_sides.json c50_barrel_turbulent.json c50_entry_heat.json
c50_nose_stagnation.json c63_gpu_bench_m4pro.json c63_lod_budget.json c63_render_selftest.json
c63_resection_selftest.json c76_axisymmetric_stagnation.json c76_nose_stagnation.json
c76_turbulent_cylinder.json c98_igra_monthly.json c98_ncei_comparison.json c99_plausibility.json
c99_steps.json cf_interpolation_check.json convergence_l0_nodes.json convergence_steps.json
f7_engine_events.json f7_max_q.json f7_webcast_gauges.json flagged_values.json fuel_rich_kinetics.json
fuel_rich_partial_tables.json fuel_rich_uncertainty.json model_adjustments.json offline_manifest.json
operable_of_range.json rvac3_sensitivity.json secondary_only.json sensitivity_bond.json
sensitivity_cooling_jacket.json sensitivity_injector_dp.json sensitivity_inlet_temperature.json
sensitivity_turbomachinery.json source_fields.json stagnation_heating.json subcooling_cstar.json
units_audit.json v3_replacements.json`.split(/\s+/);
// Also from before 2026-12-29, committed on c111-wip on 2026-12-28 (51c20d4, bdc8503, 2f70cc0, 1532225, a9c19d2, c4eb057).
const EARLIER_ON_C111_WIP = `c135_groups_bc.json c135_return.json c136_check3_detail.json c136_once_49.json
c136_once_more_49.json c136_seen_59.json c136_ten_with_reversals.json f7_return_direction.json`.split(/\s+/);

function provenanceProblem(p: { kind?: string; commit?: string; run_id?: number; generator?: string } | undefined): string | null {
  const commit = /^[0-9a-f]{40}$/.test(p?.commit ?? '');
  if (p?.kind === 'formal_run') return commit && Number.isInteger(p.run_id) && p.run_id! > 0 ? null : 'formal_run needs commit and run_id';
  if (p?.kind === 'local_run') return commit ? null : 'local_run needs commit';
  if (p?.kind === 'generated') return p.generator && existsSync(root + p.generator) ? null : 'generated needs an existing generator';
  return 'no provenance';
}

describe('formal runs', () => {
  it('every calculation workflow waits for the gate', () => {
    for (const f of readdirSync(`${root}.github/workflows`).filter((x) => !CHECKS.includes(x))) {
      expect(ungated(parse(readFileSync(`${root}.github/workflows/${f}`, 'utf8')).jobs), f).toEqual([]);
    }
  });

  it('counterexamples: a job without the gate, or that runs in spite of it', () => {
    const gate = { uses: GATE, with: { commit: SHA } };
    expect(ungated({ gate, fly: { needs: 'gate' }, join: { needs: ['fly'] } })).toEqual([]);
    expect(ungated({ gate, fly: {} })).toEqual(['fly']);
    expect(ungated({ gate, fly: { needs: 'gate', if: '${{ always() }}' } })).toEqual(['fly']);
    expect(ungated({ gate: { ...gate, 'continue-on-error': true }, fly: { needs: 'gate' } })).toEqual(['gate', 'fly']);
    for (const c of ['!success()', 'success() || true', 'failure()', '!cancelled()', true]) expect(ungated({ gate, fly: { needs: 'gate', if: c } }), String(c)).toEqual(['fly']);
  });

  it('counterexamples: the gate or a later job takes another commit', () => {
    const gate = { uses: GATE, with: { commit: SHA } };
    const after = (step: Step): string[] => ungated({ gate, fly: { needs: 'gate', steps: [step] } });
    for (const w of [undefined, {}, { commit: '${{ inputs.commit }}' }, { commit: 'a'.repeat(40) }]) {
      expect(ungated({ gate: { uses: GATE, with: w }, fly: { needs: 'gate' } })).toEqual(['gate', 'fly']);
    }
    expect(after({ uses: 'actions/checkout@v4', with: { 'persist-credentials': false } })).toEqual([]);
    expect(after({ uses: 'actions/checkout@v4', with: { ref: SHA } })).toEqual([]);
    expect(after({ run: 'cargo test --release' })).toEqual([]);
    expect(after({ uses: 'actions/checkout@v4', with: { ref: '${{ inputs.commit }}' } })).toEqual(['fly']);
    expect(after({ uses: 'actions/checkout@v4', with: { repository: 'a/b' } })).toEqual(['fly']);
    expect(after({ uses: './.github/actions/x' })).toEqual(['fly']);
    expect(after({ uses: 'actions/download-artifact@v4', with: { pattern: 'share-*', path: 'x', 'merge-multiple': true } })).toEqual([]);
    expect(after({ uses: 'actions/download-artifact@v4', with: { name: 'x', 'run-id': 123, 'github-token': '${{ github.token }}' } })).toEqual(['fly']);
    expect(after({ uses: 'actions/download-artifact@v4', with: { repository: 'a/b' } })).toEqual(['fly']);
    expect(after({ uses: 'other/action-download-artifact@v6' })).toEqual(['fly']);
    expect(after({ run: 'gh run download 123 -n x' })).toEqual(['fly']);
    expect(after({ run: 'gh api repos/a/b/actions/artifacts/9/zip > x.zip' })).toEqual(['fly']);
    expect(after({ run: 'git fetch origin main && git checkout FETCH_HEAD' })).toEqual(['fly']);
    expect(ungated({ gate, fly: { needs: 'gate', uses: './.github/workflows/other.yml' } })).toEqual(['fly']);
  });

  it('the gate itself refuses a commit that is not the one of the run', () => {
    const [sha, other] = ['a'.repeat(40), 'b'.repeat(40)];
    const r = spawnSync(process.execPath, ['tools/guard/tested.mjs', other], { cwd: root, encoding: 'utf8', env: { ...process.env, GITHUB_ACTIONS: 'true', GITHUB_SHA: sha } });
    expect(r.status).not.toBe(0);
    expect(r.stderr).toContain(`${other} is not the commit of this run (${sha})`);
  });

  it('new reports say what they come from', () => {
    for (const f of readdirSync(`${root}data/reports`).filter((x) => x.endsWith('.json') && ![...EARLIER, ...EARLIER_ON_C111_WIP].includes(x))) {
      expect(provenanceProblem(JSON.parse(readFileSync(`${root}data/reports/${f}`, 'utf8')).provenance), f).toBeNull();
    }
  });

  it('counterexamples: provenance without a commit, a run id or a generator', () => {
    const commit = 'a'.repeat(40);
    expect(provenanceProblem(undefined)).toBe('no provenance');
    expect(provenanceProblem({ kind: 'formal_run', commit })).not.toBeNull();
    expect(provenanceProblem({ kind: 'formal_run', commit: 'abc', run_id: 1 })).not.toBeNull();
    expect(provenanceProblem({ kind: 'formal_run', commit, run_id: 1 })).toBeNull();
    expect(provenanceProblem({ kind: 'generated', generator: 'tools/none.py' })).not.toBeNull();
  });
});
