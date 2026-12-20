// C44 — Release (spec §15.4), part 1: third-party licences.
// Pass:
//  * the licence inventory audit (the same code as tests/lint/
//    licenses_inventory.test.ts) finds no fault in data/reference/licenses.yaml;
//  * publication condition (supervisor, test-review-2026-12-19-a item 2): once
//    licenses.yaml says project.published: true, every 待查證 entry must be
//    resolved, or carry the supervisor review that confirmed only facts, values,
//    short quotes and addresses of it are stored. Until then the entries are
//    listed (report only).
// Not covered yet, so C44 is not ticked: the public address, the 「非官方、依公開
// 資料」 label on the page, and every other checkpoint green.
import { describe, expect, it } from 'vitest';
import { type Rec, auditReference, clone, inv, publicationBlockers, unverifiedEntries } from '../support/licences';

const releaseErrors = (r: Rec) => (r.project.published === true ? publicationBlockers(r) : []);

describe('C44 release, part 1: third-party licences', () => {
  it('the licence inventory passes its audit', () => {
    expect(auditReference(inv)).toEqual([]);
  });

  it('lists the 待查證 entries; none may be open once published', () => {
    expect(typeof inv.project.published).toBe('boolean');
    const open = publicationBlockers(inv);
    console.log(`C44 (${inv.project.published ? 'published' : 'report only'}): ${open.length} of ${unverifiedEntries(inv).length} 待查證 entries still block publication\n  ${open.join('\n  ')}`);
    expect(releaseErrors(inv)).toEqual([]);
  });

  it('counterexamples: publishing with an open entry fails, a recorded confirmation clears it', () => {
    const entry = (confirmed?: string): Rec => ({
      project: { published: true },
      reference: [{ path: 'data/reference/x', items: [{ id: 'a', rights: { status: '待查證', ...(confirmed ? { facts_only_confirmed: confirmed } : {}) } }, { id: 'b', rights: { status: 'spdx' } }] }],
      code: { python: [{ name: 'p', status: 'spdx' }] },
    });
    expect(releaseErrors(entry())).toEqual(['data/reference/x:a']);
    expect(releaseErrors(entry('docs/reviews/no-such-review.md'))).toEqual(['data/reference/x:a']);
    expect(releaseErrors(entry('yes'))).toEqual(['data/reference/x:a']);
    expect(releaseErrors(entry('docs/reviews/test-review-2026-12-19-a.md'))).toEqual([]);
    const published = clone(inv);
    published.project.published = true;
    expect(releaseErrors(published)).toEqual(publicationBlockers(inv));
  });
});
