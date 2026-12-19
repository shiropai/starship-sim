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
 *  - C73 (spec §16.1, first principle): kind ∈ {physical, numerical} on every
 *    parameter. A physical quantity may only be sourced, calibrated, derived
 *    (formula + derived_from, every input physical and sourced/derived) or
 *    unverified; physical + design is a first-principle violation. An
 *    unverified parameter may keep its former number as `placeholder`; the
 *    simulator never reads it (C73 lint), only mechanics-regression tests of
 *    checkpoints marked 待補依據 do.
 *  - secondaryOnly: sourced values whose every source is kind: secondary
 *    (spec §16.3 C73; quoted by C62).
 *  - analog (spec rev 205): a value taken from another engine or system. Needs
 *    sources, reference_system, pages and similarity (why the reference is
 *    comparable); never counts as sourced.
 *  - C86 (spec §16.1 rule 7): unofficial (non-official source: needs sources
 *    with a URL, `retrieved` date and `search_log`) and simulated (computed
 *    by this project: needs `method`, `derived_from`, `search_log`). Both may
 *    be used by the program but are flagged; anything calibrated or derived
 *    from them (transitively) is flagged too (`flagged`).
 */
export type Status = 'sourced' | 'design' | 'unverified' | 'calibrated' | 'derived' | 'analog' | 'unofficial' | 'simulated';
const STATUSES: ReadonlySet<string> = new Set(['sourced', 'design', 'unverified', 'calibrated', 'derived', 'analog', 'unofficial', 'simulated']);
const KINDS: ReadonlySet<string> = new Set(['physical', 'numerical']);
const SKIP_TOP = new Set(['meta', 'sources']);

export interface AuditResult {
  errors: string[];
  counts: Record<Status, number>;
  /** First-principle violations (C73): physical quantities without a physical basis. */
  violations: string[];
  /** Sourced values backed only by secondary sources (C73 list, used by C62). */
  secondaryOnly: string[];
  /**
   * Review 4 R4-2: calibrated/derived parameters resting on an unverified
   * input. Each must name `pending_checkpoints` (all 待補依據, checked by C73).
   */
  restsOnUnverified: { path: string; inputs: string[]; pending: string[] }[];
  /** C86: unofficial/simulated values and everything resting on them. */
  flagged: { path: string; status: string; via: string[] }[];
  /** Review R5-1: search logs shared word for word by several values. */
  warnings: string[];
}

type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);

/** Value at a dotted path (array elements as `a[3].b` or `a.3.b`), or undefined. */
export function lookup(doc: unknown, path: string): unknown {
  let v: unknown = doc;
  for (const k of path.replace(/\[(\d+)\]/g, '.$1').split('.')) {
    if (Array.isArray(v) && /^\d+$/.test(k)) {
      v = v[Number(k)];
      continue;
    }
    if (!isObj(v)) return undefined;
    v = v[k];
  }
  return v;
}

/** Only these source kinds count as a primary basis (re-audit #21: unofficial,
 * missing or any other kind — including a cited primary not yet read — does not). */
const PRIMARY: ReadonlySet<unknown> = new Set(['primary', 'standard']);
const notPrimary = (k: unknown) => !PRIMARY.has(k);

/** Basis of an instrument (sensors[N].basis, re-audit #23): a product choice of
 * the simulator, or a sourced / unofficial / analog statement that such an
 * instrument exists. */
const BASIS_STATUSES: ReadonlySet<string> = new Set(['product_choice', 'sourced', 'unofficial', 'analog']);

/**
 * Audit one data file. `context` maps the other data files' names (e.g.
 * "vehicle.yaml") to their documents. A dependency path may name its file
 * ("vehicle.yaml:raptor.raptor2.dry_mass"); a path without a file name is
 * looked up in `doc` and every context file and must be found in exactly one
 * of them (re-audit #22: an ambiguous path is an error).
 */
export function auditParams(doc: unknown, context: Record<string, unknown> = {}): AuditResult {
  const errors: string[] = [];
  const counts: Record<Status, number> = { sourced: 0, design: 0, unverified: 0, calibrated: 0, derived: 0, analog: 0, unofficial: 0, simulated: 0 };
  const violations: string[] = [];
  const secondaryOnly: string[] = [];
  const restsOnUnverified: AuditResult['restsOnUnverified'] = [];
  const flagged: AuditResult['flagged'] = [];
  const warnings: string[] = [];
  const logs = new Map<string, string[]>();
  if (!isObj(doc)) return { errors: ['document is not a mapping'], counts, violations, secondaryOnly, restsOnUnverified, flagged, warnings };

  const sources = isObj(doc.sources) ? doc.sources : {};
  for (const [id, s] of Object.entries(sources)) {
    const url = isObj(s) ? s.url : undefined;
    if (typeof url !== 'string' || !/^https?:\/\//.test(url)) errors.push(`sources.${id}: missing http(s) url`);
  }
  const knownSource = (id: unknown) => typeof id === 'string' && id in sources;
  const ambiguous = new Set<string>();
  const resolve = (path: string): unknown => {
    const m = /^([\w.-]+\.yaml):(.+)$/.exec(path);
    if (m) return m[1] in context ? lookup(context[m[1]], m[2]) : undefined;
    const hits = [lookup(doc, path), ...Object.values(context).map((c) => lookup(c, path))].filter((t) => t !== undefined);
    if (hits.length > 1) ambiguous.add(path);
    return hits[0];
  };
  const depsOf = (n: Obj): unknown[] => {
    const next: unknown[] = [];
    if (Array.isArray(n.derived_from)) next.push(...n.derived_from);
    if (Array.isArray(n.depends_on)) next.push(...n.depends_on);
    if (typeof n.analog_of === 'string') next.push(n.analog_of);
    if (Array.isArray(n.assumptions)) n.assumptions.forEach((a) => isObj(a) && Array.isArray(a.depends_on) && next.push(...a.depends_on));
    return next;
  };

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
        errors.push(`${path}: status must be sourced, design, unverified, calibrated, derived, analog, unofficial or simulated`);
        return;
      }
      counts[status as Status]++;
      const kind = node.kind;
      if (typeof kind !== 'string' || !KINDS.has(kind)) errors.push(`${path}: kind must be physical or numerical`);
      if (kind === 'physical' && status === 'design') violations.push(`${path}: physical quantity marked design (needs a source or a derivation)`);
      // Review 4 R4-3: a numerical setting needs convergence/stability (or, for a
      // tolerance, measurement-uncertainty) evidence, or "pending C82".
      if (kind === 'numerical' && status === 'design' && (typeof node.evidence !== 'string' || node.evidence.length === 0))
        errors.push(`${path}: numerical design setting has no evidence`);
      const need = (f: string) => {
        if (typeof node[f] !== 'string' || (node[f] as string).length === 0) errors.push(`${path}: ${status} parameter states no ${f}`);
      };
      // Review R5-1: "truly not found" needs an actual search, logged per value.
      if (typeof node.search_log === 'string') {
        if (/not yet searched|未查|to be searched|TODO/i.test(node.search_log)) errors.push(`${path}: search_log admits a source was not searched`);
        logs.set(node.search_log, [...(logs.get(node.search_log) ?? []), path]);
      }
      if (status === 'unofficial') {
        if (value === null) errors.push(`${path}: unofficial parameter has no value`);
        if (!Array.isArray(node.sources) || node.sources.length === 0) errors.push(`${path}: unofficial parameter has no source URL`);
        need('retrieved');
        need('search_log');
      }
      if (status === 'simulated') {
        if (value === null) errors.push(`${path}: simulated parameter has no value`);
        need('method');
        need('search_log');
        // C85 (spec §16.7 item 4): uncertainty and the replacement target.
        need('uncertainty');
        need('replace_with');
        if (!Array.isArray(node.derived_from) || node.derived_from.length === 0) errors.push(`${path}: simulated parameter lists no derived_from inputs`);
      }
      // C94: every dependency must exist (derived_from, depends_on, analog_of, assumptions).
      // derived_from of a derived value and assumptions of a calibrated one
      // are reported below with their own wording; everything else here
      // (re-audit #19: depends_on and analog_of of derived/calibrated were skipped).
      const ownWording = new Set<unknown>([
        ...(status === 'derived' && Array.isArray(node.derived_from) ? node.derived_from : []),
        ...(status === 'calibrated' && Array.isArray(node.assumptions) ? node.assumptions.flatMap((a) => (isObj(a) && Array.isArray(a.depends_on) ? a.depends_on : [])) : []),
      ]);
      for (const d of depsOf(node)) {
        if (ownWording.has(d)) continue;
        const t = typeof d === 'string' ? resolve(d) : undefined;
        if (!isObj(t) || !('value' in t)) errors.push(`${path}: unknown input ${String(d)}`);
      }
      // Flag inheritance (rule 7, C94): any value resting, through any chain
      // of dependencies in any data file, on an unofficial/simulated input.
      // An unofficial value is itself a root; a simulated one is flagged and
      // also records what it rests on.
      if (status !== 'unverified') {
        const via: string[] = [];
        const seen = new Set<string>();
        const up = (n: Obj) => {
          for (const d of depsOf(n)) {
            if (typeof d !== 'string' || seen.has(d)) continue;
            seen.add(d);
            const t = resolve(d);
            if (!isObj(t)) continue;
            if (t.status === 'unofficial' || t.status === 'simulated') via.push(d);
            up(t);
          }
        };
        up(node);
        if (status === 'unofficial' || status === 'simulated') flagged.push({ path, status, via });
        else if (via.length > 0) flagged.push({ path, status: `${status} (inherits)`, via });
      }
      if (status === 'calibrated' || status === 'derived') {
        // Re-audit #20: every kind of dependency (derived_from, depends_on, analog_of, assumptions).
        const deps = new Set<string>();
        depsOf(node).forEach((d) => typeof d === 'string' && deps.add(d));
        // Transitive: an input that is itself calibrated/derived passes on its own unverified inputs.
        const bad: string[] = [];
        const seen = new Set<string>();
        const visit = (d: string) => {
          if (seen.has(d)) return;
          seen.add(d);
          const t = resolve(d);
          if (!isObj(t)) return;
          if (t.status === 'unverified') bad.push(d);
          depsOf(t).forEach((n) => typeof n === 'string' && visit(n));
        };
        deps.forEach(visit);
        if (bad.length > 0) {
          const pending = Array.isArray(node.pending_checkpoints) ? node.pending_checkpoints.map(String) : [];
          restsOnUnverified.push({ path, inputs: bad, pending });
          if (pending.length === 0) violations.push(`${path}: rests on unverified input(s) ${bad.join(', ')} and names no pending_checkpoints`);
        }
      }
      if ('placeholder' in node) {
        if (status !== 'unverified') errors.push(`${path}: placeholder only allowed on unverified parameters`);
        if (typeof node.placeholder !== 'number') errors.push(`${path}: placeholder must be a number`);
      }
      if (status === 'analog') {
        if (value === null) errors.push(`${path}: analog parameter has no value`);
        if (!Array.isArray(node.sources) || node.sources.length === 0) errors.push(`${path}: analog parameter has no source`);
        for (const f of ['reference_system', 'pages', 'similarity'])
          if (typeof node[f] !== 'string' || (node[f] as string).length === 0) errors.push(`${path}: analog parameter states no ${f}`);
      }
      if (status === 'derived') {
        if (value === null) errors.push(`${path}: derived parameter has no value`);
        if (typeof node.formula !== 'string' || node.formula.length === 0) errors.push(`${path}: derived parameter states no formula`);
        const from = node.derived_from;
        if (!Array.isArray(from) || from.length === 0) errors.push(`${path}: derived parameter lists no derived_from inputs`);
        else for (const d of from) {
          const t = typeof d === 'string' ? resolve(d) : undefined;
          if (!isObj(t) || !('value' in t)) errors.push(`${path}: unknown input ${String(d)}`);
          else if (t.kind === 'physical' && t.status !== 'sourced' && t.status !== 'derived')
            violations.push(`${path}: derived from ${String(d)}, which is ${String(t.status)}`);
        }
      }
      const list = checkSourceList(path, node.sources);
      if (status === 'sourced') {
        if (value === null) errors.push(`${path}: sourced parameter has no value`);
        if (list.length === 0) errors.push(`${path}: sourced parameter has no source`);
        const kinds = list.map((id) => (isObj(sources[id as string]) ? (sources[id as string] as Obj).kind : undefined));
        if (list.length > 0 && kinds.every(notPrimary)) secondaryOnly.push(path);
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
              const target = typeof d === 'string' ? resolve(d) : undefined;
              if (!isObj(target) || !('value' in target)) errors.push(`${path}.assumptions[${i}]: unknown parameter ${String(d)}`);
            }
          });
        }
      }
      if (value === null && status !== 'unverified') errors.push(`${path}: null value must be unverified`);
      for (const [k, v] of Object.entries(node)) {
        if (!['value', 'unit', 'status', 'sources', 'note', 'assumptions', 'kind', 'placeholder', 'formula', 'derived_from', 'calibrated_against', 'analog_of', 'reference_system', 'pages', 'similarity', 'evidence', 'pending_checkpoints', 'retrieved', 'search_log', 'method', 'uncertainty', 'replaces', 'replace_with', 'depends_on'].includes(k)) walk(v, `${path}.${k}`);
      }
      return;
    }
    if (isObj(node.basis) && !('value' in node.basis)) {
      const b = node.basis;
      const bp = path ? `${path}.basis` : 'basis';
      if (typeof b.status !== 'string' || !BASIS_STATUSES.has(b.status)) errors.push(`${bp}: status must be product_choice, sourced, unofficial or analog`);
      if (typeof b.note !== 'string' || b.note.length === 0) errors.push(`${bp}: states no note`);
      if (b.status !== 'product_choice' && (!Array.isArray(b.sources) || b.sources.length === 0)) errors.push(`${bp}: ${String(b.status)} basis cites no source`);
      if (b.status === 'unofficial') for (const f of ['timestamp', 'retrieved', 'search_log']) if (typeof b[f] !== 'string' || (b[f] as string).length === 0) errors.push(`${bp}: unofficial basis states no ${f}`);
      // D-84 (G-12 review 1 item 3): an unofficial basis is an unofficial
      // statement like any unofficial value, so it is flagged (C86) too.
      if (b.status === 'unofficial') flagged.push({ path: bp, status: 'unofficial', via: [] });
      if (b.status === 'analog') for (const f of ['reference_system', 'similarity']) if (typeof b[f] !== 'string' || (b[f] as string).length === 0) errors.push(`${bp}: analog basis states no ${f}`);
    }
    if ('sources' in node) {
      // A basis record ({status, sources} without a value, e.g. sensors[N].basis) counts too (C94).
      const list = checkSourceList(path, node.sources);
      const kinds = list.map((id) => (isObj(sources[id as string]) ? (sources[id as string] as Obj).kind : undefined));
      if (node.status === 'sourced' && list.length > 0 && kinds.every(notPrimary)) secondaryOnly.push(path);
    }
    for (const [k, v] of Object.entries(node)) {
      if (k === 'sources') continue;
      walk(v, path ? `${path}.${k}` : k);
    }
  };

  for (const [k, v] of Object.entries(doc)) {
    if (!SKIP_TOP.has(k)) walk(v, k);
  }
  for (const [, paths] of logs) if (paths.length > 1) warnings.push(`same search_log text on ${paths.join(', ')}`);
  for (const p of ambiguous) errors.push(`${p}: ambiguous path, found in more than one data file (write file.yaml:path)`);
  return { errors, counts, violations, secondaryOnly, restsOnUnverified, flagged, warnings };
}
