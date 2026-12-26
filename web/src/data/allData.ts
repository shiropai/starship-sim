/**
 * Every parameter file under data/, keyed by file name, so the page audits a
 * file with the others as context (review 17 R17-1: config.ts and
 * EnginePanel.tsx used the single-file audit, which misses dependencies that
 * cross files). Same set as tests/support/data_audit.ts DATA_FILES, checked by
 * tests/lint/data_docs_sync.test.ts (D-32).
 */
import { parse } from 'yaml';
import { auditParams, type AuditResult } from './audit';
import vehicle from '../../../data/vehicle.yaml?raw';
import entry from '../../../data/entry.yaml?raw';
import ascent from '../../../data/ascent.yaml?raw';
import tower from '../../../data/tower.yaml?raw';
import sensors from '../../../data/sensors.yaml?raw';
import fluid from '../../../data/fluid_properties.yaml?raw';
import aeroAnalogs from '../../../data/aero_analogs.yaml?raw';
import earth from '../../../data/earth.yaml?raw';

export const DATA_DOCS: Record<string, unknown> = {
  'vehicle.yaml': parse(vehicle),
  'entry.yaml': parse(entry),
  'ascent.yaml': parse(ascent),
  'tower.yaml': parse(tower),
  'sensors.yaml': parse(sensors),
  'fluid_properties.yaml': parse(fluid),
  'aero_analogs.yaml': parse(aeroAnalogs),
  'earth.yaml': parse(earth),
};

/** Audit one data file with all others as context. */
export function auditWithContext(file: string): AuditResult {
  return auditParams(DATA_DOCS[file], Object.fromEntries(Object.entries(DATA_DOCS).filter(([k]) => k !== file)));
}
