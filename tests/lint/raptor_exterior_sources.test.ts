// D-63 (C122 data): audit of data/reference/raptor_exterior/sources.yaml.
// Pass: every web document has an https URL, title, publisher and date; every
// photo has an https URL, a known source, a licence or terms of use, the engine
// it shows and how it is used, and a photo used for a measurement shows Raptor 3
// or RVac 3 and is cite-only or licensed; every dimension has a known status
// with its label; a sourced number appears in its quote and the metric and
// imperial figures agree; every photo estimate is recomputed here from its
// pixel measurement and its scale entry, and agrees with the official number
// within the two uncertainties where one exists; derived numbers are recomputed
// from data/vehicle.yaml (read independently); unverified entries carry no
// number and a search log of at least 3 places; and every quantity named in
// D-63 is covered for both engines. Each audit has a counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/raptor_exterior/sources.yaml'), 'utf8'));
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const at = (o: any, p: string) => p.split('.').reduce((a: any, k) => a?.[k], o);

const LABEL: Record<string, string | null> = {
  sourced: null,
  photo_estimate: '依照片估計',
  derived: '【推導】',
  unverified: '【找不到】',
};
const ENGINES = ['raptor3', 'rvac3', 'other'];
const USES = ['cite_only', 'licensed', 'listed_not_used'];

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (d.path) {
      if (!d.title) errs.push(`${id}: repo source without title`);
      continue;
    }
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'location']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    // Ruling 18 §3: the Fandom community wiki is unofficial.
    if (d.kind === 'community_wiki' && d.label !== '【非正規】') errs.push(`${id}: community wiki not marked 【非正規】`);
  }
  return errs;
}

function auditPhotos(photos: any, docs: any, dims: any): string[] {
  const errs: string[] = [];
  for (const [id, p] of Object.entries<any>(photos ?? {})) {
    if (!/^https:\/\//.test(String(p.url))) errs.push(`${id}: url not https`);
    if (!docs?.[p.source]) errs.push(`${id}: unknown source ${p.source}`);
    if (!ENGINES.includes(p.engine)) errs.push(`${id}: unknown engine ${p.engine}`);
    if (!USES.includes(p.use)) errs.push(`${id}: unknown use ${p.use}`);
    if (String(p.licence ?? p.terms ?? '').length < 20) errs.push(`${id}: no licence or terms of use`);
    if (p.use === 'licensed' && !p.licence) errs.push(`${id}: licensed without a licence`);
    if (/BY-NC/.test(String(p.licence)) && p.use === 'licensed' && !/non-commercial/i.test(String(p.note)))
      errs.push(`${id}: NC licence without a non-commercial note`);
    if (!p.version_basis) errs.push(`${id}: no version basis`);
    if (docs?.[p.source]?.kind === 'community_wiki') {
      // Wiki photos are modelling references only: marked, credited, never measured or licensed.
      if (p.label !== '【非正規】') errs.push(`${id}: wiki photo not marked 【非正規】`);
      if (!p.original_source) errs.push(`${id}: wiki photo without original source`);
      if (p.use !== 'cite_only' || (p.used_for ?? []).length > 0) errs.push(`${id}: wiki photo used for a measurement or as licensed`);
      if (!/ruling 18/.test(String(p.terms))) errs.push(`${id}: wiki photo without the ruling-18 use rule`);
    }
    for (const k of p.used_for ?? []) {
      const d = dims?.[k];
      if (!d) errs.push(`${id}: used for unknown entry ${k}`);
      else if (d.photo !== id) errs.push(`${id}: ${k} does not name this photo`);
      if (p.use === 'listed_not_used') errs.push(`${id}: listed_not_used but used for ${k}`);
      if (p.engine === 'other') errs.push(`${id}: not Raptor 3 / RVac 3 but used for ${k}`);
    }
  }
  return errs;
}

function auditDimensions(dims: any, docs: any, photos: any): string[] {
  const errs: string[] = [];
  for (const [k, d] of Object.entries<any>(dims ?? {})) {
    if (!(d.status in LABEL)) {
      errs.push(`${k}: unknown status ${d.status}`);
      continue;
    }
    const want = LABEL[d.status];
    if (want && d.label !== want) errs.push(`${k}: ${d.status} must be labelled ${want}`);
    if (!want && d.label) errs.push(`${k}: sourced entry carries a label`);
    if (d.status === 'sourced') {
      if (!docs?.[d.source]) errs.push(`${k}: unknown source ${d.source}`);
      if (!d.quote || !d.location) errs.push(`${k}: no quote or location`);
      if (!d.unit) errs.push(`${k}: value without unit`);
      if (!String(d.quote).includes(`${d.value} ${d.unit}`)) errs.push(`${k}: ${d.value} ${d.unit} not in quote`);
    }
    if (d.status === 'photo_estimate') {
      const p = photos?.[d.photo];
      if (!p) errs.push(`${k}: unknown photo ${d.photo}`);
      else if (!(p.used_for ?? []).includes(k)) errs.push(`${k}: photo ${d.photo} does not list it`);
      const base = dims?.[d.scale_basis?.entry];
      if (base?.status !== 'sourced') errs.push(`${k}: scale basis is not an official number`);
      if (!(Number(d.scale_basis?.px) > 0) || !(Number(d.measurement?.px) > 0)) errs.push(`${k}: no pixel measurement`);
      if (String(d.measurement?.how ?? '').length < 30) errs.push(`${k}: measurement not described`);
      if (!(Number(d.uncertainty) > 0) || !d.uncertainty_basis) errs.push(`${k}: no uncertainty`);
      if (base && Number(d.scale_basis?.px) > 0) {
        const v = (Number(d.measurement?.px) * Number(base.value)) / Number(d.scale_basis.px);
        if (Math.abs(v - Number(d.value)) > 0.0006) errs.push(`${k}: ${d.value} is not ${v.toFixed(4)} from its pixels`);
      }
    }
    if (d.status === 'derived' && !(d.inputs?.length && d.formula)) errs.push(`${k}: derived without inputs/formula`);
    if (d.status === 'unverified') {
      if (d.value !== undefined) errs.push(`${k}: unverified entry carries a number`);
      if (!Array.isArray(d.search_log) || d.search_log.length < 3) errs.push(`${k}: search log shorter than 3`);
      if (!d.next_step) errs.push(`${k}: no next step`);
    }
  }
  return errs;
}

// "X m / Y ft" (or tf / klbf): the two figures must agree within their rounding.
const UNITS: [RegExp, number][] = [
  [/([\d.]+) m \/ ([\d.]+) ft/, 0.3048],
  [/([\d.]+) tf \/ ([\d.]+) klbf/, 0.45359237], // 1 klbf = 0.45359237 tf (lbm/kg)
];
function unitErrors(dims: any): string[] {
  const errs: string[] = [];
  const half = (s: string) => 0.5 * 10 ** -((s.split('.')[1] ?? '').length);
  for (const [k, d] of Object.entries<any>(dims ?? {})) {
    for (const [re, f] of UNITS) {
      const m = String(d.quote ?? '').match(re);
      if (!m) continue;
      const tol = half(m[1]) + half(m[2]) * f;
      if (Math.abs(Number(m[1]) - Number(m[2]) * f) > tol + 1e-9) errs.push(`${k}: ${m[0]} inconsistent`);
    }
  }
  return errs;
}

// Photo estimate vs official number: within the official rounding plus the photo uncertainty.
const PHOTO_VS_OFFICIAL: Record<string, string> = {
  raptor3_exit_diameter_photo: 'raptor3_diameter',
  rvac3_exit_diameter_photo: 'rvac3_diameter',
};
function photoVsOfficialErrors(dims: any): string[] {
  const errs: string[] = [];
  for (const [p, o] of Object.entries(PHOTO_VS_OFFICIAL)) {
    const e = dims[p];
    const off = dims[o];
    const tol = 0.05 + Number(e.uncertainty);
    if (Math.abs(Number(e.value) - Number(off.value)) > tol) errs.push(`${p}: ${e.value} vs official ${off.value}`);
  }
  return errs;
}

const TF = 9.80665e3; // N per tf
function derivedValues(dims: any, v: any) {
  const rt = Number(at(v, 'raptor.raptor3.l1.throat_radius.value'));
  return {
    raptor3_exit_diameter_from_c99: 2 * rt * Math.sqrt(Number(at(v, 'raptor.raptor3.l1.nozzle_area_ratio.value'))),
    rvac3_exit_diameter_from_c99: 2 * rt * Math.sqrt(Number(at(v, 'raptor.rvac3.area_ratio.value'))),
    rvac3_area_ratio_implied_by_diameter: (Number(dims.rvac3_diameter.value) / 2 / rt) ** 2,
  };
}
function versionErrors(dims: any, v: any): string[] {
  const errs: string[] = [];
  const sl = Number(at(v, 'raptor.raptor3.thrust_sl.value'));
  const vac = Number(at(v, 'raptor.rvac3.thrust_vac.value'));
  if (Math.abs(dims.raptor3_thrust.value * TF - sl) / sl > 5e-4) errs.push('Raptor tab thrust is not the Raptor 3 thrust');
  if (Math.abs(dims.rvac3_thrust.value * TF - vac) / vac > 5e-4) errs.push('RVAC tab thrust is not the RVac 3 thrust');
  return errs;
}
// The official numbers that data/vehicle.yaml already holds must agree with this reading.
const VEHICLE_MAP: Record<string, string> = {
  raptor3_height: 'raptor.raptor3.height',
  raptor3_diameter: 'raptor.raptor3.diameter',
};
function vehicleErrors(dims: any, v: any): string[] {
  const errs: string[] = [];
  for (const [k, p] of Object.entries(VEHICLE_MAP)) {
    const want = Number(at(v, p)?.value);
    if (!(Math.abs(Number(dims[k]?.value) - want) < 1e-9)) errs.push(`${k}: ${dims[k]?.value} vs vehicle.yaml ${want}`);
  }
  return errs;
}

// Every quantity D-63 names, for both engines.
const COVERAGE: Record<string, string[]> = {
  'Raptor 3 length': ['raptor3_height'],
  'Raptor 3 nozzle exit diameter': ['raptor3_diameter', 'raptor3_exit_diameter_photo'],
  'Raptor 3 gimbal position': ['raptor3_gimbal_pivot_below_top', 'raptor3_gimbal_pivot_official'],
  'RVac 3 length': ['rvac3_height'],
  'RVac 3 nozzle exit diameter': ['rvac3_diameter', 'rvac3_exit_diameter_photo'],
  'RVac 3 gimbal position': ['rvac3_mount_below_top', 'rvac3_gimbal_capability'],
};

const clone = <T>(x: T): T => structuredClone(x);

describe('D-63 Raptor 3 / RVac 3 exterior sources', () => {
  it('documents are complete', () => {
    expect(auditDocuments(src.documents)).toEqual([]);
  });
  it('photos have a licence or terms, an engine and a use', () => {
    expect(auditPhotos(src.photos, src.documents, src.dimensions)).toEqual([]);
    expect(Object.keys(src.photos).length).toBeGreaterThanOrEqual(3);
  });
  it('dimensions are labelled, quoted and recomputable from their pixels', () => {
    expect(auditDimensions(src.dimensions, src.documents, src.photos)).toEqual([]);
  });
  it('metric and imperial figures in each quote agree', () => {
    expect(unitErrors(src.dimensions)).toEqual([]);
    const checked = Object.values<any>(src.dimensions).filter((d) => UNITS.some(([re]) => re.test(String(d.quote ?? ''))));
    expect(checked.length).toBe(6);
  });
  it('photo estimates agree with the official diameters', () => {
    expect(photoVsOfficialErrors(src.dimensions)).toEqual([]);
  });
  it('the unversioned page shows Raptor 3 and RVac 3 (thrust matches vehicle.yaml)', () => {
    expect(versionErrors(src.dimensions, veh)).toEqual([]);
  });
  it('official numbers agree with data/vehicle.yaml', () => {
    expect(vehicleErrors(src.dimensions, veh)).toEqual([]);
  });
  it('derived numbers are recomputed from data/vehicle.yaml', () => {
    const d = derivedValues(src.dimensions, veh);
    for (const [k, v] of Object.entries(d)) {
      const stated = Number(src.dimensions[k].value);
      const half = 0.5 * 10 ** -(String(stated).split('.')[1]?.length ?? 0);
      expect(Math.abs(stated - v), k).toBeLessThanOrEqual(half + 1e-9);
    }
    // Raptor 3: the C99 analog nozzle gives the official diameter within its rounding.
    expect(Math.abs(d.raptor3_exit_diameter_from_c99 - src.dimensions.raptor3_diameter.value)).toBeLessThan(0.05);
    // RVac 3: report only (the calibrated area ratio is not a real dimension).
    console.log(
      `[D-63 report] RVac 3 exit diameter from C99 ${d.rvac3_exit_diameter_from_c99.toFixed(3)} m vs official ` +
        `${src.dimensions.rvac3_diameter.value} m; implied area ratio ${d.rvac3_area_ratio_implied_by_diameter.toFixed(1)}`,
    );
  });
  it('every quantity named in D-63 is covered', () => {
    for (const [q, keys] of Object.entries(COVERAGE)) {
      expect(keys.some((k) => src.dimensions[k]), q).toBe(true);
      for (const k of keys) expect(src.dimensions[k], `${q}: ${k}`).toBeDefined();
    }
  });

  describe('counterexamples are rejected', () => {
    const cases: [string, () => string[]][] = [
      ['document without https', () => {
        const d = clone(src.documents);
        d.spacex_vehicle_page.url = 'http://www.spacex.com/vehicles/starship/';
        return auditDocuments(d);
      }],
      ['document without date', () => {
        const d = clone(src.documents);
        delete d.spacex_ip_page.date;
        return auditDocuments(d);
      }],
      ['photo without licence or terms', () => {
        const p = clone(src.photos);
        delete p.spacex_raptor_render.terms;
        return auditPhotos(p, src.documents, src.dimensions);
      }],
      ['old Raptor photo used for a measurement', () => {
        const p = clone(src.photos);
        const d = clone(src.dimensions);
        p.flickr_raptor_testing_2016.used_for = ['raptor3_exit_diameter_photo'];
        d.raptor3_exit_diameter_photo.photo = 'flickr_raptor_testing_2016';
        return auditPhotos(p, src.documents, d);
      }],
      ['photo with unknown source', () => {
        const p = clone(src.photos);
        p.spacex_rvac_render.source = 'nowhere';
        return auditPhotos(p, src.documents, src.dimensions);
      }],
      ['wiki page not marked unofficial', () => {
        const d = clone(src.documents);
        delete d.fandom_raptor3.label;
        return auditDocuments(d);
      }],
      ['wiki photo not marked unofficial', () => {
        const p = clone(src.photos);
        delete p.fandom_raptor3_sn1.label;
        return auditPhotos(p, src.documents, src.dimensions);
      }],
      ['wiki photo used for a measurement', () => {
        const p = clone(src.photos);
        const d = clone(src.dimensions);
        p.fandom_raptor3_sn1.used_for = ['raptor3_exit_diameter_photo'];
        d.raptor3_exit_diameter_photo.photo = 'fandom_raptor3_sn1';
        return auditPhotos(p, src.documents, d);
      }],
      ['wiki photo without original source', () => {
        const p = clone(src.photos);
        delete p.fandom_raptor3_sn1.original_source;
        return auditPhotos(p, src.documents, src.dimensions);
      }],
      ['sourced number not in its quote', () => {
        const d = clone(src.dimensions);
        d.rvac3_diameter.value = 2.4;
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['sourced entry with a label', () => {
        const d = clone(src.dimensions);
        d.raptor3_height.label = '【非正規】';
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['photo estimate without its label', () => {
        const d = clone(src.dimensions);
        delete d.rvac3_mount_below_top.label;
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['photo estimate that does not follow from its pixels', () => {
        const d = clone(src.dimensions);
        d.raptor3_exit_diameter_photo.value = 1.3;
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['photo estimate scaled on a non-official entry', () => {
        const d = clone(src.dimensions);
        d.raptor3_gimbal_pivot_below_top.scale_basis.entry = 'raptor3_exit_diameter_from_c99';
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['photo estimate without uncertainty', () => {
        const d = clone(src.dimensions);
        delete d.rvac3_exit_diameter_photo.uncertainty;
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['unverified entry with a number', () => {
        const d = clone(src.dimensions);
        d.rvac3_gimbal_capability.value = 0;
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['unverified entry with a short search log', () => {
        const d = clone(src.dimensions);
        d.raptor3_gimbal_pivot_official.search_log = ['one place'];
        return auditDimensions(d, src.documents, src.photos);
      }],
      ['metric and imperial disagree', () => {
        const d = clone(src.dimensions);
        d.rvac3_height.quote = 'HEIGHT 4.4 m / 15.4 ft';
        return unitErrors(d);
      }],
      ['photo estimate far from the official diameter', () => {
        const d = clone(src.dimensions);
        d.rvac3_exit_diameter_photo.value = 2.5;
        return photoVsOfficialErrors(d);
      }],
      ['page thrust not the Raptor 3 thrust (Raptor 2 230 tf)', () => {
        const d = clone(src.dimensions);
        d.raptor3_thrust.value = 230;
        return versionErrors(d, veh);
      }],
      ['official number differs from vehicle.yaml', () => {
        const d = clone(src.dimensions);
        d.raptor3_height.value = 3.1;
        return vehicleErrors(d, veh);
      }],
    ];
    for (const [name, run] of cases) {
      it(name, () => {
        expect(run().length).toBeGreaterThan(0);
      });
    }
  });
});
