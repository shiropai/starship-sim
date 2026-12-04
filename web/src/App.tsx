import { useEffect, useRef, useState } from 'react';
import { SimClient } from './sim/client';
import { CONFIG_CODE, SNAP } from './sim/protocol';
import modelAdjustments from '../../data/reports/model_adjustments.json';
import { CONFIGS, DEFAULT_CONFIG, estimatedItems, missingItems, type ConfigId } from './config';
import { EnginePanel, FlaggedList } from './engine-ui/EnginePanel';

const SCALES = [1, 10, 100] as const;

function formatT(t: number | null): string {
  // Spec §1 data rule: no data → show "--", never a made-up number.
  if (t === null) return '--';
  const sign = t < 0 ? '−' : '+';
  const a = Math.abs(t);
  const h = Math.floor(a / 3600);
  const m = Math.floor((a % 3600) / 60);
  const s = a % 60;
  return `T${sign}${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${s.toFixed(3).padStart(6, '0')}`;
}

export function App() {
  const clientRef = useRef<SimClient | null>(null);
  const [t, setT] = useState<number | null>(null);
  const [mode, setMode] = useState<string>('--');
  const [scale, setScale] = useState<number>(1);
  const [config, setConfig] = useState<ConfigId>(DEFAULT_CONFIG);
  const [simConfig, setSimConfig] = useState<number | null>(null);

  useEffect(() => {
    const client = new SimClient();
    clientRef.current = client;
    let raf = 0;
    client.ready.then((r) => setMode(r.shared ? 'SharedArrayBuffer' : 'postMessage'));
    const frame = () => {
      const snap = client.snapshot();
      if (snap) {
        setT(snap[SNAP.T]);
        setSimConfig(snap[SNAP.CONFIG]);
      }
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
    return () => {
      cancelAnimationFrame(raf);
      client.dispose();
    };
  }, []);

  return (
    <main style={{ fontFamily: 'ui-monospace, Menlo, monospace', padding: 24, color: '#e6e6e6', background: '#05070a', minHeight: '100vh' }}>
      <h1 style={{ fontSize: 18, fontWeight: 600 }}>Starship Sim · M0（非官方，依公開資料）</h1>
      <p>
        模擬時間：<span data-testid="sim-time" data-t={t ?? ''}>{formatT(t)}</span>
      </p>
      <p>快照通道：<span data-testid="channel-mode">{mode}</span></p>
      <p>
        時間加速：
        {SCALES.map((s) => (
          <button
            key={s}
            onClick={() => {
              setScale(s);
              clientRef.current?.send({ type: 'setTimeScale', scale: s });
            }}
            style={{ marginLeft: 8, fontWeight: s === scale ? 700 : 400 }}
          >
            {s}×
          </button>
        ))}
      </p>
      <p>
        構型：
        {(['block2', 'v3'] as const).map((c) => (
          <button
            key={c}
            data-testid={`config-${c}`}
            aria-pressed={c === config}
            onClick={() => {
              setConfig(c);
              clientRef.current?.send({ type: 'setConfig', config: CONFIG_CODE[c] });
            }}
            style={{ marginLeft: 8, fontWeight: c === config ? 700 : 400 }}
          >
            {CONFIGS.configs[c].label}
          </button>
        ))}
        <span data-testid="hud-config" data-config={config} data-sim-config={simConfig ?? ''} style={{ marginLeft: 12 }}>
          目前：{CONFIGS.configs[config].label}
        </span>
      </p>
      {config === 'v3' && <EstimateBanner />}
      <VehicleRoles config={config} />
      <EnginePanel config={config} />
      <FlaggedList />
      <ModelAdjustments />
    </main>
  );
}

/** Spec §16.7 item 6: always visible while V3 is selected. */
function EstimateBanner() {
  const est = estimatedItems('v3');
  const miss = missingItems('v3');
  return (
    <details data-testid="estimate-banner" open={false} style={{ border: '2px solid #f5a623', padding: 8, marginTop: 8 }}>
      <summary style={{ color: '#f5a623', fontWeight: 700 }}>
        ⚠ 推估：由 V2 數據推算 · 推估或非正規值 <span data-testid="estimate-count">{est.length}</span> 項，未公開 <span data-testid="missing-count">{miss.length}</span> 項
      </summary>
      <ul>
        {est.map((e) => (
          <li key={e.path} data-testid="estimate-item">{e.role}（{e.path}）：{e.status}</li>
        ))}
        {miss.map((e) => (
          <li key={e.path} data-testid="missing-item">{e.role}（{e.path}）：未公開，顯示 --</li>
        ))}
      </ul>
    </details>
  );
}

/** Vehicle parameters of the selected configuration (C83). */
function VehicleRoles({ config }: { config: ConfigId }) {
  const est = new Set(estimatedItems(config).map((e) => e.path));
  return (
    <table data-testid="vehicle-roles" data-config={config} style={{ marginTop: 8, borderCollapse: 'collapse' }}>
      <tbody>
        {CONFIGS.configs[config].roles.map((r) => (
          <tr key={r.role} data-role={r.role}>
            <td style={{ paddingRight: 12 }}>{r.role}</td>
            <td data-testid="role-value">{r.value === null ? '--' : String(r.value)}</td>
            <td>{r.unit}</td>
            <td>{est.has(r.path) ? '⚠ 非正規／推估' : r.status}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** Spec §16.1 rule 9: every model adjustment is shown, always visible. */
function ModelAdjustments() {
  const list = (modelAdjustments as { adjustments: { id: string; change: string; trigger_checkpoint: string }[] }).adjustments;
  return (
    <section aria-label="模型調整" data-testid="model-adjustments" style={{ border: '2px solid #f5a623', padding: 12, marginTop: 12 }}>
      <h2 style={{ fontSize: 16 }}>⚠ 模型調整（{list.length} 項）</h2>
      <ul>
        {list.map((a) => (
          <li key={a.id} data-testid="model-adjustment" data-id={a.id}>
            {a.id}（{a.trigger_checkpoint}）：{a.change}
          </li>
        ))}
      </ul>
    </section>
  );
}
