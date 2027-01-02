import type { EntryInfo } from '../sim/protocol';
import { entryView } from './entry';
import { NO_DATA } from './flight';

const WARNING = '#f5a623';

interface Props {
  snap: Float64Array | null;
  /** The label and the explanation in the core's words; null before it is ready. */
  info: EntryInfo | null;
  loaded: boolean;
  onLoad: () => void;
}

/** The guided entry (C136), which has not passed its checks: the label never leaves the page. */
export function EntryHud({ snap, info, loaded, onLoad }: Props) {
  const view = entryView(snap);
  return (
    <section data-testid="entry-hud" aria-label="再入段飛行" style={{ border: '1px solid #2b3a4a', borderRadius: 8, padding: 16, marginTop: 12, maxWidth: 880 }}>
      <h2 style={{ fontSize: 16, marginTop: 0 }}>再入段飛行：再入介面到翻身高度（模擬，不是實際飛行資料；不是同一趟飛行的延續）</h2>
      <p data-testid="entry-label" style={{ color: WARNING, fontWeight: 700 }}>⚠ {info?.label ?? NO_DATA}</p>
      <p data-testid="entry-explanation" style={{ color: WARNING, fontSize: 12 }}>{info?.explanation ?? NO_DATA}</p>
      <button data-testid="load-entry" disabled={info === null} onClick={onLoad}>{loaded ? '重新開始' : '開始再入段'}</button>
      <div style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'baseline', gap: 16 }}>
        <span style={{ color: '#9fb0c0', fontSize: 12 }}>再入介面起</span>
        <strong data-testid="entry-clock" style={{ fontSize: 28 }}>{view.clock}</strong>
        <span data-testid="entry-phase">{view.phase}</span>
        <span data-testid="entry-fix">{view.fix}</span>
      </div>
      {view.kept !== null && <p role="status" data-testid="entry-kept-note" style={{ color: WARNING }}>{view.kept}</p>}
      <dl style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(180px, 1fr))', gap: 12 }}>
        {view.values.map((v) => (
          <div key={v.id}>
            <dt style={{ color: '#9fb0c0', fontSize: 12 }}>{v.label}</dt>
            <dd style={{ margin: 0, fontSize: 20 }}>
              <span data-testid={`entry-${v.id}`}>{v.text}</span> <small>{v.unit}</small>
            </dd>
          </div>
        ))}
      </dl>
      <p data-testid="entry-flaps" style={{ fontSize: 12 }}>襟翼角度沒有計算</p>
    </section>
  );
}
