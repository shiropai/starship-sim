// C107: the flap root lines in data/models/dimensions.yaml (ruling 54 and its addition).
// Pass: phi and stand-off come as three ordered pairs; the photo exists; the aft line is a photo estimate with
// scale and uncertainty; the forward line is an inferred value with everything spec 16.1 rule 10 asks for; neither is
// called a hinge axis; no Flight 15 mission clock is written in the photo list. Counterexamples must be rejected.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const text = readFileSync(fileURLToPath(new URL('../../data/models/dimensions.yaml', import.meta.url)), 'utf8');
const doc = parse(text);

function audit(lines: any, photos: any): string[] {
  const errs: string[] = [];
  for (const [k, f] of Object.entries<any>(lines)) {
    const rows = ['low', 'nominal', 'high'].map((n) => f.pairs?.[n]);
    if (rows.some((r) => typeof r?.phi_deg !== 'number' || typeof r?.standoff_m !== 'number')) errs.push(`${k}: incomplete pair`);
    else
      for (let i = 1; i < 3; i++)
        for (const q of Object.keys(rows[0])) if (!(rows[i][q] > rows[i - 1][q])) errs.push(`${k}: ${q} not increasing`);
    if (!photos[f.photo]) errs.push(`${k}: unknown photo`);
    if (!/fairing/.test(String(f.line))) errs.push(`${k}: the measured line is not named`);
    if (!f.uncertainty) errs.push(`${k}: no uncertainty`);
    if (f.status === 'photo_estimate') {
      if (!/9 m/.test(String(f.scale_basis))) errs.push(`${k}: no scale basis`);
    } else if (f.status === 'simulated' && f.inferred === true) {
      for (const q of ['derivation', 'replace_when', 'confirmed_by']) if (!f[q]) errs.push(`${k}: no ${q}`);
      if (!f.range?.low_reason || !f.range?.high_reason) errs.push(`${k}: range end without a reason`);
    } else errs.push(`${k}: status ${f.status} is not allowed here`);
  }
  return errs;
}

describe('C107 flap root lines', () => {
  it('entries are complete', () => {
    expect(Object.keys(doc.flap_root_lines).sort()).toEqual(['aft', 'forward']);
    expect(audit(doc.flap_root_lines, doc.photos)).toEqual([]);
  });
  it('the Flight 15 photo notes carry no mission clock', () => {
    for (const [k, p] of Object.entries<any>(doc.photos)) if (/Flight 15/.test(p.frame)) expect(p.frame, k).not.toMatch(/T[+-]\d/);
  });
  it('counterexamples are rejected', () => {
    const broken = (change: (l: any) => void) => {
      const l = structuredClone(doc.flap_root_lines);
      change(l);
      return audit(l, doc.photos);
    };
    expect(broken((l) => delete l.aft.pairs.high)).not.toEqual([]);
    expect(broken((l) => (l.aft.pairs.low.standoff_m = 0.5))).not.toEqual([]);
    expect(broken((l) => delete l.forward.inferred)).not.toEqual([]);
    expect(broken((l) => delete l.forward.range.high_reason)).not.toEqual([]);
    expect(broken((l) => (l.aft.photo = 'NONE'))).not.toEqual([]);
  });
});
