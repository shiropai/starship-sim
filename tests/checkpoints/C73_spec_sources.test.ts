// C73 — Spec source list matches the data (review R5-2).
// Pass: every source [Sx] defined in docs/SPEC.md §1 (written "[Sx]" or
// "&#91;Sx\]") exists in data/vehicle.yaml `sources` with the same URL as
// the spec line's first link. A Wikipedia revision permalink
// (index.php?title=X&oldid=N) counts as the same article as /wiki/X.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const spec = readFileSync(`${root}docs/SPEC.md`, 'utf8');
const sources = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8')).sources as Record<string, { url: string }>;

const norm = (u: string) => {
  const m = u.match(/^https:\/\/en\.wikipedia\.org\/w\/index\.php\?title=([^&]+)&oldid=\d+$/);
  return (m ? `https://en.wikipedia.org/wiki/${m[1]}` : u).replace(/\/$/, '');
};

it('C73 every spec source exists in vehicle.yaml with the same URL', () => {
  const defs = [...spec.matchAll(/^- (?:\[|&#91;)(S\d+[a-z]?)\\?\]([^\n]*)/gm)];
  expect(defs.length).toBeGreaterThanOrEqual(10);
  for (const [, id, rest] of defs) {
    const m = rest.match(/\(<(https?:\/\/[^>]+)>\)|\((https?:\/\/[^)\s]+)\)/);
    const url = m?.[1] ?? m?.[2];
    expect(url, `${id}: spec line has no link`).toBeTruthy();
    expect(sources[id], `${id} missing in vehicle.yaml sources`).toBeTruthy();
    expect(norm(sources[id].url), id).toBe(norm(url!));
  }
});
