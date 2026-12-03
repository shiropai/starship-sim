import { useEffect, useRef, useState } from 'react';
import { SimClient } from './sim/client';
import { SNAP } from './sim/protocol';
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

  useEffect(() => {
    const client = new SimClient();
    clientRef.current = client;
    let raf = 0;
    client.ready.then((r) => setMode(r.shared ? 'SharedArrayBuffer' : 'postMessage'));
    const frame = () => {
      const snap = client.snapshot();
      if (snap) setT(snap[SNAP.T]);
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
      <EnginePanel />
      <FlaggedList />
    </main>
  );
}
