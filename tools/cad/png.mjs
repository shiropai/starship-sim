// C122: read the 8-bit pictures that tools/models/pictures.py writes (grey or RGB, every
// row stored as the difference to the one above), and compare two of them.
// Usage: node tools/cad/png.mjs NEW.png COMMITTED.png; exits 1 if they differ.
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';

/** One step of 255 in a pixel is rounding. Pictures made with rays may differ more where a
 * ray just misses an edge: on average MEAN_STEPS, and more than FAR_STEPS in FAR_SHARE of them. */
const MEAN_STEPS = 0.25;
const FAR_STEPS = 8;
const FAR_SHARE = 0.001;

export function readPng(bytes) {
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const parts = [];
  let head;
  for (let at = 8; at < bytes.length; at += 12 + dv.getUint32(at)) {
    const kind = String.fromCharCode(...bytes.subarray(at + 4, at + 8));
    const body = bytes.subarray(at + 8, at + 8 + dv.getUint32(at));
    if (kind === 'IHDR') head = { width: dv.getUint32(at + 8), height: dv.getUint32(at + 12), depth: body[8], colour: body[9] };
    if (kind === 'IDAT') parts.push(body);
  }
  if (head?.depth !== 8 || ![0, 2].includes(head.colour)) throw new Error('not an 8-bit grey or RGB picture');
  const channels = head.colour === 0 ? 1 : 3;
  const row = head.width * channels;
  const raw = inflateSync(Buffer.concat(parts));
  const data = new Uint8Array(row * head.height);
  for (let y = 0; y < head.height; y++) {
    if (raw[y * (row + 1)] !== 2) throw new Error('a row is stored in another way');
    for (let i = 0; i < row; i++) data[y * row + i] = raw[y * (row + 1) + 1 + i] + (y ? data[(y - 1) * row + i] : 0);
  }
  return { width: head.width, height: head.height, channels, data };
}

/** What differs between two pictures; empty if they are the same. `rays`: made with rays. */
export function pictureDifferences(a, b, rays) {
  for (const k of ['width', 'height', 'channels']) if (a[k] !== b[k]) return [`${k} ${a[k]} vs ${b[k]}`];
  let [total, far, most] = [0, 0, 0];
  for (let i = 0; i < a.data.length; i++) {
    const d = Math.abs(a.data[i] - b.data[i]);
    total += d;
    most = Math.max(most, d);
    if (d > FAR_STEPS) far++;
  }
  const errs = [];
  if (total / a.data.length > MEAN_STEPS) errs.push(`on average ${(total / a.data.length).toFixed(3)} steps`);
  if (rays ? far / a.data.length > FAR_SHARE : most > 1) errs.push(`${far} values by more than ${FAR_STEPS} steps, at most ${most}`);
  return errs;
}

if (/(^|[\\/])png(\.mjs)?$/.test(process.argv[1] ?? '')) {
  const [a, b] = process.argv.slice(2).map((f) => readPng(new Uint8Array(readFileSync(f))));
  const errs = pictureDifferences(a, b, /_ao\.png$/.test(process.argv[3]));
  console.log(`${process.argv[3]}: ${errs.length ? `differs: ${errs.join('; ')}` : 'same picture'}`);
  process.exit(errs.length ? 1 : 0);
}
