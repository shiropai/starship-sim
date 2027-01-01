import { parse } from 'yaml';
import vehicleYaml from '../../../data/vehicle.yaml?raw';
import { lookup } from '../data/audit';
import { auditWithContext } from '../data/allData';
import operableJson from '../../../data/reports/operable_of_range.json';
import waterJson from '../../../data/reports/c45_water_comparison.json';
import plausibilityJson from '../../../data/reports/c99_plausibility.json';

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
export const FLAGGED = auditWithContext('vehicle.yaml').flagged;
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
        <InternalState />
        <FullPowerLevel />
        <WaterCondenses />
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

/** Ruling 141, section 3: below these throttles the engine model leaves out liquid water. */
function WaterCondenses() {
  const w = waterJson.water_condenses;
  return (
    <div data-testid="water-condenses" style={{ color: '#f5a623', marginTop: 8 }}>
      ⚠ 節流 {w.preburner_up_to_throttle_percent}% 以下的富氧預燃室、{w.turbine_outlet_up_to_throttle_percent}% 以下的氧渦輪出口：{w.mark}。推力與流量不受影響。
    </div>
  );
}

/**
 * C45 / supervisor rulings 3 and 4: the self-test's full-power-level point
 * (109 % rated Pc) with both ox-rich differences (demonstrated 932 K, Soviet
 * 800 K design maximum) and the power-limited O/F points. Model-derived
 * (MA-002, ⚠ 模型調整); the references are report-only, not limits.
 */
export function FullPowerLevel() {
  const f = operable.full_power_level;
  const limited = operable.power_limited.map((p) => p.engine_of.toFixed(1));
  const sign = (x: number) => `${x >= 0 ? '+' : ''}${x.toFixed(1)}`;
  return (
    <section aria-label="全功率點" data-testid="full-power-level" style={{ border: '1px solid #333', padding: 12, marginTop: 12 }}>
      <div>
        全功率點（{(f.pc_over_rated * 100).toFixed(0)}% 額定燃燒室壓力，SSME FPL 類比）<span style={{ color: '#f5a623', fontWeight: 'bold' }}>⚠ 模型調整 MA-002</span>
      </div>
      <div data-testid="design-fold">
        富燃設計溫度 {operable.design_point.fuel_rich_design_K.toFixed(2)} K，距設計點無解的折返點 {operable.design_point.fold_K.toFixed(2)} K 只差 {operable.design_point.margin_to_fold_K.toFixed(2)} K
      </div>
      <div data-testid="design-finding" style={{ color: '#f5a623' }}>
        ⚠ 模型調整{operable.design_point.exceeds_analog_uncertainty ? '（超出類比不確定度）' : ''}：以這組類比（1998 年 SSME Block IIA 效率、1981 年甲烷冷卻設計、932 K 富氧），模型引擎的富燃渦輪需要 {operable.design_point.fuel_rich_design_K.toFixed(0)} K，比 SSME 類比高 {operable.design_point.above_analog_K.toFixed(0)} K（{uncertaintyText(operable.design_point)}）。
      </div>
      <div data-testid="fpl-ox">
        富氧渦輪入口 {f.ox_rich_K.toFixed(1)} K（比已展示的 932 K {sign(f.ox_rich_minus_932K)} K，比蘇聯 800 K 設計上限 {sign(f.ox_rich_minus_800K)} K）
      </div>
      <div data-testid="fpl-fuel">
        富燃渦輪入口 {f.fuel_rich_K.toFixed(1)} K（比 1111.1 K 研究準則 {sign(f.fuel_rich_minus_1111K)} K，只報告，不是材料上限）
      </div>
      <div data-testid="fpl-limited">全推力下功率不足的 O/F：{limited.length ? limited.join('、') : '無'}</div>
      <div data-testid="fpl-branch">
        高壓分支（迴路增益 &gt; 1）的 O/F：{operable.high_pressure_branch.map((h) => h.engine_of.toFixed(1)).join('、') || '無'}（高壓分支，F-4 動態穩定）。
      </div>
      <div style={{ fontSize: 12 }}>參考值只供比較，不是有來源的上限（上限尚未確立）。</div>
      <div data-testid="model-limits" style={{ marginTop: 8 }}>
        <strong>模型限制</strong>：動力平衡對類比數據很敏感。①額定點距離無解的折返點只有 {operable.design_point.margin_to_fold_K.toFixed(2)} K；②富燃設計溫度比 SSME 類比高 {operable.design_point.above_analog_K.toFixed(2)} K（{uncertaintyText(operable.design_point)}）；③富燃氣體若如 Astrium 實測比平衡冷 7–24%（以未完全反應的混合氣計算），整張表內都沒有可閉合的設計點。有更好的公開數據時，優先替換渦輪泵效率、冷卻夾套壓降、富燃溫度三項。
      </div>
    </section>
  );
}

const uncertaintyText = (d: Operable['design_point']) =>
  d.analog_uncertainty_K === null ? '類比不確定度沒有上界' : `類比不確定度 ${d.analog_uncertainty_K.toFixed(1)} K`;

/** C99 / supervisor ruling 26: ratio labels, internal-state labels and units. */
const RATIO_LABEL: Record<string, string> = {
  ox_pump_discharge_over_pc: 'LOX 泵出口／燃燒室壓力',
  fuel_pump_discharge_over_pc: '燃料泵出口／燃燒室壓力',
  turbine_pr_ox: '富氧渦輪壓比',
  turbine_pr_fuel: '富燃渦輪壓比',
};
const INTERNAL_ROWS: [keyof typeof plausibilityJson.internal_state, string, string, number][] = [
  ['p_pump_ox_out_bar', 'LOX 泵出口壓力', 'bar', 0],
  ['p_pump_fuel_out_bar', '燃料泵出口壓力', 'bar', 0],
  ['p_preburner_ox_bar', '富氧預燃室壓力', 'bar', 0],
  ['p_preburner_fuel_bar', '富燃預燃室壓力', 'bar', 0],
  ['power_pump_ox_MW', 'LOX 泵功率', 'MW', 1],
  ['power_pump_fuel_MW', '燃料泵功率', 'MW', 1],
  ['turbine_pr_ox', '富氧渦輪壓比', '', 2],
  ['turbine_pr_fuel', '富燃渦輪壓比', '', 2],
];

/**
 * C99 / MA-004: the model's internal pressures, pump powers and turbine
 * pressure ratios at the design point. They exceed the plausibility gates of
 * the reference engines, so every one of them carries the flag.
 */
export function InternalState() {
  const flagged = plausibilityJson.ratios.filter((r) => r.flagged);
  return (
    <section aria-label="引擎內部狀態" data-testid="internal-state" style={{ border: '1px solid #333', padding: 12, marginTop: 12 }}>
      <div>引擎內部狀態（模型推算，額定設計點）</div>
      <ul>
        {INTERNAL_ROWS.map(([key, label, unit, digits]) => (
          <li key={key} data-testid="internal-value" data-key={key}>
            {label}：{plausibilityJson.internal_state[key].toFixed(digits)} {unit}
            {flagged.length > 0 && <span style={{ color: '#f5a623' }}> ⚠ 模型調整（超出合理性門檻）</span>}
          </li>
        ))}
      </ul>
      {flagged.length > 0 && (
        <div data-testid="plausibility-finding" style={{ color: '#f5a623' }}>
          MA-004：{flagged.map((r) => `${RATIO_LABEL[r.ratio]} ${r.value.toFixed(2)}，超出門檻 ${r.gate.toFixed(2)} 達 ${r.excess_percent.toFixed(1)}%`).join('；')}。以目前最接近的公開類比，模型引擎在 357 bar 下，預燃室壓力必須高於所有參考引擎才能閉合。真實 Raptor 在效率、冷卻夾套壓降、富燃渦輪溫度三者中，至少有一項優於這些類比。推力、流率與比衝不受影響。
        </div>
      )}
    </section>
  );
}

type Operable = {
  design_point: { fuel_rich_design_K: number; fold_K: number; margin_to_fold_K: number; above_analog_K: number; analog_uncertainty_K: number | null; exceeds_analog_uncertainty: boolean };
  full_power_level: { pc_over_rated: number; ox_rich_K: number; fuel_rich_K: number; ox_rich_minus_932K: number; ox_rich_minus_800K: number; fuel_rich_minus_1111K: number };
  power_limited: { engine_of: number }[];
  high_pressure_branch: { engine_of: number }[];
};
const operable = operableJson as unknown as Operable;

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
