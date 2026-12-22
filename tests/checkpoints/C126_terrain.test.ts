// C126 part 1 (Duet D-20) — Starbase terrain and Earth-look data pipeline.
// Tools: tools/c126_fetch.py (downloads pinned by URL, size and SHA-256 into a
// cache outside git), tools/c126_terrain.py (161 x 161 px GLO-30 window around
// the C96 pad, EGM2008 heights to WGS84 ellipsoid heights, structure mask),
// tools/c126_egm2008_check.py (independent check of the EGM2008 grid by
// spherical harmonic synthesis of the official coefficients). Manifest:
// data/reference/c126/datasets.yaml. CI downloads nothing: this test reads only
// the committed reduced results. No rendering here (D-20 row: rendering waits
// for C72), so "the rendered pad position" of spec C126 note (c) is checked as
// the position the delivered rasters give the pad.
//
// Pass (fixed before running; every rule also has a broken-copy case below
// that must fail):
//  1. Manifest: every dataset has a licence field whose status is `confirmed`
//     or `待查證` (D-20 row); a confirmed licence names where it was read; every
//     download is https with a 64-hex SHA-256 and a positive size and names a
//     dataset of the manifest; no committed file comes from a 待查證 dataset
//     (supervisor ruling D-20-review-1, ruling 2: nothing derived from the
//     EGM2008 coefficients either, so egm2008_check.json is not committed).
//  2. Committed outputs: each raster's size and SHA-256 equal those recorded in
//     glo30_starbase.json; data/reference/c126 holds under 1 MB in all (D-20
//     row: small reduced results only).
//  3. Reproducibility chain: the input SHA-256 recorded by the terrain tool
//     (and by the synthesis check, when its output is present) equal the
//     manifest's pinned SHA-256 of those downloads.
//  4. Alignment (spec C126 note (c), threshold 1 arcsecond): the geotransform
//     is read from each delivered raster (ModelTiepoint, ModelPixelScale and
//     GTRasterTypeGeoKey, using the file's own pixel convention); all four
//     rasters share it; the C96 pad coordinate from data/vehicle.yaml maps to
//     pixel (80, 80) and lies within half a pixel of its centre, and within
//     1 arcsecond in each axis; the window's tie point equals the source
//     GLO-30 tile's tie point plus the pad pixel offset recorded in the json.
//  5. Geography (independent sanity): the pad pixel is land; ocean (WBM = 1)
//     lies to the east of the pad, with at least 90 % of ocean pixels east of
//     it; ocean heights are 0 (GLO-30 readme); land heights lie in
//     [-5, 20] m (barrier-island coast; the json's stated range must match).
//  6. Datum conversion: in the masked ellipsoid raster, every pixel outside
//     the mask equals H + N within 1e-4 m, with N recomputed here by bilinear
//     interpolation in the committed EGM2008 grid excerpt (public domain); the
//     recomputed N at the pad equals the json's value within 1e-4 m.
//  7. Mask: the mask is exactly the pixels closer than the stated radius to the
//     pad pixel (WGS84 metres per degree at the pad latitude, recomputed here
//     from a and 1/f read from the raster's GeoKeys 2057 and 2059, with a equal
//     to data/earth.yaml wgs84.a); masked pixels equal the
//     median of the land pixels of the ring [radius, radius + width) within
//     1e-4 m.
//  8. Independent reference (D-20 row; ruling D-20-review-1). Its output,
//     egm2008_check.json, is not committed while the coefficients' licence is
//     待查證 (ruling 2): tools/c126_egm2008_check.py writes it to the download
//     cache, and this test reads it from $C126_EGM2008_CHECK or
//     ~/.cache/starship-sim/c126/egm2008_check.json. When the file is absent
//     (as in CI) the test is reported as skipped (授權待查證), never as passed.
//     When present: the synthesis check reports, at all
//     25 lattice points, grid minus synthesis; after removing the mean the
//     largest residual is at most 0.03 m and at the pad at most 0.03 m; the
//     fitted normal field's J2 is within 5e-9 of data/vehicle.yaml. The
//     constant part (about -0.41 m) is not an absolute check (ruling 1): the
//     zero-degree term -(W0 - U0)/gamma, with W0 the IERS Conventions (2010)
//     value cited in the manifest, must be computed; offset_flag starts with
//     【推導】 when it matches the constant within 0.03 m at the mean and at
//     the pad, and with 未解釋的系統差 otherwise. The summary numbers must
//     equal those recomputed here from the 25 points.
//  9. Appearance only (note (e)): nothing in core/src or web/src reads
//     data/reference/c126.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const DIR = 'data/reference/c126/';
const readText = (p: string) => readFileSync(root + p, 'utf8');
const readBin = (p: string) => readFileSync(root + p);
const sha = (b: Buffer | string) => createHash('sha256').update(b).digest('hex');
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

// ---------------------------------------------------------------- TIFF ----
// Minimal reader for the uncompressed, single-strip, little-endian GeoTIFFs
// that tools/c126_geotiff.py writes. Independent of that tool.
interface Raster {
  width: number; height: number;
  tie: number[]; scale: number[];
  geokeys: Map<number, number>; geodoubles: number[];
  description: string;
  data: number[][];
}
function readTiff(buf: Buffer): Raster {
  if (buf.toString('latin1', 0, 2) !== 'II' || buf.readUInt16LE(2) !== 42) throw new Error('not a little-endian TIFF');
  const ifd = buf.readUInt32LE(4);
  const n = buf.readUInt16LE(ifd);
  const sizes: Record<number, number> = { 1: 1, 2: 1, 3: 2, 4: 4, 12: 8 };
  const tags = new Map<number, number[] | string>();
  for (let i = 0; i < n; i++) {
    const e = ifd + 2 + 12 * i;
    const tag = buf.readUInt16LE(e), type = buf.readUInt16LE(e + 2), count = buf.readUInt32LE(e + 4);
    const size = sizes[type] * count;
    const off = size <= 4 ? e + 8 : buf.readUInt32LE(e + 8);
    if (type === 2) { tags.set(tag, buf.toString('latin1', off, off + count).replace(/\0+$/, '')); continue; }
    const v: number[] = [];
    for (let k = 0; k < count; k++) {
      const o = off + k * sizes[type];
      v.push(type === 1 ? buf.readUInt8(o) : type === 3 ? buf.readUInt16LE(o) : type === 4 ? buf.readUInt32LE(o) : buf.readDoubleLE(o));
    }
    tags.set(tag, v);
  }
  const num = (t: number) => tags.get(t) as number[];
  const width = num(256)[0], height = num(257)[0], bits = num(258)[0];
  if ((num(259)?.[0] ?? 1) !== 1) throw new Error('compressed');
  const fmt = num(339)?.[0] ?? 1;
  const strip = num(273)[0];
  const data: number[][] = [];
  for (let r = 0; r < height; r++) {
    const row: number[] = [];
    for (let c = 0; c < width; c++) {
      const o = strip + (r * width + c) * (bits / 8);
      row.push(fmt === 3 && bits === 32 ? buf.readFloatLE(o) : buf.readUInt8(o));
    }
    data.push(row);
  }
  const gk = num(34735);
  const geokeys = new Map<number, number>();
  for (let k = 1; k <= gk[3]; k++) {
    const [id, loc, , val] = gk.slice(4 * k, 4 * k + 4);
    geokeys.set(id, loc === 0 ? val : loc === 34736 ? num(34736)[val] : NaN);
  }
  return {
    width, height, tie: num(33922), scale: num(33550), geokeys,
    geodoubles: num(34736) ?? [], description: (tags.get(270) as string) ?? '', data,
  };
}
const PIXEL_IS_AREA = 1, PIXEL_IS_POINT = 2;
// (row, col) in pixel-centre units under the raster's own convention.
function lonLatToPixel(r: Raster, lon: number, lat: number): [number, number] {
  const half = r.geokeys.get(1025) === PIXEL_IS_AREA ? 0.5 : 0;
  const [i0, j0, , x0, y0] = r.tie;
  return [(y0 - lat) / r.scale[1] + j0 - half, (lon - x0) / r.scale[0] + i0 - half];
}
function pixelCentre(r: Raster, row: number, col: number): [number, number] {
  const half = r.geokeys.get(1025) === PIXEL_IS_AREA ? 0.5 : 0;
  const [i0, j0, , x0, y0] = r.tie;
  return [x0 + (col + half - i0) * r.scale[0], y0 - (row + half - j0) * r.scale[1]];
}

// ----------------------------------------------------------- the data ----
type Rec = Record<string, unknown>;
const manifest = parse(readText(DIR + 'datasets.yaml')) as { datasets: Rec[]; downloads: Rec[] };
const meta = JSON.parse(readText(DIR + 'glo30_starbase.json')) as Rec & {
  inputs: Record<string, string>; outputs: Record<string, { file: string; sha256: string; bytes: number }>;
  pad_pixel_row: number; pad_pixel_col: number; pad_pixel_in_n26_tile: { row: number; col: number };
  source_tiles: { file: string; tiepoint: number[]; pixel_scale: number[]; raster_type: number }[];
  egm2008_excerpt: { raster_type: number; first_node_lon_deg: number; first_node_lat_deg: number; node_spacing_deg: number[]; values_m: number[][] };
  undulation_at_pad_m: number; mask: { radius_m: number; ring_width_m: number; flat_height_m: number };
  stats: { land_min_m: number; land_max_m: number };
};
const CHECK_PATH = process.env.C126_EGM2008_CHECK ?? `${homedir()}/.cache/starship-sim/c126/egm2008_check.json`;
const HAVE_CHECK = existsSync(CHECK_PATH);
type Check = {
  inputs: Record<string, string>; thresholds: Record<string, number>;
  normal_field: { J: Record<string, number> };
  points: { lat_deg: number; lon_deg: number; n_synthesis_m: number; n_grid_m: number; difference_m: number }[];
  mean_difference_m: number; max_residual_after_mean_m: number; pad_difference_m: number;
  zero_degree_term?: {
    w0_m2s2: number; u0_m2s2: number; gamma_pad_ms2: number; gm_part_m: number; w0_u0_part_m: number;
    mean_minus_expected_m: number; pad_minus_expected_m: number; threshold_m: number; label: string;
  };
};
const check: Check | null = HAVE_CHECK ? (JSON.parse(readFileSync(CHECK_PATH, 'utf8')) as Check) : null;
const vehicle = readText('data/vehicle.yaml');
const yamlValue = (key: string) => Number(new RegExp(`\\n  ${key}:\\n    value: ([-0-9.e]+)`).exec(vehicle)![1]);
const PAD = { lon: yamlValue('starbase_longitude'), lat: yamlValue('starbase_latitude') };
// Rounded value that tools/c126_egm2008_check.py compares its fit with.
const J2_ROUNDED = 1.08263e-3;
const EARTH_A = Number(/\nwgs84:\n  a:\n    value: ([0-9.]+)/.exec(readText('data/earth.yaml'))![1]);
const rasters = Object.fromEntries(
  Object.entries(meta.outputs).map(([k, o]) => [k, readTiff(readBin(o.file))]),
) as Record<'dem_egm2008' | 'wbm' | 'mask' | 'dem_wgs84_masked', Raster>;

// --------------------------------------------------------------- rules ----
function rule1(m: { datasets: Rec[]; downloads: Rec[] }, committed: string[]): string[] {
  const errs: string[] = [];
  const ids = new Set(m.datasets.map((d) => d.id as string));
  const pending = new Set<string>();
  for (const d of m.datasets) {
    if (d.id === 'not_done' || d.id === 'egm2008_reference_point') continue;
    const lic = d.licence as Rec | undefined;
    if (!lic) { errs.push(`${d.id}: no licence field`); continue; }
    if (lic.status !== 'confirmed' && lic.status !== '待查證') errs.push(`${d.id}: licence status ${lic.status}`);
    if (lic.status === 'confirmed' && !(typeof lic.read_at === 'string' && lic.read_at.length > 10)) errs.push(`${d.id}: confirmed without read_at`);
    if (lic.status === '待查證') pending.add(d.id as string);
  }
  for (const dl of m.downloads) {
    if (!/^https:\/\//.test(dl.url as string)) errs.push(`${dl.id}: not https`);
    if (!/^[0-9a-f]{64}$/.test(dl.sha256 as string)) errs.push(`${dl.id}: bad sha256`);
    if (!((dl.bytes as number) > 0)) errs.push(`${dl.id}: bad size`);
    if (!ids.has(dl.dataset as string)) errs.push(`${dl.id}: unknown dataset`);
  }
  // Committed files must come from confirmed datasets: nothing of BMNG, of
  // the EGM2008 coefficients, or derived from them (ruling 2).
  for (const f of committed) {
    if (/^bmng|world\.topo|\.gfc$|egm2008_check/i.test(f)) errs.push(`${f}: data of a 待查證 dataset committed`);
  }
  for (const d of m.datasets) {
    if (pending.has(d.id as string) && !/^nothing/.test(String(d.committed ?? ''))) errs.push(`${d.id}: 待查證 but commits something`);
  }
  return errs;
}

function rule2(outputs: typeof meta.outputs, files: { name: string; buf: Buffer }[]): string[] {
  const errs: string[] = [];
  for (const [k, o] of Object.entries(outputs)) {
    const f = files.find((x) => DIR + x.name === o.file);
    if (!f) { errs.push(`${k}: missing`); continue; }
    if (f.buf.length !== o.bytes) errs.push(`${k}: size`);
    if (sha(f.buf) !== o.sha256) errs.push(`${k}: sha256`);
  }
  const total = files.reduce((s, f) => s + f.buf.length, 0);
  if (total >= 1_000_000) errs.push(`folder holds ${total} bytes`);
  return errs;
}

function rule3(downloads: Rec[], ins: Record<string, string>[]): string[] {
  const errs: string[] = [];
  for (const inputs of ins) {
    for (const [file, h] of Object.entries(inputs)) {
      const dl = downloads.find((d) => d.file === file);
      if (!dl) errs.push(`${file}: not pinned`);
      else if (dl.sha256 !== h) errs.push(`${file}: sha differs from the pin`);
    }
  }
  return errs;
}

const ARCSEC = 1 / 3600;
function rule4(rs: Raster[], m: typeof meta, pad: { lon: number; lat: number }): string[] {
  const errs: string[] = [];
  const [first] = rs;
  for (const r of rs) {
    if (r.tie.join() !== first.tie.join() || r.scale.join() !== first.scale.join() || r.geokeys.get(1025) !== first.geokeys.get(1025)) errs.push('rasters differ in geotransform');
    if (r.geokeys.get(2048) !== 4326) errs.push('not EPSG:4326');
  }
  const [fr, fc] = lonLatToPixel(first, pad.lon, pad.lat);
  const row = Math.round(fr), col = Math.round(fc);
  if (row !== m.pad_pixel_row || col !== m.pad_pixel_col) errs.push(`pad maps to (${row}, ${col})`);
  if (Math.abs(fr - row) > 0.5 || Math.abs(fc - col) > 0.5) errs.push('pad further than half a pixel');
  const [clon, clat] = pixelCentre(first, m.pad_pixel_row, m.pad_pixel_col);
  if (Math.abs(clon - pad.lon) > ARCSEC || Math.abs(clat - pad.lat) > ARCSEC) errs.push('pad pixel centre further than 1 arcsecond');
  const src = m.source_tiles.find((t) => /N26/.test(t.file))!;
  if (src.raster_type !== first.geokeys.get(1025)) errs.push('pixel convention differs from the source tile');
  const off = m.pad_pixel_in_n26_tile;
  const expLon = src.tiepoint[3] + (off.col - m.pad_pixel_col - src.tiepoint[0]) * src.pixel_scale[0];
  const expLat = src.tiepoint[4] - (off.row - m.pad_pixel_row - src.tiepoint[1]) * src.pixel_scale[1];
  if (Math.abs(first.tie[3] - expLon) > 1e-9 || Math.abs(first.tie[4] - expLat) > 1e-9 || first.tie[0] !== 0 || first.tie[1] !== 0) errs.push('window tie point is not the source tile tie plus the offset');
  if (Math.abs(first.scale[0] - src.pixel_scale[0]) > 1e-15 || Math.abs(first.scale[1] - src.pixel_scale[1]) > 1e-15) errs.push('scale differs from the source tile');
  return errs;
}

function rule5(dem: Raster, wbm: Raster, m: typeof meta): string[] {
  const errs: string[] = [];
  const pr = m.pad_pixel_row, pc = m.pad_pixel_col;
  if (wbm.data[pr][pc] !== 0) errs.push('pad pixel is not land');
  let ocean = 0, east = 0, lo = Infinity, hi = -Infinity;
  for (let r = 0; r < dem.height; r++) for (let c = 0; c < dem.width; c++) {
    const w = wbm.data[r][c], h = dem.data[r][c];
    if (w === 1) { ocean++; if (c > pc) east++; if (h !== 0) errs.push(`ocean height ${h} at (${r}, ${c})`); }
    if (w === 0) { lo = Math.min(lo, h); hi = Math.max(hi, h); }
  }
  if (ocean === 0 || east / ocean < 0.9) errs.push(`ocean east of the pad: ${east}/${ocean}`);
  if (lo < -5 || hi > 20) errs.push(`land heights ${lo}..${hi}`);
  if (Math.abs(lo - m.stats.land_min_m) > 1e-5 || Math.abs(hi - m.stats.land_max_m) > 1e-5) errs.push('json land range differs');
  return errs.slice(0, 5);
}

function bilinearExcerpt(ex: typeof meta.egm2008_excerpt, lon: number, lat: number): number {
  if (ex.raster_type !== PIXEL_IS_POINT) throw new Error('excerpt convention');
  const fr = (ex.first_node_lat_deg - lat) / ex.node_spacing_deg[1];
  const fc = (lon - ex.first_node_lon_deg) / ex.node_spacing_deg[0];
  const r = Math.floor(fr), c = Math.floor(fc), tr = fr - r, tc = fc - c;
  const v = ex.values_m;
  if (r < 0 || c < 0 || r + 1 >= v.length || c + 1 >= v[0].length) throw new Error('outside the excerpt');
  return (1 - tr) * ((1 - tc) * v[r][c] + tc * v[r][c + 1]) + tr * ((1 - tc) * v[r + 1][c] + tc * v[r + 1][c + 1]);
}

function rule6(dem: Raster, mask: Raster, out: Raster, m: typeof meta, pad: { lon: number; lat: number }): string[] {
  const errs: string[] = [];
  for (let r = 0; r < dem.height; r++) for (let c = 0; c < dem.width; c++) {
    if (mask.data[r][c]) continue;
    const [lon, lat] = pixelCentre(dem, r, c);
    const h = dem.data[r][c] + bilinearExcerpt(m.egm2008_excerpt, lon, lat);
    if (Math.abs(out.data[r][c] - h) > 1e-4) { errs.push(`h - H != N at (${r}, ${c})`); if (errs.length > 4) return errs; }
  }
  if (Math.abs(bilinearExcerpt(m.egm2008_excerpt, pad.lon, pad.lat) - m.undulation_at_pad_m) > 1e-4) errs.push('N at the pad');
  return errs;
}

function metresPerDegree(a: number, invF: number, latDeg: number): [number, number] {
  const f = 1 / invF, e2 = f * (2 - f), p = (latDeg * Math.PI) / 180, s2 = Math.sin(p) ** 2;
  const M = (a * (1 - e2)) / (1 - e2 * s2) ** 1.5, N = a / Math.sqrt(1 - e2 * s2);
  return [(M * Math.PI) / 180, (N * Math.cos(p) * Math.PI) / 180];
}

function rule7(wbm: Raster, mask: Raster, out: Raster, m: typeof meta, pad: { lat: number }): string[] {
  const errs: string[] = [];
  const a0 = mask.geokeys.get(2057), f0 = mask.geokeys.get(2059);
  if (a0 === undefined || f0 === undefined) return ['raster declares no ellipsoid'];
  // a must equal the repository's WGS84 equatorial radius; 1/f is the value the
  // GLO-30 tiles declare (WGS 84, EPSG:4326), copied into the outputs.
  if (a0 !== EARTH_A || mask.geokeys.get(2048) !== 4326) errs.push(`ellipsoid a = ${a0} is not the repository's WGS84 radius`);
  const [my, mx] = metresPerDegree(a0, f0, pad.lat);
  const pr = m.pad_pixel_row, pc = m.pad_pixel_col, R = m.mask.radius_m, W = m.mask.ring_width_m;
  const ring: number[] = [];
  const d = (r: number, c: number) => Math.hypot((r - pr) * mask.scale[1] * my, (c - pc) * mask.scale[0] * mx);
  for (let r = 0; r < mask.height; r++) for (let c = 0; c < mask.width; c++) {
    const inside = d(r, c) < R ? 1 : 0;
    if (mask.data[r][c] !== inside) { errs.push(`mask wrong at (${r}, ${c})`); if (errs.length > 4) return errs; }
    if (d(r, c) >= R && d(r, c) < R + W && wbm.data[r][c] === 0) ring.push(out.data[r][c]);
  }
  ring.sort((x, y) => x - y);
  const med = ring.length % 2 ? ring[(ring.length - 1) / 2] : (ring[ring.length / 2 - 1] + ring[ring.length / 2]) / 2;
  if (Math.abs(med - m.mask.flat_height_m) > 1e-4) errs.push(`ring median ${med} vs ${m.mask.flat_height_m}`);
  for (let r = 0; r < mask.height; r++) for (let c = 0; c < mask.width; c++) {
    if (mask.data[r][c] && Math.abs(out.data[r][c] - m.mask.flat_height_m) > 1e-4) { errs.push(`masked pixel (${r}, ${c}) not flat`); return errs; }
  }
  return errs;
}

function rule8(ch: Check, j2Repo: number, m: { datasets: Rec[] }): string[] {
  const errs: string[] = [];
  if (ch.points.length !== 25) errs.push(`${ch.points.length} points`);
  for (const p of ch.points) if (Math.abs(p.n_grid_m - p.n_synthesis_m - p.difference_m) > 1e-9) errs.push('difference is not grid - synthesis');
  const mean = ch.points.reduce((s, p) => s + p.difference_m, 0) / ch.points.length;
  const resid = Math.max(...ch.points.map((p) => Math.abs(p.difference_m - mean)));
  const pad = ch.points.find((p) => Math.abs(p.lat_deg - PAD.lat) < 1e-9 && Math.abs(p.lon_deg - PAD.lon) < 1e-9);
  if (!pad) return [...errs, 'no point at the pad'];
  if (Math.abs(mean - ch.mean_difference_m) > 1e-9 || Math.abs(resid - ch.max_residual_after_mean_m) > 1e-9 || pad.difference_m !== ch.pad_difference_m) errs.push('committed summary differs from the points');
  if (resid > 0.03) errs.push(`lattice residual ${resid} m`);
  if (Math.abs(pad.difference_m - mean) > 0.03) errs.push('pad residual');
  if (Math.abs(ch.normal_field.J['2'] - j2Repo) > 5e-9) errs.push('J2 differs from vehicle.yaml');
  const ref = m.datasets.find((d) => d.id === 'egm2008_reference_point');
  if (Math.abs(mean) > 0.03 && !/【推導】|未解釋的系統差/.test(String(ref?.offset_flag ?? ''))) errs.push('offset exceeds 0.03 m without the flag');
  // Ruling 1: the zero-degree term computed from cited constants decides the
  // label. W0 is the IERS Conventions (2010) value cited in the manifest.
  const z = ch.zero_degree_term;
  if (!z) return [...errs, 'no zero-degree term computed'];
  const w0Cited = Number(/W0 = ([0-9.]+) m2 s-2/.exec(String(ref?.zero_degree ?? ''))?.[1]);
  if (z.w0_m2s2 !== w0Cited) errs.push(`W0 ${z.w0_m2s2} is not the value cited in the manifest (${w0Cited})`);
  const part = -(z.w0_m2s2 - z.u0_m2s2) / z.gamma_pad_ms2;
  if (Math.abs(part - z.w0_u0_part_m) > 1e-12) errs.push('W0 - U0 part is not -(W0 - U0)/gamma');
  const off = Math.max(Math.abs(mean - part), Math.abs(pad.difference_m - part));
  if (Math.abs(off - Math.max(Math.abs(z.mean_minus_expected_m), Math.abs(z.pad_minus_expected_m))) > 1e-9) errs.push('agreement differs from the points');
  const label = off <= 0.03 ? '【推導】' : '未解釋的系統差';
  if (z.label !== label) errs.push(`label ${z.label}, expected ${label}`);
  const flag = String(ref?.offset_flag ?? '');
  if (!flag.startsWith(label)) errs.push(`offset_flag does not start with ${label}`);
  if (label === '未解釋的系統差' && /absolute (value|agreement) (is )?verified/i.test(flag)) errs.push('absolute value claimed');
  return errs;
}

function rule9(sources: { path: string; text: string }[]): string[] {
  return sources.filter((s) => /reference\/c126|c126_terrain|glo30_starbase/.test(s.text)).map((s) => s.path);
}

// --------------------------------------------------------------- tests ----
const committedNames = readdirSync(root + DIR);
const committedFiles = committedNames.map((name) => ({ name, buf: readBin(DIR + name) }));
const walk = (dir: string): string[] =>
  readdirSync(root + dir).flatMap((n) => {
    const p = `${dir}/${n}`;
    if (n === 'node_modules' || n === 'pkg' || n === 'target') return [];
    return statSync(root + p).isDirectory() ? walk(p) : /\.(rs|ts|tsx|js|mjs)$/.test(n) ? [p] : [];
  });

describe('C126 part 1: Starbase terrain data pipeline', () => {
  it('1. manifest: licence fields, pinned https downloads, nothing committed from 待查證 data', () => {
    expect(rule1(manifest, committedNames)).toEqual([]);
    const bad = clone(manifest);
    delete bad.datasets[0].licence;
    expect(rule1(bad, committedNames).length).toBeGreaterThan(0);
    const bad2 = clone(manifest);
    (bad2.downloads[0] as Rec).sha256 = 'abc';
    expect(rule1(bad2, committedNames).length).toBeGreaterThan(0);
    expect(rule1(manifest, [...committedNames, 'world.topo.bathy.200401.tif']).length).toBeGreaterThan(0);
    expect(rule1(manifest, [...committedNames, 'egm2008_check.json']).length).toBeGreaterThan(0);
    const bad3 = clone(manifest);
    for (const d of bad3.datasets) if (d.id === 'egm2008_coefficients') d.committed = 'the synthesized check values';
    expect(rule1(bad3, committedNames).length).toBeGreaterThan(0);
  });

  it('2. committed rasters match the recorded size and SHA-256; folder under 1 MB', () => {
    expect(rule2(meta.outputs, committedFiles)).toEqual([]);
    const flipped = committedFiles.map((f) => {
      if (!/dem_egm2008/.test(f.name)) return f;
      const b = Buffer.from(f.buf); b[b.length - 1] ^= 1; return { name: f.name, buf: b };
    });
    expect(rule2(meta.outputs, flipped).length).toBeGreaterThan(0);
    expect(rule2(meta.outputs, [...committedFiles, { name: 'big.tif', buf: Buffer.alloc(1_000_000) }]).length).toBeGreaterThan(0);
  });

  it('3. tool inputs are the pinned downloads', () => {
    expect(rule3(manifest.downloads, check ? [meta.inputs, check.inputs] : [meta.inputs])).toEqual([]);
    expect(rule3(manifest.downloads, [{ ...meta.inputs, 'us_nga_egm08_25.tif': '0'.repeat(64) }]).length).toBeGreaterThan(0);
  });

  it('4. alignment: the pad lands on pixel (80, 80), within 1 arcsecond, read from the rasters', () => {
    const rs = Object.values(rasters);
    expect(rasters.dem_egm2008.geokeys.get(1025)).toBe(PIXEL_IS_POINT);
    expect(rule4(rs, meta, PAD)).toEqual([]);
    // Reading the PixelIsPoint rasters as PixelIsArea shifts the grid by half a pixel.
    const asArea = rs.map((r) => ({ ...r, geokeys: new Map(r.geokeys).set(1025, PIXEL_IS_AREA) }));
    expect(rule4(asArea, meta, PAD).length).toBeGreaterThan(0);
    // A tie point one pixel off.
    const shifted = rs.map((r) => ({ ...r, tie: r.tie.map((v, i) => (i === 3 ? v + r.scale[0] : v)) }));
    expect(rule4(shifted, meta, PAD).length).toBeGreaterThan(0);
    // A pad coordinate 1.5 arcseconds off.
    expect(rule4(rs, meta, { lon: PAD.lon + 1.5 * ARCSEC, lat: PAD.lat }).length).toBeGreaterThan(0);
  });

  it('5. geography: land pad, ocean to the east at height 0, plausible land heights', () => {
    expect(rule5(rasters.dem_egm2008, rasters.wbm, meta)).toEqual([]);
    const mirrored = { ...rasters.wbm, data: rasters.wbm.data.map((row) => [...row].reverse()) };
    expect(rule5(rasters.dem_egm2008, mirrored, meta).length).toBeGreaterThan(0);
    const ft = { ...rasters.dem_egm2008, data: rasters.dem_egm2008.data.map((row) => row.map((h) => h * 3.28084)) };
    expect(rule5(ft, rasters.wbm, meta).length).toBeGreaterThan(0);
  });

  it('6. datum: h - H = N from the committed EGM2008 grid excerpt', () => {
    expect(rule6(rasters.dem_egm2008, rasters.mask, rasters.dem_wgs84_masked, meta, PAD)).toEqual([]);
    const signFlip = { ...rasters.dem_wgs84_masked, data: rasters.dem_egm2008.data.map((row, r) => row.map((h, c) => {
      const [lon, lat] = pixelCentre(rasters.dem_egm2008, r, c);
      return h - bilinearExcerpt(meta.egm2008_excerpt, lon, lat);
    })) };
    expect(rule6(rasters.dem_egm2008, rasters.mask, signFlip, meta, PAD).length).toBeGreaterThan(0);
    const nearest = clone(meta);
    nearest.egm2008_excerpt.first_node_lat_deg += nearest.egm2008_excerpt.node_spacing_deg[1] / 2;
    expect(rule6(rasters.dem_egm2008, rasters.mask, rasters.dem_wgs84_masked, nearest, PAD).length).toBeGreaterThan(0);
  });

  it('7. structure mask: radius from the pad, flattened to the ring median', () => {
    expect(rule7(rasters.wbm, rasters.mask, rasters.dem_wgs84_masked, meta, PAD)).toEqual([]);
    const wider = { ...meta, mask: { ...meta.mask, radius_m: meta.mask.radius_m * 1.1 } };
    expect(rule7(rasters.wbm, rasters.mask, rasters.dem_wgs84_masked, wider, PAD).length).toBeGreaterThan(0);
    // Metres per degree of longitude without the cos(latitude) factor.
    expect(rule7(rasters.wbm, rasters.mask, rasters.dem_wgs84_masked, meta, { lat: 0 }).length).toBeGreaterThan(0);
    // A raster that declares another semi-major axis.
    const other = { ...rasters.mask, geokeys: new Map(rasters.mask.geokeys).set(2057, 6378136.3) };
    expect(rule7(rasters.wbm, other, rasters.dem_wgs84_masked, meta, PAD).length).toBeGreaterThan(0);
    const unflat = { ...rasters.dem_wgs84_masked, data: rasters.dem_wgs84_masked.data.map((row, r) => row.map((h, c) => (rasters.mask.data[r][c] ? h + 5 : h))) };
    expect(rule7(rasters.wbm, rasters.mask, unflat, meta, PAD).length).toBeGreaterThan(0);
  });

  it.skipIf(!HAVE_CHECK)(`8. independent reference: EGM2008 coefficients synthesis against the grid${HAVE_CHECK ? '' : ' — 略過（授權待查證）: egm2008_check.json is not committed'}`, () => {
    const check = JSON.parse(readFileSync(CHECK_PATH, 'utf8')) as Check;
    expect(rule8(check, J2_ROUNDED, manifest)).toEqual([]);
    const tilted = clone(check);
    tilted.points.forEach((p, i) => { p.difference_m += 0.01 * i; p.n_grid_m += 0.01 * i; });
    expect(rule8(tilted, J2_ROUNDED, manifest).length).toBeGreaterThan(0);
    expect(rule8(check, J2_ROUNDED * 1.001, manifest).length).toBeGreaterThan(0);
    const noFlag = clone(manifest);
    for (const d of noFlag.datasets) if (d.id === 'egm2008_reference_point') delete d.offset_flag;
    expect(rule8(check, J2_ROUNDED, noFlag).length).toBeGreaterThan(0);
    // Ruling 1 broken cases: a 【推導】 flag while the term misses by more than
    // 0.03 m (or the reverse), a W0 other than the cited one, no term at all.
    const z = check.zero_degree_term!;
    const otherFlag = clone(manifest);
    const wrongLabel = z.label === '【推導】' ? '未解釋的系統差' : '【推導】';
    for (const d of otherFlag.datasets) if (d.id === 'egm2008_reference_point') d.offset_flag = `${wrongLabel} test`;
    expect(rule8(check, J2_ROUNDED, otherFlag).length).toBeGreaterThan(0);
    const wrongW0 = clone(check);
    wrongW0.zero_degree_term!.w0_m2s2 += 0.88;
    expect(rule8(wrongW0, J2_ROUNDED, manifest).length).toBeGreaterThan(0);
    const noTerm = clone(check);
    delete noTerm.zero_degree_term;
    expect(rule8(noTerm, J2_ROUNDED, manifest).length).toBeGreaterThan(0);
    // Report the constant part (not a pass condition).
    console.info(`C126: EGM2008 grid - synthesis = ${check.mean_difference_m.toFixed(3)} m, expected from W0 - U0 ${z.w0_u0_part_m.toFixed(3)} m (${z.label}), shape residual ${check.max_residual_after_mean_m.toFixed(4)} m`);
  });

  if (!HAVE_CHECK) console.info(`C126 rule 8: 略過（授權待查證）. ${CHECK_PATH} is absent; it is not committed (ruling D-20-review-1, ruling 2). Not a pass.`);

  it('9. appearance only: no simulation source reads the C126 data', () => {
    const sources = [...walk('core/src'), ...walk('web/src')].map((path) => ({ path, text: readText(path) }));
    expect(sources.length).toBeGreaterThan(10);
    expect(rule9(sources)).toEqual([]);
    expect(rule9([{ path: 'x.ts', text: "fetch('data/reference/c126/glo30_starbase.json')" }]).length).toBe(1);
  });
});
