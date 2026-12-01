/**
 * Data audit for vehicle.yaml (spec §1 data rule, checkpoint C03).
 *
 * A parameter is any object with a `value` key. Rules:
 *  - status ∈ {sourced, design, unverified, calibrated}
 *  - sourced → numeric value and ≥1 source id that exists in `sources` with an http(s) URL
 *  - calibrated (spec §13.5) → numeric value fitted by the model to sourced
 *    targets; `sources` lists those targets (≥1). Never counts as sourced.
 *    It must also carry `assumptions` (C58): a non-empty list of
 *    {text, depends_on: [paths of parameters in this file]} stating what the
 *    derived number rests on.
 *  - value null → status must be unverified
 *  - every cited source id must exist
 *  - no bare numbers anywhere outside a parameter object (no unlabelled data)
 */
export type Status = 'sourced' | 'design' | 'unverified' | 'calibrated';
const STATUSES: ReadonlySet<string> = new Set(['sourced', 'design', 'unverified', 'calibrated']);
const SKIP_TOP = new Set(['meta', 'sources']);

export interface AuditResult {
  errors: string[];
  counts: Record<Status, number>;
}

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);

/** Value at a dotted path, or undefined. */
export function lookup(doc: unknown, path: string): unknown {
  let v: unknown = doc;
  for (const k of path.split('.')) {
    if (!isObj(v)) return undefined;
    v = v[k];
  }
  return v;
}

export function auditParams(doc: unknown): AuditResult {
  const errors: string[] = [];
  const counts: Record<Status, number> = { sourced: 0, design: 0, unverified: 0, calibrated: 0 };
  if (!isObj(doc)) return { errors: ['document is not a mapping'], counts };

  const sources = isObj(doc.sources) ? doc.sources : {};
  for (const [id, s] of Object.entries(sources)) {
    const url = isObj(s) ? s.url : undefined;
    if (typeof url !== 'string' || !/^https?:\/\//.test(url)) errors.push(`sources.${id}: missing http(s) url`);
  }
  const knownSource = (id: unknown) => typeof id === 'string' && id in sources;

  const checkSourceList = (path: string, list: unknown) => {
    if (list === undefined) return [];
    if (!Array.isArray(list)) {
      errors.push(`${path}.sources: must be a list`);
      return [];
    }
    for (const id of list) if (!knownSource(id)) errors.push(`${path}: unknown source id ${String(id)}`);
    return list;
  };

  const walk = (node: unknown, path: string) => {
    if (typeof node === 'number') {
      errors.push(`${path}: bare number ${node} without value/status/sources`);
      return;
    }
    if (Array.isArray(node)) {
      node.forEach((n, i) => walk(n, `${path}[${i}]`));
      return;
    }
    if (!isObj(node)) return;

    if ('value' in node) {
      const { value, status, unit } = node;
      if (!(typeof value === 'number' && Number.isFinite(value)) && value !== null) {
        errors.push(`${path}: value must be a finite number or null`);
      }
      if (typeof unit !== 'string' || unit.length === 0) errors.push(`${path}: missing unit`);
      if (typeof status !== 'string' || !STATUSES.has(status)) {
        errors.push(`${path}: status must be sourced, design, unverified or calibrated`);
        return;
      }
      counts[status as Status]++;
      const list = checkSourceList(path, node.sources);
      if (status === 'sourced') {
        if (value === null) errors.push(`${path}: sourced parameter has no value`);
        if (list.length === 0) errors.push(`${path}: sourced parameter has no source`);
      }
      if (status === 'calibrated') {
        if (value === null) errors.push(`${path}: calibrated parameter has no value`);
        if (list.length === 0) errors.push(`${path}: calibrated parameter names no sourced target`);
        const asm = node.assumptions;
        if (!Array.isArray(asm) || asm.length === 0) {
          errors.push(`${path}: calibrated parameter states no assumptions`);
        } else {
          asm.forEach((a, i) => {
            if (!isObj(a) || typeof a.text !== 'string' || a.text.length === 0) {
              errors.push(`${path}.assumptions[${i}]: missing text`);
              return;
            }
            const deps = a.depends_on;
            if (!Array.isArray(deps) || deps.length === 0) {
              errors.push(`${path}.assumptions[${i}]: depends_on must list parameter paths`);
              return;
            }
            for (const d of deps) {
              const target = typeof d === 'string' ? lookup(doc, d) : undefined;
              if (!isObj(target) || !('value' in target)) errors.push(`${path}.assumptions[${i}]: unknown parameter ${String(d)}`);
            }
          });
        }
      }
      if (value === null && status !== 'unverified') errors.push(`${path}: null value must be unverified`);
      for (const [k, v] of Object.entries(node)) {
        if (!['value', 'unit', 'status', 'sources', 'note', 'assumptions'].includes(k)) walk(v, `${path}.${k}`);
      }
      return;
    }
    if ('sources' in node) checkSourceList(path, node.sources);
    for (const [k, v] of Object.entries(node)) {
      if (k === 'sources') continue;
      walk(v, path ? `${path}.${k}` : k);
    }
  };

  for (const [k, v] of Object.entries(doc)) {
    if (!SKIP_TOP.has(k)) walk(v, k);
  }
  return { errors, counts };
}
