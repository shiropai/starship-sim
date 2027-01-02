// May the next step of the C111 calculation start? (ruling 157, sections 3 and 5)
//   node tools/c111_verdict.mjs rows   <joined rows.jsonl>
//   node tools/c111_verdict.mjs gains  <plan> <file of write_the_check_of_the_gains>
//   node tools/c111_verdict.mjs draws  <report of write_the_checks>
// Prints what it found and ends with an error when the steps after it must not start. It
// changes nothing and is not the review. Made-up rows are counted, never judged: some of
// those flights are meant to fail.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { linesOfFile } from './c111_shards.mjs';

const MADE_UP = 'made-up';
const PASSED = 'Passed';
/** Angles [deg] up to which the linear margins were looked at (ruling 153, section 4). */
export const STEEPEST = { below_mach_0_4: 19.9, from_mach_0_4: 10 };
/** Time [s] of the roll at the rate limit from which a flight is looked at (ruling 157, section 4). */
export const LONG_ROLL = 0.5;
export const CHECKED_FLIGHTS = 1100;
const SHOWN = 20;

const list = () => ({ count: 0, first: [] });
const add = (to, item) => { to.count += 1; if (to.first.length < SHOWN) to.first.push(item); };

/** [angle, Mach number], or null when the flight was never on that side. What is not written is
 * an error, never an angle of zero; NaN is written as null in JSON. */
function steepestOf(result, side, base) {
  const at = result.alpha_above_1_kpa_deg_mach?.[side];
  if (at === null) return null;
  if (!Array.isArray(at) || at.length !== 2 || !at.every(Number.isFinite)) throw new Error(`base case ${base}: no angle of attack ${side}`);
  return at;
}

/** Of the lines of a joined file. */
export function ofRows(lines) {
  let head = null;
  const found = { flights: 0, not_passed: list(), too_steep: list(), long_roll_without_wind: list(), long_roll_in_wind: list() };
  for (const line of lines) {
    const row = JSON.parse(line);
    if (head === null) { head = row; continue; }
    const r = row.result;
    if (!r) {
      if (!row.chosen) throw new Error(`base case ${row.base}: neither a flight nor a choice of gusts`);
      continue;
    }
    if (typeof r.roll_at_rate_limit_s !== 'number') throw new Error(`base case ${row.base}: rows from before ruling 156`);
    found.flights += 1;
    const place = { base: row.base, wind: row.wind, gust_base_m: row.gust_base_m, thickness_m: row.thickness_m, tail: row.tail };
    if (r.verdict !== PASSED) add(found.not_passed, { ...place, verdict: r.verdict });
    for (const [side, most] of Object.entries(STEEPEST)) {
      const steepest = steepestOf(r, side, row.base);
      if (steepest && steepest[0] > most) add(found.too_steep, { ...place, side, angle: steepest[0], mach: steepest[1] });
    }
    if (r.roll_at_rate_limit_s > LONG_ROLL) add(row.wind === 'W0' ? found.long_roll_without_wind : found.long_roll_in_wind, { ...place, seconds: r.roll_at_rate_limit_s });
  }
  if (head === null || found.flights === 0) throw new Error('no flights');
  const made = head.plan === MADE_UP;
  // stage 2 goes on, but passes only when the margins at those angles are looked at and hold
  // (ruling 157, section 7)
  const stop = made ? [] : [
    ...(found.not_passed.count ? [`${found.not_passed.count} flights did not pass`] : []),
    ...(head.stage === 1 && found.too_steep.count ? [`${found.too_steep.count} flights are steeper than the linear margins were looked at`] : []),
  ];
  const owed = !made && head.stage !== 1 && found.too_steep.count > 0 ? ['linear margins at the angles of too_steep'] : [];
  return { plan: head.plan, stage: head.stage, commit: head.commit, judged: !made, ...found, owed, stop };
}

export function ofGains(plan, flights) {
  if (plan === MADE_UP) return { plan, judged: false, stop: [] };
  const fails = flights.filter((f) => f.again.passed !== true);
  const must = fails.filter((f) => f.must_pass === true);
  return {
    plan, judged: true, flights: flights.length, listed_only_not_passed: fails.length - must.length,
    not_passed: must.map((f) => ({ way: f.way, cell: f.cell, factor: f.again.factor, base: f.again.flight.base })),
    stop: [
      ...(flights.length === CHECKED_FLIGHTS ? [] : [`${flights.length} flights, not ${CHECKED_FLIGHTS}`]),
      ...(must.length ? [`${must.length} flights that have to pass did not`] : []),
    ],
  };
}

export function ofDraws(report) {
  const made = report.head.checks === MADE_UP;
  const first = report.finer.filter((f) => f.send_first).map((f) => ({ base: f.base, how: f.how, changes: f.changes }));
  return {
    plan: report.head.checks, judged: !made, jobs: report.head.jobs, void: report.void, worse_by: report.worse_by, send_first: first,
    stop: made || report.void.length === 0 ? [] : [`${report.void.length} groups with a gust that fails although the chosen ones pass: the choice is void`],
  };
}

function main([what, ...rest]) {
  const json = (path) => JSON.parse(readFileSync(path, 'utf8'));
  const found = { rows: () => ofRows(linesOfFile(rest[0])), gains: () => ofGains(rest[0], json(rest[1])), draws: () => ofDraws(json(rest[0])) }[what];
  if (!found) throw new Error('rows, gains or draws');
  const verdict = found();
  console.log(JSON.stringify(verdict, null, 2));
  for (const what of verdict.owed ?? []) console.log(`::warning title=還要補算::${what}`);
  if (verdict.stop.length) {
    console.log(`::error title=沒有過，停::${verdict.stop.join('; ')}`);
    process.exit(1);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
