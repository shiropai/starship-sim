/**
 * Flight display (C41): what the HUD shows, computed from one snapshot of the
 * simulation core and nothing else (spec §1 data rule). A field the core did
 * not fill (NaN, or a snapshot too short to hold it) reads as null → "--".
 */
import { SNAP } from '../sim/protocol';

export const NO_DATA = '--';

/** Phase codes of core/src/mission: booster.rs `Phase::code`, ship.rs `ShipPhase::code`; 0 = no flight loaded. */
export const PHASE_LABEL: Readonly<Record<number, string>> = {
  1: '發射台上，倒數中',
  2: '離台上升',
  3: '上升段，依俯仰程式飛行',
  4: '主引擎已關機，等待熱分離',
  5: '熱分離',
  6: '推進劑在熱分離前用完，這次飛行失敗',
  7: 'Ship 動力飛行，依導引飛向目標軌道',
  8: 'Ship 引擎關機，已達目標軌道，這一段模擬到此為止',
  9: 'Ship 推進劑在入軌前用完，這次飛行失敗',
  10: 'Ship 導引找不到可行解，這次飛行失敗',
};
/** Codes in which the core no longer moves the flight. */
const ENDED: readonly number[] = [6, 8, 9, 10];
/** From this code on the snapshot is the Ship's. */
const FIRST_SHIP_PHASE = 7;

export const M_PER_KM = 1000;
const KG_PER_T = 1000;
const N_PER_MN = 1e6;
const PA_PER_KPA = 1000;
export const KMH_PER_MPS = 3.6;
const PERCENT = 100;
export const DEG_PER_RAD = 180 / Math.PI;
const S_PER_MIN = 60;
const S_PER_H = 3600;

interface Field {
  id: string;
  label: string;
  unit: string;
  index: number;
  factor: number;
  digits: number;
}

export const FIELDS: readonly Field[] = [
  { id: 'speed', label: '速度（對地）', unit: 'km/h', index: SNAP.GROUND_SPEED, factor: KMH_PER_MPS, digits: 0 },
  { id: 'height', label: '高度（平均海平面起算）', unit: 'km', index: SNAP.HEIGHT, factor: 1 / M_PER_KM, digits: 1 },
  { id: 'engines', label: '點火中的引擎', unit: '具', index: SNAP.ENGINES, factor: 1, digits: 0 },
  { id: 'throttle', label: '節流', unit: '%', index: SNAP.THROTTLE, factor: PERCENT, digits: 0 },
  { id: 'thrust', label: '推力', unit: 'MN', index: SNAP.THRUST, factor: 1 / N_PER_MN, digits: 1 },
  { id: 'propellant', label: '推進劑（熱分離前為助推器，之後為 Ship）', unit: 't', index: SNAP.PROPELLANT, factor: 1 / KG_PER_T, digits: 0 },
  { id: 'mass', label: '飛行器質量', unit: 't', index: SNAP.MASS, factor: 1 / KG_PER_T, digits: 0 },
  { id: 'dynamic-pressure', label: '動壓', unit: 'kPa', index: SNAP.DYNAMIC_PRESSURE, factor: 1 / PA_PER_KPA, digits: 1 },
  { id: 'mach', label: '馬赫數', unit: '', index: SNAP.MACH, factor: 1, digits: 2 },
  { id: 'pitch', label: '俯仰（指定值）', unit: '°', index: SNAP.PITCH, factor: DEG_PER_RAD, digits: 1 },
  { id: 'flight-path', label: '航跡角', unit: '°', index: SNAP.FLIGHT_PATH, factor: DEG_PER_RAD, digits: 1 },
  { id: 'alpha', label: '攻角', unit: '°', index: SNAP.ALPHA, factor: DEG_PER_RAD, digits: 1 },
];

export interface FlightView {
  phase: string;
  ended: boolean;
  clock: string;
  values: readonly { id: string; label: string; unit: string; text: string }[];
}

/** A snapshot field, or null when the core gave no finite number for it. */
export function read(snap: ArrayLike<number> | null, index: number): number | null {
  const x = snap?.[index];
  return typeof x === 'number' && Number.isFinite(x) ? x : null;
}

export function formatNumber(x: number | null, digits: number): string {
  if (x === null || !Number.isFinite(x)) return NO_DATA;
  const text = x.toFixed(digits);
  // Rounding a small negative number must not show "-0.0".
  return Number(text) === 0 ? (0).toFixed(digits) : text.replace('-', '−');
}

/** Mission clock T±HH:MM:SS, whole seconds passed (T−) or reached (T+). */
export function formatClock(t: number | null): string {
  if (t === null || !Number.isFinite(t)) return NO_DATA;
  const whole = Math.floor(t);
  const a = Math.abs(whole);
  const two = (n: number) => String(n).padStart(2, '0');
  return `T${whole < 0 ? '−' : '+'}${two(Math.floor(a / S_PER_H))}:${two(Math.floor((a % S_PER_H) / S_PER_MIN))}:${two(a % S_PER_MIN)}`;
}

/**
 * `boundOnly`: the flight was loaded with the lower bound of the Ship's dry
 * mass. What is then left in the Ship is not a prediction of propellant
 * (ruling 29 section 2), so it is not shown.
 */
export function flightView(snap: ArrayLike<number> | null, boundOnly = false): FlightView {
  const code = read(snap, SNAP.PHASE);
  const loaded = code !== null && code in PHASE_LABEL;
  return {
    phase: loaded ? PHASE_LABEL[code] : NO_DATA,
    ended: loaded && ENDED.includes(code),
    clock: loaded ? formatClock(read(snap, SNAP.MISSION_T)) : NO_DATA,
    values: FIELDS.map((f) => {
      const meaningless = boundOnly && f.index === SNAP.PROPELLANT && loaded && code >= FIRST_SHIP_PHASE;
      const x = loaded && !meaningless ? read(snap, f.index) : null;
      return { id: f.id, label: f.label, unit: f.unit, text: formatNumber(x === null ? null : x * f.factor, f.digits) };
    }),
  };
}
