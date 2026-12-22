/**
 * The booster flight at both ends of the possible Ship dry mass (C41, ruling
 * 28 section 3: the page shows the range, not one number). Read from the
 * report of C112; nothing is written here by hand.
 */
import report from '../../../data/reports/c112_ascent.json';

/** The report's main scenario: held acceleration, linear low-speed pitch. */
export const MAIN_SCENARIO = 'hold, linear';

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

/** The main-scenario run at each given dry mass; null where the report has none. */
export function endRuns(rangeKg: readonly [number, number], runs: readonly EndRun[] = report.runs as unknown as EndRun[]): (EndRun | null)[] {
  return rangeKg.map((m) => runs.find((r) => r.scenario === MAIN_SCENARIO && r.ship_dry_mass_kg === m) ?? null);
}
