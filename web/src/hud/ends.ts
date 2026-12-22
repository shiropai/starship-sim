/**
 * The booster flight at both ends of the possible Ship dry mass (C41, ruling
 * 28 section 3: the page shows the range, not one number). Read from the
 * report of C112; nothing is written here by hand.
 */
import report from '../../../data/reports/c112_ascent.json';

/**
 * The two throttle scenarios shown (review 2026-12-22-h): the one that is flown
 * and the upper bound. Between them the cutoff moves far more than between the
 * two ends of the dry mass, so the page may not show one without the other.
 */
export const SCENARIOS = [
  { id: 'main', name: 'hold, linear', label: '主要情境【類比】：加速度平台取自 Flight 7' },
  { id: 'full', name: 'full, linear', label: '上限情境：全程 100 % 推力' },
] as const;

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
}

/** One scenario's run at each given dry mass; null where the report has none. */
export function endRuns(rangeKg: readonly [number, number], scenario: string, runs: readonly EndRun[] = report.runs as unknown as EndRun[]): (EndRun | null)[] {
  return rangeKg.map((m) => runs.find((r) => r.scenario === scenario && r.ship_dry_mass_kg === m) ?? null);
}
