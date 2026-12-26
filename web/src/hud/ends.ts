/**
 * The flight at both ends of the possible Ship dry mass and at the analog mass
 * between them (C41; rulings 28 and 29: the page shows the range, not one
 * number). Read from the report of C138; nothing is written here by hand.
 */
import report from '../../../data/reports/c138_ship_to_seco.json';

/**
 * The two throttle scenarios shown (review 2026-12-22-h): the one that is flown
 * and the upper bound. Between them the cutoff moves far more than between the
 * two ends of the dry mass, so the page may not show one without the other.
 */
export const SCENARIOS = [
  { id: 'main', name: 'hold, linear', label: '主要情境【類比】：加速度平台取自 Flight 7' },
  { id: 'full', name: 'full, linear', label: '上限情境：全程 100 % 推力' },
] as const;
export type ScenarioId = (typeof SCENARIOS)[number]['id'];

export interface FlightEvent {
  t_plus_s: number;
  height_m: number;
  ground_speed_mps: number;
}
export interface EndRun {
  scenario: string;
  ship_dry_mass_kg: number;
  meco: FlightEvent;
  hot_staging: FlightEvent;
  /** propellant_left_kg is null at the lower end, where it has no meaning. */
  cutoff: { t_plus_s: number; height_m: number; inertial_speed_mps: number; propellant_left_kg: number | null };
  largest_acceleration_mps2: number;
}

/** One scenario's run at each given dry mass; null where the report has none. */
export function endRuns(massesKg: readonly number[], scenario: string, runs: readonly EndRun[] = report.runs as unknown as EndRun[]): (EndRun | null)[] {
  return massesKg.map((m) => runs.find((r) => r.scenario === scenario && r.ship_dry_mass_kg === m) ?? null);
}
