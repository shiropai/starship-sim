// Seals the shares of the C111 calculation and joins them (ruling 103).
//   node tools/c111_shards.mjs seal  <raw> <out> <full commit id>
//   node tools/c111_shards.mjs join  <directory of sealed shares> <out directory>
// A share that is missing, repeated, cut off or from another commit,
// compiler, plan or input stops the joining: nothing is written then. Shares are read
// and the joined file is written piece by piece: one string holds 537 MB at most, and
// stage 2 has about 1.6 GB (ruling 157, section 2).
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { closeSync, mkdirSync, openSync, readFileSync, readSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

export const FLAG = '未審查、未驗證 (not reviewed, not validated)';
/** Files the formal cases read directly; `data` as a whole is pinned by its git tree. */
export const INPUTS = [
  'data/vehicle.yaml',
  'data/ascent.yaml',
  'data/reference/c107/ascent/starship_table.json',
  'data/reference/c111/low_speed.json',
  'data/reference/c111/stack_mass.json',
  'data/reference/c111/control_inputs.yaml',
  'data/reference/tm2008_table2_70_71.yaml',
  'data/reference/webcast/f7_ascent_commands.json',
  'data/reference/webcast/f7_ascent_overlay.json',
  'data/reports/c112_ship_dry_mass_range.json',
];
const COMMIT = /^[0-9a-f]{40}$/;

export const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

/** Text of a sealed share: a head with the origin, the rows, and an end line. */
export function seal(raw, origin) {
  if (!COMMIT.test(origin.commit)) throw new Error(`not a full commit id: ${origin.commit}`);
  const at = raw.indexOf('\n');
  if (at < 0 || !raw.endsWith('\n')) throw new Error('the raw share is cut off');
  const head = { flag: FLAG, ...origin, ...JSON.parse(raw.slice(0, at)) };
  const rows = raw.slice(at + 1);
  return `${JSON.stringify(head)}\n${rows}${JSON.stringify({ end: true, rows: sha256(rows) })}\n`;
}

/** Bytes read at once; 80 shares are open at the same time. */
const PIECE = 1 << 20;

/** The lines of a file as bytes, each with its line end; never the whole file at once. */
export function* linesOfFile(path) {
  const file = openSync(path, 'r');
  try {
    let rest = Buffer.alloc(0);
    for (;;) {
      const piece = Buffer.allocUnsafe(PIECE);
      const size = readSync(file, piece, 0, PIECE, null);
      if (size === 0) break;
      const all = Buffer.concat([rest, piece.subarray(0, size)]);
      let from = 0;
      for (let at = all.indexOf(10); at >= 0; at = all.indexOf(10, from)) {
        yield all.subarray(from, at + 1);
        from = at + 1;
      }
      rest = all.subarray(from);
    }
    if (rest.length > 0) yield rest;
  } finally {
    closeSync(file);
  }
}

/** A sealed share read once from end to end: its head, and how many rows each base case has. */
function examine({ name, lines }) {
  const hash = createHash('sha256');
  const runs = [];
  let [head, last] = [null, null];
  const take = (row) => {
    hash.update(row);
    const { base } = JSON.parse(row);
    if (!Number.isInteger(base) || base < 0 || base >= head.count || base % head.shares !== head.share) throw new Error(`${name}: base case ${base} does not belong here`);
    const run = runs.at(-1);
    if (run?.base === base) run.rows += 1;
    else if (run && run.base > base) throw new Error(`${name}: base case ${base} is out of order`);
    else runs.push({ base, rows: 1 });
  };
  for (const line of lines()) {
    if (line.at(-1) !== 10) throw new Error(`${name}: cut off`);
    if (head === null) head = JSON.parse(line);
    else {
      if (last !== null) take(last);
      last = line;
    }
  }
  const end = last && JSON.parse(last);
  if (end?.end !== true || end.rows !== hash.digest('hex')) throw new Error(`${name}: cut off or changed`);
  return { name, head, runs, lines };
}

/** The bytes of a share's rows, base case after base case. */
function* rowsByBase({ runs, lines }) {
  const all = lines();
  all.next();
  for (const { base, rows } of runs) {
    for (let i = 0; i < rows; i += 1) yield { base, row: all.next().value };
  }
}

/**
 * Joins `sources` ({ name, lines }, `lines` starts from the first line every time) and
 * hands the joined file to `write` piece by piece; returns the manifest. Nothing is written
 * before every share was read and found whole. The joined rows do not depend on the number
 * of shares; the manifest says how many.
 */
export function joinSources(sources, write) {
  const shares = sources.map(examine).sort((a, b) => a.head.share - b.head.share);
  if (shares.length === 0) throw new Error('no shares');
  const origin = ({ share: _, shares: __, ...rest }) => rest;
  const [first] = shares;
  const same = JSON.stringify([origin(first.head), first.head.shares]);
  for (const { name, head } of shares) {
    if (JSON.stringify([origin(head), head.shares]) !== same) throw new Error(`${name}: another commit, compiler, plan, input or number of shares`);
  }
  const numbers = shares.map((s) => s.head.share);
  if (numbers.length !== first.head.shares || numbers.some((n, i) => n !== i)) throw new Error(`shares ${numbers.join(', ')} of ${first.head.shares}`);
  const head = origin(first.head);
  const there = new Set(shares.flatMap((s) => s.runs.map((r) => r.base)));
  const missing = Array.from({ length: head.count }, (_, i) => i).filter((i) => !there.has(i));
  if (missing.length > 0) throw new Error(`${missing.length} base cases are missing, first ${missing[0]}`);
  const hash = createHash('sha256');
  const put = (bytes) => { hash.update(bytes); write(bytes); };
  put(Buffer.from(`${JSON.stringify(head)}\n`));
  const open = shares.map((s) => { const rows = rowsByBase(s); return { rows, next: rows.next().value }; });
  for (let base = 0; base < head.count; base += 1) {
    const share = open[base % shares.length];
    for (; share.next?.base === base; share.next = share.rows.next().value) put(share.next.row);
  }
  const manifest = { ...head, shares: first.head.shares, files: shares.map((s) => s.name), rows_sha256: hash.digest('hex') };
  return `${JSON.stringify(manifest, null, 2)}\n`;
}

/** The same with the shares as texts by name. */
export function joinShares(texts) {
  const pieces = [];
  const sources = Object.entries(texts).map(([name, text]) => ({ name, lines: () => (text.match(/[^\n]*\n|[^\n]+$/g) ?? []).map((l) => Buffer.from(l)).values() }));
  const manifest = joinSources(sources, (bytes) => pieces.push(bytes));
  return { rows: Buffer.concat(pieces).toString(), manifest };
}

/** Joins the sealed shares of a directory into `rows.jsonl` and `manifest.json` of another. */
export function joinDirectory(from, to) {
  const names = readdirSync(from).filter((n) => n.endsWith('.jsonl')).sort();
  const target = join(to, 'rows.jsonl');
  let file = null;
  const write = (bytes) => {
    if (file === null) {
      mkdirSync(to, { recursive: true });
      file = openSync(target, 'wx');
    }
    writeFileSync(file, bytes);
  };
  const manifest = joinSources(names.map((name) => ({ name, lines: () => linesOfFile(join(from, name)) })), write);
  closeSync(file);
  writeFileSync(join(to, 'manifest.json'), manifest);
}

function originOf(commit) {
  const git = (...args) => execFileSync('git', args, { encoding: 'utf8' }).trim();
  if (git('rev-parse', 'HEAD') !== commit) throw new Error('the checked-out commit is another one');
  if (git('status', '--porcelain', '--untracked-files=no') !== '') throw new Error('tracked files were changed');
  return { commit, rustc: execFileSync('rustc', ['--version', '--verbose'], { encoding: 'utf8' }).trim(), data_tree: git('rev-parse', 'HEAD:data'), inputs: Object.fromEntries(INPUTS.map((p) => [p, sha256(readFileSync(p))])) };
}

function main([command, from, to, commit]) {
  if (command === 'seal') return writeFileSync(to, seal(readFileSync(from, 'utf8'), originOf(commit)));
  if (command !== 'join') throw new Error('seal or join');
  return joinDirectory(from, to);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
