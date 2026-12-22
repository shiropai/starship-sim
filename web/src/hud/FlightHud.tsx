import { useState } from 'react';
import type { AscentInfo } from '../sim/protocol';
import { endRuns, type EndRun } from './ends';
import { flightView, formatNumber } from './flight';

const ENDS = [
  { id: 'upper', index: 1, label: '上端', note: '這是可能範圍的上端，不是估計值' },
  { id: 'lower', index: 0, label: '下端', note: '這是可能範圍的下端，只算六具引擎的質量、不含箭體，不是估計值' },
] as const;
type EndId = (typeof ENDS)[number]['id'];

const KG_PER_T = 1000;
const M_PER_KM = 1000;
const KMH_PER_MPS = 3.6;

/** One row per result; each shows both ends of the Ship's dry mass. */
const RESULTS: readonly { id: string; label: string; unit: string; digits: number; of: (r: EndRun) => number }[] = [
  { id: 'meco-time', label: '主引擎關機時間', unit: 's', digits: 1, of: (r) => r.meco.t_plus_s },
  { id: 'meco-height', label: '主引擎關機高度', unit: 'km', digits: 1, of: (r) => r.meco.height_m / M_PER_KM },
  { id: 'staging-time', label: '熱分離時間', unit: 's', digits: 1, of: (r) => r.hot_staging.t_plus_s },
  { id: 'staging-height', label: '熱分離高度', unit: 'km', digits: 1, of: (r) => r.hot_staging.height_m / M_PER_KM },
  { id: 'staging-speed', label: '熱分離速度（對地）', unit: 'km/h', digits: 0, of: (r) => r.hot_staging.ground_speed_mps * KMH_PER_MPS },
];

/** Booster flight display (C41). Every live number comes from `snap`. */
export function FlightHud({ snap, ascent, onLoad }: { snap: Float64Array | null; ascent: AscentInfo | null; onLoad: (shipDryKg: number) => void }) {
  const [end, setEnd] = useState<EndId>('upper');
  const [flown, setFlown] = useState<EndId | null>(null);
  const view = flightView(snap);
  const mass = (id: EndId) => ascent?.shipDryRangeKg[ENDS.find((e) => e.id === id)!.index] ?? null;
  const tonnes = (id: EndId) => formatNumber(mass(id) === null ? null : mass(id)! / KG_PER_T, 1);
  const chosen = mass(end);

  return (
    <section data-testid="flight-hud" aria-label="助推段飛行" style={{ border: '1px solid #2b3a4a', borderRadius: 8, padding: 16, marginTop: 12, maxWidth: 880 }}>
      <h2 style={{ fontSize: 16, marginTop: 0 }}>助推段飛行：發射台到熱分離（模擬，不是實際飛行資料）</h2>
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
            setFlown(end);
          }}
        >
          {flown === null ? '開始倒數' : '重新開始'}
        </button>
      </div>
      <p data-testid="dry-mass-note" style={{ color: '#f5a623' }}>
        乾重未公開；{ENDS.find((e) => e.id === (flown ?? end))!.note}。
      </p>
      <div style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'baseline', gap: 16 }}>
        <strong data-testid="flight-clock" style={{ fontSize: 28 }}>{view.clock}</strong>
        <span data-testid="flight-phase">{view.phase}</span>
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

function EndsTable({ ascent }: { ascent: AscentInfo | null }) {
  const runs = ascent ? endRuns(ascent.shipDryRangeKg) : [null, null];
  return (
    <table data-testid="flight-ends" style={{ borderCollapse: 'collapse', fontSize: 13 }}>
      <caption style={{ textAlign: 'left', whiteSpace: 'nowrap', color: '#9fb0c0' }}>Ship 乾重兩端各飛一次的結果（只報告，沒有經過驗證）</caption>
      <thead>
        <tr>
          <th />
          <th style={{ paddingRight: 16, textAlign: 'right' }}>乾重下端</th>
          <th style={{ textAlign: 'right' }}>乾重上端</th>
        </tr>
      </thead>
      <tbody>
        {RESULTS.map((q) => (
          <tr key={q.id} data-testid={`ends-${q.id}`}>
            <td style={{ paddingRight: 16 }}>{q.label}</td>
            {runs.map((r, i) => (
              <td key={i} style={{ paddingRight: i === 0 ? 16 : 0, textAlign: 'right' }}>
                {formatNumber(r === null ? null : q.of(r), q.digits)} {q.unit}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
