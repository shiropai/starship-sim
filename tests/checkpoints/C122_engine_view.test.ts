// C122 K4, K5 — the rules behind the viewer page, without a browser: which words it
// shows, and which level it draws. The page itself: C122_engine_view.e2e.ts.
// Pass: every part keeps the words of its file, schematic parts only are in the line,
// a part without words is an error; the level is the roughest one that is wrong by at
// most one pixel, worked out by hand for the picture of ruling 141.
// NOT covered: the drawing.
import { describe, expect, it } from 'vitest';
import { partLabel, schematicLines } from '../../web/src/engine-view/labels';
import { levelFor, pixelSize } from '../../web/src/engine-view/level';

describe('C122 K4 words of the parts', () => {
  const pipe = partLabel('pipe', { label: '粗管', basis: 'schematic', note: '示意，非真實幾何；繞到集管' });
  const lugs = partLabel('lugs', { label: '接點', basis: 'schematic', note: '示意，非真實幾何；看不清楚' });
  const bell = partLabel('nozzle', { label: '噴嘴', basis: 'convention', note: '中間的曲線是慣例' });

  it('come from the file, and only schematic parts are in the line', () => {
    expect(pipe).toEqual({ name: 'pipe', label: '粗管', basis: 'schematic', note: '示意，非真實幾何；繞到集管' });
    expect(schematicLines([bell, pipe, lugs])).toEqual(['示意，非真實幾何：粗管、接點']);
    expect(schematicLines([pipe, { ...lugs, note: '別的話' }])).toEqual(['示意，非真實幾何：粗管', '別的話：接點']);
    expect(schematicLines([bell])).toEqual([]);
  });

  it.each([
    ['no extras', undefined],
    ['no basis', { label: '粗管', note: '示意' }],
    ['an unknown basis', { label: '粗管', basis: 'real', note: '示意' }],
    ['an empty note', { label: '粗管', basis: 'schematic', note: ' ' }],
    ['no name', { basis: 'schematic', note: '示意' }],
  ])('a part with %s is an error that names it', (_, extras) => {
    expect(() => partLabel('pipe', extras)).toThrow('pipe');
  });
});

describe('C122 K5 level of detail', () => {
  const errors = { closeup: 0, lod0: 0.0043, lod1: 0.024, lod2: 0.1 };

  it('a pixel is 4.3 mm wide at 5 m with 1,080 rows and 50 degrees, half with twice the rows', () => {
    expect(pixelSize(5, 50, 1080)).toBeCloseTo((10 * 0.4663077) / 1080, 9);
    expect(pixelSize(5, 50, 2160)).toBeCloseTo(pixelSize(5, 50, 1080) / 2, 12);
    for (const [d, v, r] of [[-1, 50, 1080], [5, 0, 1080], [5, 180, 1080], [5, 50, 0], [NaN, 50, 1080]]) expect(() => pixelSize(d, v, r)).toThrow(RangeError);
  });

  it('is the roughest one that is wrong by at most one pixel', () => {
    const at = (d: number, rows = 1080) => levelFor(errors, pixelSize(d, 50, rows));
    expect([0, 4.9, 5, 27, 28, 115, 117].map((d) => at(d))).toEqual(['closeup', 'closeup', 'lod0', 'lod0', 'lod1', 'lod1', 'lod2']);
    expect([5, 28, 117].map((d) => at(d, 2160))).toEqual(['closeup', 'lod0', 'lod1']);
  });
});
