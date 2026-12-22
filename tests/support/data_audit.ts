// Audit a data file with every other data file as context (C94: dependency
// chains cross files, e.g. ascent.yaml and entry.yaml rest on vehicle.yaml).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parse } from 'yaml';
import { auditParams, type AuditResult } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
/** Every parameter file under data/ (C94: C73 used to scan vehicle.yaml only for the secondary list). */
export const DATA_FILES = ['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties', 'aero_analogs', 'earth'];
const cache = new Map<string, unknown>();
export function dataDoc(f: string): unknown {
  if (!cache.has(f)) cache.set(f, parse(readFileSync(`${root}data/${f}.yaml`, 'utf8')));
  return cache.get(f);
}
export function auditDataFile(f: string, doc: unknown = dataDoc(f)): AuditResult {
  return auditParams(doc, Object.fromEntries(DATA_FILES.filter((o) => o !== f).map((o) => [`${o}.yaml`, dataDoc(o)])));
}
