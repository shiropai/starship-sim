// C107, supervisor ruling 57: the flap ranges of the wind-tunnel analog met their stop conditions. The file is kept as a
// record and may not feed the simulator or its data.
// Pass: the file says it is not to be used and lists its stop conditions; no core, web or data file
// and no other test refers to it (the likeliest misuse is as a test threshold).
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const ROOT = resolve(__dirname, '../..');
const NAME = 'flap_ranges';
const FOLDERS = ['core/src', 'web/src', 'data', 'tests'];
const SELF = `c107_${NAME}_unused.test.ts`;
const TEXT = /\.(rs|ts|tsx|json|ya?ml)$/;

const files = (folder: string): string[] =>
  readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return name === 'pkg' ? [] : files(path);
    return TEXT.test(name) ? [path] : [];
  });

const users = (entries: readonly { path: string; text: string }[]): string[] =>
  entries.filter((e) => !e.path.endsWith(`${NAME}.json`) && !e.path.endsWith(SELF) && e.text.includes(NAME)).map((e) => e.path);

describe('C107 flap ranges are a record only', () => {
  it('the file is marked and keeps its stop conditions', () => {
    const record = JSON.parse(readFileSync(join(ROOT, `data/reference/c107/${NAME}.json`), 'utf8'));
    expect(record.use).toMatch(/^NOT TO BE USED/);
    expect(record.result.stop.length).toBeGreaterThan(0);
  });

  it('no simulator code, data or test refers to it', () => {
    const entries = FOLDERS.flatMap((f) => files(join(ROOT, f))).map((path) => ({ path, text: readFileSync(path, 'utf8') }));
    expect(entries.length).toBeGreaterThan(100);
    expect(users(entries)).toEqual([]);
  });

  it('a file that refers to it is found', () => {
    expect(users([{ path: 'core/src/aero/x.rs', text: 'include_str!("flap_ranges.json")' }])).toEqual(['core/src/aero/x.rs']);
    expect(users([{ path: 'tests/checkpoints/C107_x.rs', text: 'include_str!("flap_ranges.json")' }])).toEqual(['tests/checkpoints/C107_x.rs']);
  });
});
