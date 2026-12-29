// Formal calculations (docs/decisions/0010-automatic-checks.md, part 3): their
// workflows start with the gate, and new reports say what they come from.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const GATE = './.github/workflows/formal_run_gate.yml';
const CHECKS = ['ci.yml', 'guard.yml', 'formal_run_gate.yml']; // these compute no result

interface Job { uses?: string; needs?: string | string[]; if?: string; 'continue-on-error'?: unknown }
/** Jobs that can start although the gate did not pass. */
function ungated(jobs: Record<string, Job>): string[] {
  const reaches = (name: string, seen: string[] = []): boolean => {
    if (seen.includes(name)) return false;
    const j = jobs[name];
    if (!j || /always\(\)|failure\(\)|cancelled\(\)/.test(j.if ?? '')) return false;
    if (j.uses === GATE) return !j.if && !j['continue-on-error'];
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
    const gate = { uses: GATE };
    expect(ungated({ gate, fly: { needs: 'gate' }, join: { needs: ['fly'] } })).toEqual([]);
    expect(ungated({ gate, fly: {} })).toEqual(['fly']);
    expect(ungated({ gate, fly: { needs: 'gate', if: '${{ always() }}' } })).toEqual(['fly']);
    expect(ungated({ gate: { ...gate, 'continue-on-error': true }, fly: { needs: 'gate' } })).toEqual(['gate', 'fly']);
  });

  it('new reports say what they come from', () => {
    for (const f of readdirSync(`${root}data/reports`).filter((x) => x.endsWith('.json') && !EARLIER.includes(x))) {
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
