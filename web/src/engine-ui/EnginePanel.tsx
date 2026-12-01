import { parse } from 'yaml';
import vehicleYaml from '../../../data/vehicle.yaml?raw';
import { lookup } from '../data/audit';

interface Param {
  value: number | null;
  unit: string;
  status: 'sourced' | 'design' | 'unverified' | 'calibrated';
  note?: string;
  assumptions?: { text: string; depends_on: string[] }[];
}

const STATUS_LABEL: Record<Param['status'], string> = {
  sourced: '公開來源',
  design: '設計參數',
  unverified: '未公開',
  calibrated: '校準值（模型推導，非實測）',
};

const doc = parse(vehicleYaml);

/** One engine-bench readout. Spec §1: no value → "--"; model-derived values show their assumptions (C58). */
export function Readout({ path, label, scale = 1, unit, digits = 1 }: { path: string; label: string; scale?: number; unit: string; digits?: number }) {
  const p = lookup(doc, path) as Param | undefined;
  const v = p?.value;
  const text = typeof v === 'number' ? (v * scale).toFixed(digits) : '--';
  return (
    <section aria-label={label} data-testid={`readout-${path}`} style={{ border: '1px solid #333', padding: 12, marginTop: 12 }}>
      <div>
        {label}：<strong data-testid="value">{text}</strong> {unit}
      </div>
      <div data-testid="status">{p ? STATUS_LABEL[p.status] : '--'}</div>
      {p?.assumptions && p.assumptions.length > 0 && (
        <div>
          前提：
          <ul data-testid="assumptions">
            {p.assumptions.map((a) => (
              <li key={a.text}>{a.text}</li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

export function EnginePanel() {
  return (
    <div>
      <h2 style={{ fontSize: 16 }}>Raptor 3 引擎台（非官方，依公開資料）</h2>
      <Readout path="raptor.raptor3.l1.chamber_pressure_100" label="燃燒室壓力（100% 節流）" scale={1e-5} unit="bar" />
      <Readout path="raptor.raptor3.thrust_sl" label="海平面推力" scale={1e-3} unit="kN" />
      <Readout path="raptor.raptor3.isp_sl" label="海平面比衝" unit="s" />
    </div>
  );
}
