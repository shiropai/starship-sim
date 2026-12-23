// D-79 (C120, C121 data): audit of data/reference/exterior_details/v3_details.yaml,
// the ruling-21 M1 list of exterior details visible on Super Heavy V3 and
// Ship V3, each tied to an official SpaceX photo with its page and date.
// Pass: every document has an https URL, title, publisher, date, location and
// how it was read; every photo names a read document, a view, the page date
// (equal to the document date), a capture date that is either a 【推導】 date
// with a reason or null with a reason, a V3 identification that is either a
// direct quote or a 【推導】 with a reason and a quote, and a render frame;
// every observed detail cites at least one known photo with a region of four
// numbers inside that frame; every unverified detail is 【找不到】 with a
// search log, no observations and no numbers; official design text names a
// read document, a location and a quote; every category the dispatch row
// names is present for each vehicle; the grid-fin count is in its quote;
// unconfirmed identities are marked 【推導】; the logo items carry the
// ruling-18 no-logo rule; side and close-up views are covered and the missing
// views are 【找不到】; at least four distinct photos are cited (ruling 21 §7);
// and the file holds no image file names (ruling 21 §5). A community-wiki page
// (the Starship SpaceX Fandom wiki, ruling 18 §3) is marked 【非正規】 with its
// read date as its date; a photo from it records the file caption, uploader,
// licence and original credit, and a detail resting only on such photos is
// marked 【非正規】 too.
// D-88: an official webcast is a document of kind webcast with its length and
// the player time at liftoff; a frame from it is a P photo that records the
// player's elapsed time, the on-screen mission time T+ and which panel of the
// picture it is, and elapsed − T+ must equal the liftoff time within 2 s, so a
// mistyped timestamp is caught against the other frames' clock.
// Each audit has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const raw = readFileSync(root('data/reference/exterior_details/v3_details.yaml'), 'utf8');
const src = parse(raw);

// The categories the dispatch row names, per vehicle (ruling 21 M1).
const REQUIRED: Record<string, string[]> = {
  super_heavy_v3: ['熱分離環開口', '格柵翼', '格柵翼與襟翼鉸鏈', '管線罩', '整流條', '標誌位置'],
  ship_v3: ['隔熱瓦分區', '整流條', '管線罩', '格柵翼與襟翼鉸鏈', '標誌位置'],
};
const VIEWS = ['side', 'closeup', 'bottom_or_engine_bay', 'webcast'];
const DATE = /^\d{4}-\d\d-\d\d$/;
const HMS = /^\d+:\d\d:\d\d$/;
const hms = (t: string): number => {
  const [h, m, x] = t.split(':').map(Number);
  return m < 60 && x < 60 ? h * 3600 + m * 60 + x : NaN;
};
// Frame times are read to the whole second, and the liftoff second falls
// between two whole-second readings, so two frames may differ by up to 2 s.
const CLOCK_TOL_S = 2;

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  if (!docs || Object.keys(docs).length === 0) errs.push('no documents');
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'location', 'read_how']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.date && !DATE.test(String(d.date))) errs.push(`${id}: bad date`);
    if (d.kind === 'community_wiki' && (d.label !== '【非正規】' || d.date_kind !== 'read')) errs.push(`${id}: community wiki not marked 【非正規】 with a read date`);
    if (d.kind === 'webcast') {
      if (!HMS.test(String(d.duration)) || !HMS.test(String(d.liftoff_elapsed))) errs.push(`${id}: webcast without duration or liftoff time`);
      else if (!(hms(d.liftoff_elapsed) < hms(d.duration))) errs.push(`${id}: liftoff time not inside the webcast`);
    }
    if (d.kind !== undefined && d.kind !== 'community_wiki' && d.kind !== 'webcast') errs.push(`${id}: unknown document kind ${d.kind}`);
  }
  return errs;
}

function auditPhotos(s: any): string[] {
  const errs: string[] = [];
  const docs = s.documents ?? {};
  if (!s.photos || Object.keys(s.photos).length === 0) errs.push('no photos');
  for (const [id, p] of Object.entries<any>(s.photos ?? {})) {
    const d = docs[p.document];
    if (!d) { errs.push(`${id}: unknown document ${p.document}`); continue; }
    if (!p.where || !p.subject) errs.push(`${id}: missing where or subject`);
    if (!VIEWS.includes(p.view)) errs.push(`${id}: unknown view ${p.view}`);
    if (p.page_date !== d.date) errs.push(`${id}: page_date ${p.page_date} is not the document date ${d.date}`);
    if (d.kind === 'community_wiki') {
      const w = p.wiki_file ?? {};
      if (!w.caption || !w.uploader || !w.licence || !w.original_source?.credit) errs.push(`${id}: wiki photo without caption, uploader, licence or original credit`);
      if (!/裁定 18/.test(String(w.use_rule))) errs.push(`${id}: wiki photo without the ruling-18 use rule`);
      if (!/^F\d+$/.test(id)) errs.push(`${id}: wiki photo not numbered F`);
    } else if (!/^P\d+$/.test(id)) errs.push(`${id}: official photo not numbered P`);
    if (d.kind === 'webcast') {
      const w = p.webcast ?? {};
      if (!HMS.test(String(w.elapsed)) || !HMS.test(String(w.t_plus))) errs.push(`${id}: webcast frame without elapsed and T+ timestamps`);
      else {
        const e = hms(w.elapsed), t = hms(w.t_plus);
        if (!(e <= hms(String(d.duration)))) errs.push(`${id}: elapsed time past the end of the webcast`);
        if (!(Math.abs(e - t - hms(String(d.liftoff_elapsed))) <= CLOCK_TOL_S)) errs.push(`${id}: elapsed minus T+ is not the liftoff time`);
      }
      if (!['full', 'left', 'right'].includes(w.panel)) errs.push(`${id}: webcast frame without panel`);
    } else if (p.view === 'webcast' || p.webcast !== undefined) errs.push(`${id}: webcast frame not from a webcast document`);
    const c = p.capture_date ?? {};
    if (!c.reason) errs.push(`${id}: capture date without reason`);
    if (c.value === null) {
      if (c.label !== '未標示') errs.push(`${id}: null capture date not marked 未標示`);
      if (c.not_after !== undefined && !(DATE.test(String(c.not_after)) && c.not_after <= p.page_date)) errs.push(`${id}: bad not_after`);
    } else {
      if (!DATE.test(String(c.value))) errs.push(`${id}: bad capture date`);
      if (c.label !== '【推導】') errs.push(`${id}: capture date not marked 【推導】`);
    }
    const g = p.config ?? {};
    if (!docs[g.source] || !/V3/.test(String(g.quote))) errs.push(`${id}: V3 identification has no quote naming V3`);
    if (g.basis === 'inferred') {
      if (g.label !== '【推導】' || !g.reason) errs.push(`${id}: inferred V3 identification not marked 【推導】 with a reason`);
    } else if (g.basis === 'direct') {
      if (g.source !== p.document) errs.push(`${id}: direct V3 identification not from the photo's own page`);
    } else errs.push(`${id}: unknown config basis ${g.basis}`);
    const f = p.frame ?? {};
    if (!(f.kind === 'viewport' || f.kind === 'image') || !(Number(f.width_css_px) > 0)) errs.push(`${id}: bad frame`);
    if (f.kind === 'viewport' && !(Number(f.height_css_px) > 0)) errs.push(`${id}: viewport without height`);
    if (!f.note) errs.push(`${id}: frame without note`);
  }
  return errs;
}

function walk(o: any, path: string, visit: (x: any, p: string) => void) {
  if (!o || typeof o !== 'object') return;
  visit(o, path);
  for (const [k, v] of Object.entries<any>(o)) walk(v, path ? `${path}.${k}` : k, visit);
}

function hasNumber(o: any): boolean {
  if (typeof o === 'number') return true;
  if (o && typeof o === 'object') return Object.values(o).some(hasNumber);
  return false;
}

function auditFeatures(s: any): string[] {
  const errs: string[] = [];
  const docs = s.documents ?? {};
  const photos = s.photos ?? {};
  for (const [veh, req] of Object.entries(REQUIRED)) {
    const items = Object.entries<any>(s.features?.[veh] ?? {});
    if (items.length === 0) { errs.push(`${veh}: missing`); continue; }
    const cats = new Set(items.map(([, x]) => x.dispatch_item));
    for (const r of req) if (!cats.has(r)) errs.push(`${veh}: dispatch category ${r} missing`);
    for (const [k, x] of items) {
      const p = `${veh}.${k}`;
      if (!x.name || !x.dispatch_item) errs.push(`${p}: missing name or dispatch_item`);
      if (x.design_text) {
        const t = x.design_text;
        if (!docs[t.source] || !t.location || !t.quote) errs.push(`${p}: design text without source, location or quote`);
      }
      if (x.status === 'observed') {
        if (!Array.isArray(x.observations) || x.observations.length === 0) errs.push(`${p}: observed without photos`);
        const wikiOnly = (x.observations ?? []).length > 0 && (x.observations ?? []).every((o: any) => docs[photos[o.photo]?.document]?.kind === 'community_wiki');
        if (wikiOnly && (x.label !== '【非正規】' || !x.label_reason)) errs.push(`${p}: detail seen only on wiki photos not marked 【非正規】`);
        for (const o of x.observations ?? []) {
          const ph = photos[o.photo];
          if (!ph) { errs.push(`${p}: unknown photo ${o.photo}`); continue; }
          const r = o.region;
          if (!Array.isArray(r) || r.length !== 4 || !r.every((v: any) => typeof v === 'number' && v >= 0)) { errs.push(`${p}: ${o.photo} bad region`); continue; }
          if (!(r[0] < r[2] && r[1] < r[3])) errs.push(`${p}: ${o.photo} region not ordered`);
          const f = ph.frame ?? {};
          if (r[2] > f.width_css_px) errs.push(`${p}: ${o.photo} region outside frame width`);
          if (f.height_css_px && r[3] > f.height_css_px) errs.push(`${p}: ${o.photo} region outside frame height`);
        }
      } else if (x.status === 'unverified') {
        if (x.label !== '【找不到】') errs.push(`${p}: missing 【找不到】`);
        if (!Array.isArray(x.search_log) || x.search_log.length === 0) errs.push(`${p}: no search_log`);
        if (!x.next_step) errs.push(`${p}: no next_step`);
        if (x.observations) errs.push(`${p}: unverified item has observations`);
        if (hasNumber(x)) errs.push(`${p}: unverified item carries a number`);
      } else errs.push(`${p}: unknown status ${x.status}`);
    }
  }
  return errs;
}

function auditLabels(s: any): string[] {
  const errs: string[] = [];
  const sh = s.features?.super_heavy_v3 ?? {};
  const ship = s.features?.ship_v3 ?? {};
  const gf = sh.grid_fins ?? {};
  if (gf.count !== 3 || !String(gf.design_text?.quote).includes(`four to ${gf.count_word}`)) errs.push('grid fins: count 3 not in quote');
  for (const [p, x] of [['ship.leeward_dark_panels', ship.leeward_dark_panels], ['ship.flap_hinge_cover', ship.flap_hinge_cover]] as const) {
    if (x?.identity_label !== '【推導】' || !/【推導】/.test(String(x?.identity))) errs.push(`${p}: identity not marked 【推導】`);
  }
  for (const [p, x] of [['super_heavy.logo', sh.logo], ['ship.logo', ship.logo]] as const) {
    if (!/裁定 18/.test(String(x?.model_rule))) errs.push(`${p}: no ruling-18 no-logo rule`);
  }
  for (const [p, x] of [['super_heavy.frost', sh.frost], ['ship.tile_condition', ship.tile_condition]] as const) {
    if (!x?.condition_note) errs.push(`${p}: state feature without condition_note`);
  }
  const cov = s.view_coverage ?? {};
  for (const v of VIEWS) {
    const c = cov[v];
    if (!c) { errs.push(`view ${v}: missing`); continue; }
    if (c.status === 'covered') {
      if (!Array.isArray(c.photos) || c.photos.length === 0) errs.push(`view ${v}: covered without photos`);
      for (const id of c.photos ?? []) if (s.photos?.[id]?.view !== v) errs.push(`view ${v}: ${id} is not a ${v} photo`);
    } else if (c.status === 'unverified') {
      if (c.label !== '【找不到】' || !Array.isArray(c.search_log) || c.search_log.length === 0) errs.push(`view ${v}: unverified without 【找不到】 and search_log`);
    } else errs.push(`view ${v}: unknown status`);
  }
  for (const v of ['side', 'closeup']) if (cov[v]?.status !== 'covered') errs.push(`view ${v}: not covered`);
  const cited = new Set<string>();
  walk(s.features, '', (x) => { if (typeof x.photo === 'string') cited.add(x.photo); });
  if (cited.size < 4) errs.push(`only ${cited.size} distinct photos cited, ruling 21 needs 4`);
  if (!DATE.test(String(s.read_date))) errs.push('bad read_date');
  return errs;
}

// Ruling 21 §5: the repo stores URLs and coordinates, never image files.
const auditNoImages = (text: string): string[] =>
  /\.(jpe?g|png|webp|gif|tiff?)\b/i.test(text) ? ['image file name in data'] : [];

describe('D-79 V3 exterior details: audits pass on the data', () => {
  it('documents', () => expect(auditDocuments(src.documents)).toEqual([]));
  it('photos', () => expect(auditPhotos(src)).toEqual([]));
  it('features observed or unverified', () => expect(auditFeatures(src)).toEqual([]));
  it('labels and coverage', () => expect(auditLabels(src)).toEqual([]));
  it('no image files', () => expect(auditNoImages(raw)).toEqual([]));
});

type Case = [string, (s: any) => void, (s: any) => string[]];
const cases: Case[] = [
  ['http url', (s) => (s.documents.spacex_flight12.url = 'http://www.spacex.com/launches/starship-flight-12'), (s) => auditDocuments(s.documents)],
  ['document without read_how', (s) => delete s.documents.spacex_v3_intro.read_how, (s) => auditDocuments(s.documents)],
  ['photo of unknown page', (s) => (s.photos.P1.document = 'flickr'), auditPhotos],
  ['page date differs from document', (s) => (s.photos.P2.page_date = '2026-07-25'), auditPhotos],
  ['capture date unmarked', (s) => delete s.photos.P1.capture_date.label, auditPhotos],
  ['null capture date without reason', (s) => delete s.photos.P2.capture_date.reason, auditPhotos],
  ['not_after after page date', (s) => (s.photos.P3.capture_date.not_after = '2026-06-01'), auditPhotos],
  ['inferred V3 unmarked', (s) => delete s.photos.P4.config.label, auditPhotos],
  ['V3 quote without V3', (s) => (s.photos.P5.config.quote = 'launched successfully four times'), auditPhotos],
  ['direct V3 from another page', (s) => (s.photos.P2.config.source = 'spacex_flight12'), auditPhotos],
  ['observed without photos', (s) => (s.features.super_heavy_v3.raceway.observations = []), auditFeatures],
  ['region not ordered', (s) => (s.features.ship_v3.aft_flaps.observations[0].region = [727, 327, 654, 380]), auditFeatures],
  ['region outside frame', (s) => (s.features.super_heavy_v3.weld_seams.observations[0].region = [712, 495, 779, 900]), auditFeatures],
  ['unknown photo cited', (s) => (s.features.ship_v3.nose.observations[0].photo = 'P9'), auditFeatures],
  ['unverified with a number', (s) => (s.features.ship_v3.side_fairing.width_m = 1), auditFeatures],
  ['unverified without search log', (s) => (s.features.super_heavy_v3.logo.search_log = []), auditFeatures],
  ['unverified with observations', (s) => (s.features.super_heavy_v3.quick_disconnects.observations = [{ photo: 'P1', region: [0, 0, 1, 1] }]), auditFeatures],
  ['dispatch category dropped', (s) => delete s.features.ship_v3.logo, auditFeatures],
  ['design text without quote', (s) => delete s.features.ship_v3.aft_flaps.design_text.quote, auditFeatures],
  ['grid fin count not in quote', (s) => (s.features.super_heavy_v3.grid_fins.count = 4), auditLabels],
  ['docking drogue identity unmarked', (s) => (s.features.ship_v3.leeward_dark_panels.identity = 'docking drogues'), auditLabels],
  ['logo without no-logo rule', (s) => delete s.features.ship_v3.logo.model_rule, auditLabels],
  ['frost without condition note', (s) => delete s.features.super_heavy_v3.frost.condition_note, auditLabels],
  ['missing view unmarked', (s) => (s.view_coverage.bottom_or_engine_bay = { status: 'unverified', search_log: ['x'] }), auditLabels],
  ['covered view with wrong photo', (s) => s.view_coverage.closeup.photos.push('P1'), auditLabels],
  ['wiki page unmarked', (s) => delete s.documents.fandom_ship_42.label, (s) => auditDocuments(s.documents)],
  ['wiki page dated as if published', (s) => delete s.documents.fandom_ship_42.date_kind, (s) => auditDocuments(s.documents)],
  ['wiki photo without licence', (s) => delete s.photos.F1.wiki_file.licence, auditPhotos],
  ['wiki photo without original credit', (s) => delete s.photos.F1.wiki_file.original_source, auditPhotos],
  ['wiki photo numbered as official', (s) => { s.photos.P9 = s.photos.F1; delete s.photos.F1; }, auditPhotos],
  ['wiki-only detail unmarked', (s) => delete s.features.ship_v3.aft_end.label, auditFeatures],
  ['webcast without liftoff time', (s) => delete s.documents.spacex_flight15_webcast.liftoff_elapsed, (s) => auditDocuments(s.documents)],
  ['webcast frame without timestamp', (s) => delete s.photos.P7.webcast.t_plus, auditPhotos],
  ['webcast timestamp off the clock', (s) => (s.photos.P7.webcast.t_plus = '00:05:52'), auditPhotos],
  ['webcast frame past the end', (s) => (s.photos.P8.webcast = { elapsed: '24:00:00', t_plus: '23:10:27', panel: 'full' }), auditPhotos],
  ['webcast view from a still page', (s) => (s.photos.P4.view = 'webcast'), auditPhotos],
  ['fewer than four photos', (s) => {
    const keep = new Set(['P1', 'P2', 'P3']);
    walk(s.features, '', (x) => { if (Array.isArray(x.observations)) x.observations = x.observations.filter((o: any) => keep.has(o.photo)); });
  }, auditLabels],
];

describe('D-79 V3 exterior details: counterexamples are rejected', () => {
  for (const [name, mutate, audit] of cases) {
    it(name, () => {
      const s = structuredClone(src);
      mutate(s);
      expect(audit(s).length).toBeGreaterThan(0);
    });
  }
  it('image file name', () => expect(auditNoImages(`${raw}\n# hero.jpg\n`).length).toBeGreaterThan(0));
});
