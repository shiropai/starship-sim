import { useState } from 'react';
import type { AscentInfo } from '../sim/protocol';
import { endRuns, SCENARIOS, type EndRun, type ScenarioId } from './ends';
import { flightView, formatNumber, NO_DATA } from './flight';

const ENDS = [
  { id: 'upper', label: '上端', note: '這是可能範圍的上端，不是估計值' },
  { id: 'analog', label: '類比', note: '這是 DLR 論文的 V2 模型【類比】，不是 V3 的估計值' },
  { id: 'lower', label: '下端', note: '這一端是計算用下界，只計六具引擎、箭體當 0，不是可能的乾重' },
] as const;
type EndId = (typeof ENDS)[number]['id'];

/** The Ship's dry mass [kg] in one column; the upper end belongs to its scenario. */
function dryMass(ascent: AscentInfo, scenario: ScenarioId, id: EndId): number {
  if (id === 'analog') return ascent.shipDryAnalogKg;
  const [low, high] = scenario === 'main' ? ascent.shipDryRangeKg : ascent.shipDryRangeFullThrustKg;
  return id === 'lower' ? low : high;
}

const KG_PER_T = 1000;
const M_PER_KM = 1000;
const KMH_PER_MPS = 3.6;

/** One row per result, one column per dry mass of the Ship. */
const RESULTS: readonly { id: string; label: string; unit: string; digits: number; of: (r: EndRun) => number | null }[] = [
  { id: 'meco-time', label: '主引擎關機時間', unit: 's', digits: 1, of: (r) => r.meco.t_plus_s },
  { id: 'meco-height', label: '主引擎關機高度', unit: 'km', digits: 1, of: (r) => r.meco.height_m / M_PER_KM },
  { id: 'staging-time', label: '熱分離時間', unit: 's', digits: 1, of: (r) => r.hot_staging.t_plus_s },
  { id: 'staging-height', label: '熱分離高度', unit: 'km', digits: 1, of: (r) => r.hot_staging.height_m / M_PER_KM },
  { id: 'staging-speed', label: '熱分離速度（對地）', unit: 'km/h', digits: 0, of: (r) => r.hot_staging.ground_speed_mps * KMH_PER_MPS },
  { id: 'seco-time', label: 'Ship 關機時間', unit: 's', digits: 1, of: (r) => r.cutoff.t_plus_s },
  { id: 'seco-height', label: 'Ship 關機高度', unit: 'km', digits: 1, of: (r) => r.cutoff.height_m / M_PER_KM },
  { id: 'seco-speed', label: 'Ship 關機速度（慣性）', unit: 'km/h', digits: 0, of: (r) => r.cutoff.inertial_speed_mps * KMH_PER_MPS },
  { id: 'seco-propellant', label: 'Ship 剩餘推進劑', unit: 't', digits: 1, of: (r) => (r.cutoff.propellant_left_kg === null ? null : r.cutoff.propellant_left_kg / KG_PER_T) },
  { id: 'largest-acceleration', label: 'Ship 最大加速度', unit: 'm/s²', digits: 1, of: (r) => r.largest_acceleration_mps2 },
];

interface Props {
  snap: Float64Array | null;
  ascent: AscentInfo | null;
  /** Ship dry mass of the flight now in the core, as the core confirmed it. */
  loadedKg: number | null;
  onLoad: (shipDryKg: number) => void;
}

/** Flight display from the pad to the Ship's engine cutoff (C41, C138). Every live number comes from `snap`. */
export function FlightHud({ snap, ascent, loadedKg, onLoad }: Props) {
  const [end, setEnd] = useState<EndId>('upper');
  const mass = (id: EndId) => (ascent === null ? null : dryMass(ascent, 'main', id));
  const tonnes = (id: EndId) => formatNumber(mass(id) === null ? null : mass(id)! / KG_PER_T, 1);
  const chosen = mass(end);
  const flown = loadedKg === null ? undefined : ENDS.find((e) => mass(e.id) === loadedKg);
  const view = flightView(snap, flown?.id === 'lower');

  return (
    <section data-testid="flight-hud" aria-label="上升段飛行" style={{ border: '1px solid #2b3a4a', borderRadius: 8, padding: 16, marginTop: 12, maxWidth: 880 }}>
      <h2 style={{ fontSize: 16, marginTop: 0 }}>上升段飛行：發射台到 Ship 關機入軌（模擬，不是實際飛行資料）</h2>
      <div style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: 12 }}>
        {ENDS.map((e) => (
          <label key={e.id}>
            <input type="radio" name="ship-dry-mass" data-testid={`dry-mass-${e.id}`} checked={end === e.id} onChange={() => setEnd(e.id)} /> Ship 乾重{e.label} {tonnes(e.id)} t
          </label>
        ))}
        <button
          data-testid="load-flight"
          disabled={chosen === null}
          onClick={() => {
            if (chosen === null) return;
            onLoad(chosen);
          }}
        >
          {loadedKg === null ? '開始倒數' : '重新開始'}
        </button>
      </div>
      <p data-testid="dry-mass-note" style={{ color: '#f5a623' }}>
        乾重未公開；{ENDS.find((e) => e.id === end)!.note}。
      </p>
      <div style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'baseline', gap: 16 }}>
        <strong data-testid="flight-clock" style={{ fontSize: 28 }}>{view.clock}</strong>
        <span data-testid="flight-phase">{view.phase}</span>
        {loadedKg !== null && (
          <span data-testid="flown-dry-mass">這次飛行：Ship 乾重{flown?.label ?? ''} {formatNumber(loadedKg / KG_PER_T, 1)} t</span>
        )}
        {loadedKg !== null && chosen !== loadedKg && (
          <span data-testid="pending-dry-mass" style={{ color: '#f5a623' }}>選項已改，按「重新開始」才會套用</span>
        )}
      </div>
      <dl style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(180px, 1fr))', gap: 12 }}>
        {view.values.map((v) => (
          <div key={v.id}>
            <dt style={{ color: '#9fb0c0', fontSize: 12 }}>{v.label}</dt>
            <dd style={{ margin: 0, fontSize: 20 }}>
              <span data-testid={`flight-${v.id}`}>{v.text}</span> <small>{v.unit}</small>
            </dd>
          </div>
        ))}
      </dl>
      <EndsTable ascent={ascent} />
      <p data-testid="flight-flags" style={{ fontSize: 12, color: '#f5a623' }}>{ascent?.flags ?? '--'}</p>
    </section>
  );
}

const COLUMNS: readonly { id: EndId; title: string }[] = [
  { id: 'lower', title: '乾重下端' },
  { id: 'analog', title: '類比乾重' },
  { id: 'upper', title: '乾重上端' },
];
const CELL = { paddingLeft: 16, textAlign: 'right' } as const;

/** Each scenario has its own upper end, so every column names its mass. */
function EndsTable({ ascent }: { ascent: AscentInfo | null }) {
  const columns = SCENARIOS.flatMap((s) =>
    COLUMNS.map((c) => {
      const kg = ascent === null ? null : dryMass(ascent, s.id, c.id);
      return { ...c, key: `${s.id}-${c.id}`, kg, run: kg === null ? null : endRuns([kg], s.name)[0] };
    }),
  );
  return (
    <table data-testid="flight-ends" style={{ borderCollapse: 'collapse', fontSize: 13 }}>
      <caption style={{ textAlign: 'left', whiteSpace: 'nowrap', color: '#9fb0c0' }}>兩種節流情境、三種 Ship 乾重各飛一次的結果（只報告，沒有經過驗證）。上方的飛行畫面只用主要情境。</caption>
      <thead>
        <tr>
          <th />
          {SCENARIOS.map((s) => (
            <th key={s.id} colSpan={COLUMNS.length} style={CELL}>{ascent ? s.label : NO_DATA}</th>
          ))}
        </tr>
        <tr>
          <th />
          {columns.map((c) => (
            <th key={c.key} style={CELL}>{c.title}<br />{formatNumber(c.kg === null ? null : c.kg / KG_PER_T, 1)} t</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {RESULTS.map((q) => (
          <tr key={q.id} data-testid={`ends-${q.id}`}>
            <td>{q.label}</td>
            {columns.map(({ key, run }) => (
              <td key={key} style={CELL}>
                {formatNumber(run === null ? null : q.of(run), q.digits)} {q.unit}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
