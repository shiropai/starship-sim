// C122 K4: the smallest page that shows the two engine models. The line about schematic
// parts stays on the picture and has no switch; its words come from the model files.
import { type CSSProperties, useEffect, useRef, useState } from 'react';
import { type PartLabel, schematicLines } from './labels';
import type { EngineName, EngineScene, View } from './scene';

const ENGINES: readonly { readonly name: EngineName; readonly title: string }[] = [
  { name: 'raptor3', title: 'Raptor 3' },
  { name: 'rvac3', title: 'RVac 3' },
];
const LEVEL_NAMES = { closeup: '特寫版', lod0: 'LOD0', lod1: 'LOD1', lod2: 'LOD2' } as const;
const button = (on: boolean): CSSProperties => ({ font: 'inherit', padding: '4px 10px', color: '#e6e6e6', background: on ? '#1f6feb' : '#1b2027', border: '1px solid #4b5563', borderRadius: 4, cursor: 'pointer' });
const messageOf = (e: unknown) => (e instanceof Error ? e.message : String(e));

export function EngineView() {
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const scene = useRef<EngineScene | null>(null);
  const [engine, setEngine] = useState<EngineName>('raptor3');
  const [ready, setReady] = useState(false);
  const [view, setView] = useState<View | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let closed = false;
    const element = canvas.current;
    if (!element) return undefined;
    import('./scene')
      .then(({ EngineScene: Scene }) => Scene.open(element, setView, setPicked))
      .then((s) => {
        if (closed) return s.close();
        scene.current = s;
        setReady(true);
      })
      .catch((e: unknown) => setError(`畫面開不起來：${messageOf(e)}`));
    return () => {
      closed = true;
      scene.current?.close();
      scene.current = null;
    };
  }, []);

  useEffect(() => {
    if (!ready) return;
    setView(null);
    setPicked(null);
    setError(null);
    scene.current?.show(engine).catch((e: unknown) => setError(messageOf(e)));
  }, [engine, ready]);

  useEffect(() => scene.current?.mark(picked), [picked, view?.level]);

  const parts: readonly PartLabel[] = view?.parts ?? [];
  const chosen = parts.find((p) => p.name === picked);
  return (
    <main style={{ position: 'relative', height: '100vh', overflow: 'hidden', fontFamily: 'ui-monospace, Menlo, monospace', fontSize: 14, lineHeight: 1.6, color: '#e6e6e6', background: '#1b2027' }}>
      <canvas ref={canvas} data-testid="engine-canvas" aria-label="引擎模型：拖曳旋轉，滾輪遠近，點部件看依據" style={{ display: 'block', width: '100%', height: '100%', visibility: view && !error ? 'visible' : 'hidden' }} />
      <section style={{ position: 'absolute', top: 0, left: 0, maxWidth: 440, padding: 16, background: 'rgba(5, 7, 10, 0.8)' }}>
        <h1 style={{ fontSize: 16, margin: 0 }}>引擎外觀（非官方，沒有和照片比對）</h1>
        <p style={{ display: 'flex', gap: 8 }}>
          {ENGINES.map((e) => (
            <button key={e.name} type="button" aria-pressed={e.name === engine} style={button(e.name === engine)} onClick={() => setEngine(e.name)}>{e.title}</button>
          ))}
        </p>
        {error && <p role="alert" data-testid="engine-error" style={{ color: '#ff7b72' }}>{error}</p>}
        {!error && !view && <p>載入中</p>}
        {!error && view && (
          <>
            {schematicLines(parts).map((line) => <p key={line} data-testid="schematic-line" style={{ color: '#f0b429', margin: '8px 0' }}>{line}</p>)}
            <p data-testid="engine-level" data-engine={view.engine} data-level={view.level} data-error-px={view.errorPx} data-distance={view.distance} style={{ margin: '8px 0', color: '#9ca3af' }}>
              距離 {view.distance.toFixed(1)} m，{LEVEL_NAMES[view.level]}{view.errorPx > 0 && `，和特寫版最多差 ${view.errorPx.toFixed(2)} 像素`}
            </p>
            <p style={{ margin: '8px 0 4px' }}>畫面裡的部件（點名稱或模型看依據）：</p>
            <p style={{ display: 'flex', flexWrap: 'wrap', gap: 6, margin: 0 }}>
              {parts.map((p) => <button key={p.name} type="button" data-testid="engine-part" data-name={p.name} aria-pressed={p.name === picked} style={button(p.name === picked)} onClick={() => setPicked(p.name === picked ? null : p.name)}>{p.label}</button>)}
            </p>
            {chosen && <p data-testid="part-basis" style={{ marginBottom: 0 }}>{chosen.label}：{chosen.note}</p>}
          </>
        )}
      </section>
    </main>
  );
}
