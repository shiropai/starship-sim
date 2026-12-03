import { parse } from 'yaml';
import vehicleYaml from '../../../data/vehicle.yaml?raw';
import { auditParams, lookup } from '../data/audit';

interface Param {
  value: number | null;
  unit: string;
  status: 'sourced' | 'design' | 'unverified' | 'calibrated' | 'derived' | 'analog' | 'unofficial' | 'simulated';
  reference_system?: string;
  note?: string;
  assumptions?: { text: string; depends_on: string[] }[];
}

const STATUS_LABEL: Record<Param['status'], string> = {
  sourced: '公開來源',
  design: '設計參數',
  unverified: '未公開',
  calibrated: '校準值（模型推導，非實測）',
  derived: '物理推導值',
  analog: '類比值',
  unofficial: '⚠ 非正規來源',
  simulated: '⚠ 自行模擬',
};

const doc = parse(vehicleYaml);
/** C86 (spec §16.1 rule 7): every unofficial/simulated value and everything resting on it. */
export const FLAGGED = auditParams(doc).flagged;
const flaggedPaths = new Set(FLAGGED.map((f) => f.path));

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
      <div data-testid="status">
        {p ? STATUS_LABEL[p.status] : '--'}
        {p?.status === 'analog' && p.reference_system ? `（來源：${p.reference_system}）` : ''}
      </div>
      {flaggedPaths.has(path) && p?.status !== 'unofficial' && p?.status !== 'simulated' && (
        <div data-testid="flag" style={{ color: '#f5a623', fontWeight: 'bold' }}>⚠ 含非正規／模擬數據</div>
      )}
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

/** Engine bench for the selected configuration (C83): Raptor 2 for V2, Raptor 3 for V3. */
export function EnginePanel({ config = 'block2' }: { config?: 'block2' | 'v3' }) {
  if (config === 'v3') {
    return (
      <div data-testid="engine-panel" data-engine="raptor3">
        <h2 style={{ fontSize: 16 }}>Raptor 3 引擎台（非官方，依公開資料）</h2>
        <Readout path="raptor.raptor3.l1.chamber_pressure_100" label="燃燒室壓力（100% 節流）" scale={1e-5} unit="bar" />
        <Readout path="raptor.raptor3.thrust_sl" label="海平面推力" scale={1e-3} unit="kN" />
        <Readout path="raptor.raptor3.isp_sl" label="海平面比衝" unit="s" />
      </div>
    );
  }
  // Raptor 2 L1 model arrives with C84; until then only sourced engine data.
  return (
    <div data-testid="engine-panel" data-engine="raptor2">
      <h2 style={{ fontSize: 16 }}>Raptor 2 引擎台（非官方，依公開資料）</h2>
      <Readout path="raptor.raptor2.thrust_sl" label="海平面推力" scale={1e-3} unit="kN" />
      <Readout path="raptor.rvac2.thrust_vac" label="RVac 2 真空推力" scale={1e-3} unit="kN" />
      <Readout path="raptor.raptor2.dry_mass" label="乾重" unit="kg" digits={0} />
    </div>
  );
}

/** C86: the always-visible list of flagged values (rule 7, "醒目標註"). */
export function FlaggedList() {
  return (
    <section aria-label="非正規與模擬數據" data-testid="flagged-list" style={{ border: '2px solid #f5a623', padding: 12, marginTop: 12 }}>
      <h2 style={{ fontSize: 16 }}>⚠ 使用中的非正規／模擬數據（{FLAGGED.length} 筆）</h2>
      <ul>
        {FLAGGED.map((f) => (
          <li key={f.path} data-testid="flagged-item" data-path={f.path}>
            {f.path}：{f.status.startsWith('simulated') ? '自行模擬' : f.status.startsWith('unofficial') ? '非正規來源' : `繼承標記（${f.via.join('、')}）`}
          </li>
        ))}
      </ul>
    </section>
  );
}
