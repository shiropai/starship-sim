// Helpers of the tests that check held-back readings (rulings 140 and 141). Such a test
// has "held-back" in its own file name, because it holds some of the readings too.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

type Rec = Record<string, unknown>;

/** The whole record: from its held-back file if the source file names one. */
export function whole<T extends Rec>(sourcePath: string, rec: T): T {
  const held = rec.held_back as { file: string } | undefined;
  return held ? (parse(readFileSync(join(dirname(sourcePath), held.file), 'utf8')) as T) : rec;
}

/** Runs a check and says only that it failed: the message must not print a reading. */
export function passes(check: () => void): boolean {
  try {
    check();
    return true;
  } catch {
    return false;
  }
}

/** `it` for checks of held-back readings. */
export const quietIt = (name: string, check: () => void) =>
  it(name, () => {
    expect(passes(check), 'a check of held-back data failed; no reading is printed, open the file only when its ruling allows it').toBe(true);
  });
