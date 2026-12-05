/**
 * Vehicle configurations V2 / V3 (spec §16.7, C83).
 *
 * data/vehicle.yaml `configs` maps every vehicle role (heights, masses, engine
 * counts, engine thrusts) to a parameter path. A role keeps its parameter's
 * own status, so an unpublished value shows "--" and an unofficial or
 * simulated one is flagged. V2 (Block 2) is the default.
 */
import { parse } from 'yaml';
import vehicleYaml from '../../data/vehicle.yaml?raw';
import { lookup } from './data/audit';
import { auditWithContext } from './data/allData';

export type ConfigId = 'block2' | 'v3';
export const CONFIG_IDS: readonly ConfigId[] = ['block2', 'v3'];

export interface RoleValue {
  role: string;
  path: string;
  value: number | null;
  unit: string;
  status: string;
}

export interface VehicleConfig {
  id: ConfigId;
  label: string;
  flights: string[];
  engines: { sea_level: string; vacuum: string };
  roles: RoleValue[];
}

type Raw = { label: string; flights: string[]; engines: { sea_level: string; vacuum: string }; roles: Record<string, string> };

export function loadConfigs(doc: unknown = parse(vehicleYaml)): { default: ConfigId; configs: Record<ConfigId, VehicleConfig> } {
  const c = (doc as { configs: Record<string, unknown> }).configs;
  const out = {} as Record<ConfigId, VehicleConfig>;
  for (const id of CONFIG_IDS) {
    const raw = c[id] as Raw;
    out[id] = {
      id,
      label: raw.label,
      flights: raw.flights,
      engines: raw.engines,
      roles: Object.entries(raw.roles).map(([role, path]) => {
        const p = lookup(doc, path) as { value: number | null; unit: string; status: string } | undefined;
        if (!p || !('value' in p)) throw new Error(`config ${id}: role ${role} → unknown parameter ${path}`);
        return { role, path, value: p.value, unit: p.unit, status: p.status };
      }),
    };
  }
  return { default: c.default as ConfigId, configs: out };
}

const DOC = parse(vehicleYaml);
export const CONFIGS = loadConfigs(DOC);
export const DEFAULT_CONFIG: ConfigId = CONFIGS.default;

const FLAGGED = new Map(auditWithContext('vehicle.yaml').flagged.map((f) => [f.path, f.status]));

/** Roles of a configuration resting on unofficial or simulated data (spec §16.7 item 6). */
export function estimatedItems(id: ConfigId): { path: string; role: string; status: string }[] {
  return CONFIGS.configs[id].roles.filter((r) => FLAGGED.has(r.path)).map((r) => ({ path: r.path, role: r.role, status: FLAGGED.get(r.path)! }));
}

/** Roles with no value at all (unverified): shown as "--". */
export function missingItems(id: ConfigId): { path: string; role: string }[] {
  return CONFIGS.configs[id].roles.filter((r) => r.value === null).map((r) => ({ path: r.path, role: r.role }));
}
