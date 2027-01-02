// Is stage 2 of the C111 calculation released? (ruling 157, sections 1 and 4)
//   node tools/c111_release.mjs <plan> <full commit id> <out>
// Formal plan: a review file on a branch of the supervisor must have the line
// `第二階段放行：<commit>`, written after the review of stage 1. Until then the job fails and
// everything after it waits; once the line is there, "Re-run failed jobs" of the same run
// goes on from here, with the files that the run already has.
// The made-up plan is not released by anybody: its first attempt fails and the second passes,
// so that a rehearsal goes the same way.
import { writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { approvals, git } from './guard/lib.mjs';

export const RELEASE = '第二階段放行';

/** The line of the release, or an error that says what is missing. `found`: [{ sha }]. */
export function releaseOf(plan, commit, found, attempt) {
  if (!/^[0-9a-f]{40}$/.test(commit ?? '')) throw new Error(`not a full commit id: ${commit}`);
  if (plan === 'made-up') {
    if (!(attempt >= 2)) throw new Error('made-up plan: run the failed jobs again to go on');
    return 'made-up plan: no release\n';
  }
  if (plan !== 'formal') throw new Error(`unknown plan ${plan}`);
  if (!found.some((a) => a.sha === commit)) throw new Error(`stage 2 of ${commit} is not released: no line ${RELEASE}：${commit} in a review`);
  return `${RELEASE}：${commit}\n`;
}

function main([plan, commit, out]) {
  const cwd = process.cwd();
  git(cwd, 'fetch', '-q', '--depth', '1', 'origin', '+refs/heads/claude/*:refs/remotes/origin/claude/*', '+refs/heads/supervisor-review-*:refs/remotes/origin/supervisor-review-*');
  writeFileSync(out, releaseOf(plan, commit, approvals(cwd, commit, RELEASE), Number(process.env.GITHUB_RUN_ATTEMPT)));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
