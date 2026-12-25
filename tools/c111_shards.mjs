// Seals the shares of the C111 calculation and joins them (ruling 103).
//   node tools/c111_shards.mjs seal  <raw> <out> <full commit id>
//   node tools/c111_shards.mjs join  <directory of sealed shares> <out directory>
// A share that is missing, repeated, cut off or from another commit,
// compiler, plan or input stops the joining: nothing is written then.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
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

function open(text, name) {
  const lines = text.split('\n');
  if (lines.pop() !== '' || lines.length < 2) throw new Error(`${name}: cut off`);
  const [head, end] = [JSON.parse(lines[0]), JSON.parse(lines[lines.length - 1])];
  const rows = lines.slice(1, -1);
  if (end.end !== true || end.rows !== sha256(rows.map((r) => `${r}\n`).join(''))) throw new Error(`${name}: cut off or changed`);
  return { name, head, rows };
}

/** Rows by base case, in the order they were written. */
function byBase(shares, count) {
  const groups = new Map();
  for (const { name, head, rows } of shares) {
    for (const row of rows) {
      const { base } = JSON.parse(row);
      if (!Number.isInteger(base) || base < 0 || base >= count || base % head.shares !== head.share) throw new Error(`${name}: base case ${base} does not belong here`);
      groups.set(base, [...(groups.get(base) ?? []), row]);
    }
  }
  const missing = Array.from({ length: count }, (_, i) => i).filter((i) => !groups.has(i));
  if (missing.length > 0) throw new Error(`${missing.length} base cases are missing, first ${missing[0]}`);
  return Array.from({ length: count }, (_, i) => groups.get(i)).flat();
}

/** `rows` does not depend on the number of shares; `manifest` says how many. */
export function joinShares(texts) {
  const shares = Object.entries(texts).map(([name, text]) => open(text, name)).sort((a, b) => a.head.share - b.head.share);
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
  const rows = `${[JSON.stringify(head), ...byBase(shares, head.count)].join('\n')}\n`;
  const manifest = { ...head, shares: first.head.shares, files: shares.map((s) => s.name), rows_sha256: sha256(rows) };
  return { rows, manifest: `${JSON.stringify(manifest, null, 2)}\n` };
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
  const names = readdirSync(from).filter((n) => n.endsWith('.jsonl')).sort();
  const { rows, manifest } = joinShares(Object.fromEntries(names.map((n) => [n, readFileSync(join(from, n), 'utf8')])));
  mkdirSync(to, { recursive: true });
  writeFileSync(join(to, 'rows.jsonl'), rows);
  return writeFileSync(join(to, 'manifest.json'), manifest);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
