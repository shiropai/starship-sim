/**
 * Display of the guided entry (C136): what the page shows, from one snapshot of the core
 * and nothing else. Only what review 2027-01-02-h lets it show: the flaps are not worked
 * out, and nothing here stands for them.
 */
import { ENTRY_ENDED, ENTRY_FLYING, SNAP } from '../sim/protocol';
import { DEG_PER_RAD, formatClock, formatNumber, KMH_PER_MPS, M_PER_KM, NO_DATA, read } from './flight';

export const ENTRY_PHASE_LABEL: Readonly<Record<number, string>> = {
  [ENTRY_FLYING]: '再入飛行，依導引飛向落點',
  [ENTRY_ENDED]: '到達翻身高度，這一段模擬到此為止（翻身、著陸點火與捕捉還沒有接進來）',
};

export const ENTRY_FIELDS = [
  { id: 'height', label: '高度（WGS84 橢球面起算）', unit: 'km', index: SNAP.HEIGHT, factor: 1 / M_PER_KM, digits: 1 },
  { id: 'speed', label: '速度（對地）', unit: 'km/h', index: SNAP.GROUND_SPEED, factor: KMH_PER_MPS, digits: 0 },
  { id: 'mach', label: '馬赫數', unit: '', index: SNAP.MACH, factor: 1, digits: 2 },
  { id: 'bank', label: '傾角', unit: '°', index: SNAP.BANK, factor: DEG_PER_RAD, digits: 1 },
  { id: 'alpha', label: '攻角', unit: '°', index: SNAP.ALPHA, factor: DEG_PER_RAD, digits: 1 },
  { id: 'distance', label: '到落點的地面距離', unit: 'km', index: SNAP.DISTANCE, factor: 1 / M_PER_KM, digits: 1 },
  { id: 'kept', label: '沿用上一個命令的次數', unit: '次', index: SNAP.KEPT, factor: 1, digits: 0 },
] as const;

export interface EntryView {
  phase: string;
  ended: boolean;
  clock: string;
  fix: string;
  /** Said as soon as one cycle kept the command of the one before. */
  kept: string | null;
  values: readonly { id: string; label: string; unit: string; text: string }[];
}

function fixText(fix: number | null): string {
  if (fix === null) return NO_DATA;
  return fix === 1 ? '有定位' : '沒有定位';
}

export function entryView(snap: ArrayLike<number> | null): EntryView {
  const code = read(snap, SNAP.PHASE);
  const loaded = code !== null && code in ENTRY_PHASE_LABEL;
  const field = (index: number) => (loaded ? read(snap, index) : null);
  const kept = field(SNAP.KEPT);
  return {
    phase: loaded ? ENTRY_PHASE_LABEL[code] : NO_DATA,
    ended: code === ENTRY_ENDED,
    clock: formatClock(field(SNAP.MISSION_T)),
    fix: fixText(field(SNAP.FIX)),
    kept: kept !== null && kept > 0 ? `導引沒有解，沿用上一個命令（${formatNumber(kept, 0)} 次）` : null,
    values: ENTRY_FIELDS.map((f) => {
      const x = field(f.index);
      return { id: f.id, label: f.label, unit: f.unit, text: formatNumber(x === null ? null : x * f.factor, f.digits) };
    }),
  };
}
