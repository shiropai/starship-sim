import { useEffect, useRef, useState } from 'react';
import { SimClient } from './sim/client';
import { MAX_ENTRY_TIME_SCALE, MAX_FLIGHT_TIME_SCALE, MAX_TIME_SCALE, SNAP, type AscentInfo, type EntryInfo } from './sim/protocol';
import { EntryHud } from './hud/EntryHud';
import { FlightHud } from './hud/FlightHud';
import modelAdjustments from '../../data/reports/model_adjustments.json';
import { CONFIGS, estimatedItems, missingItems, type ConfigId } from './config';
import { EnginePanel, FlaggedList } from './engine-ui/EnginePanel';

const SCALES = [1, 2, 10, 100] as const;
/** Spec §8: HUD numbers change at 10 Hz. */
const HUD_PERIOD_MS = 100;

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
  const [simConfig, setSimConfig] = useState<number | null>(null);
  const [ascent, setAscent] = useState<AscentInfo | null>(null);
  const [snap, setSnap] = useState<Float64Array | null>(null);
  /** Ship dry mass of the flight the core confirmed; null while there is none. */
  const [loadedKg, setLoadedKg] = useState<number | null>(null);
  const [entry, setEntry] = useState<EntryInfo | null>(null);
  /** The core flies the guided entry, which takes the place of the ascent. */
  const [entryLoaded, setEntryLoaded] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const client = new SimClient();
    clientRef.current = client;
    let raf = 0;
    client.onError(setError);
    client.onAscentLoaded((kg) => {
      setLoadedKg(kg);
      setEntryLoaded(false);
      setScale((s) => Math.min(s, MAX_FLIGHT_TIME_SCALE));
    });
    client.onEntryLoaded(() => {
      setLoadedKg(null);
      setEntryLoaded(true);
      setScale((s) => Math.min(s, MAX_ENTRY_TIME_SCALE));
    });
    client.ready.then(
      (r) => {
        setMode(r.shared ? 'SharedArrayBuffer' : 'postMessage');
        setAscent(r.ascent ?? null);
        setEntry(r.entry ?? null);
      },
      (e: Error) => setError(e.message),
    );
    let lastHud = -Infinity;
    const frame = (now: number) => {
      const latest = client.snapshot();
      if (latest) {
        setT(latest[SNAP.T]);
        setSimConfig(latest[SNAP.CONFIG]);
        if (now - lastHud >= HUD_PERIOD_MS) {
          lastHud = now;
          // Copied: the client writes the next snapshot into the same array.
          setSnap(latest.slice());
        }
      }
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
    return () => {
      cancelAnimationFrame(raf);
      client.dispose();
    };
  }, []);

  const largestScale = entryLoaded ? MAX_ENTRY_TIME_SCALE : loadedKg !== null ? MAX_FLIGHT_TIME_SCALE : MAX_TIME_SCALE;

  return (
    <main style={{ fontFamily: 'ui-monospace, Menlo, monospace', padding: 24, color: '#e6e6e6', background: '#05070a', minHeight: '100vh' }}>
      <h1 style={{ fontSize: 18, fontWeight: 600 }}>Starship Sim · M0（非官方，依公開資料）</h1>
      <p><a href="./engine.html" style={{ color: '#7aa7ff' }}>引擎外觀（含示意部件）</a></p>
      <p data-testid="integration-status" style={{ color: '#f0b429' }}>
        還不是完整任務：目前接通從發射台到 Ship 關機入軌（C112、C138 第一段）。再入段（C136，沒有通過檢查）只能單獨飛，和前一段不相連。返航、翻身、著陸與兩次捕捉還沒有接進來。
      </p>
      <p>
        模擬時間：<span data-testid="sim-time" data-t={t ?? ''}>{formatT(t)}</span>
      </p>
      <p>快照通道：<span data-testid="channel-mode">{mode}</span></p>
      <p>
        時間加速：
        {SCALES.map((s) => (
          <button
            key={s}
            data-testid={`scale-${s}`}
            disabled={s > largestScale}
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
        <span data-testid="hud-config" data-config="v3" data-sim-config={simConfig ?? ''}>
          構型：{CONFIGS.configs.v3.label}（本模擬器只提供 V3；V2 數據只用於內部校準與推算）
        </span>
      </p>
      {error !== null && <p role="alert" data-testid="sim-error" style={{ color: '#ff6b6b' }}>模擬核心回報錯誤：{error}</p>}
      <FlightHud
        snap={snap}
        ascent={ascent}
        loadedKg={loadedKg}
        onLoad={(shipDryKg) => {
          setError(null);
          clientRef.current?.send({ type: 'loadAscent', shipDryKg });
        }}
      />
      <EntryHud
        snap={snap}
        info={entry}
        loaded={entryLoaded}
        onLoad={() => {
          setError(null);
          clientRef.current?.send({ type: 'loadEntry' });
        }}
      />
      <EstimateBanner />
      <VehicleRoles config="v3" />
      <EnginePanel config="v3" />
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
