// Is stage 2 of the C111 calculation released? (ruling 157, sections 1 and 4)
//   node tools/c111_release.mjs <plan> <full commit id> <out>
// A review file on a branch of the supervisor must have the line `第二階段放行：<commit>`,
// written after the review of stage 1. Until then the job fails with 等審查 and everything
// after it waits; once the line is there, "Re-run failed jobs" of the same run goes on from
// here, with the files that the run already has. A rehearsal with the made-up plan goes the
// same way with other words, `假箭身第二階段放行：<commit>`, which the formal plan does not know.
import { writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { approvals, git } from './guard/lib.mjs';

/** What the line starts with, by plan. */
export const WORDS = { formal: '第二階段放行', 'made-up': '假箭身第二階段放行' };
/** Title of the message while nothing is wrong and the review is not there yet. */
export const WAITS = '等審查';

/** The line of the release, or null while it is not there. `approved`: word → [{ sha }]. */
export function releaseOf(plan, commit, approved) {
  if (!/^[0-9a-f]{40}$/.test(commit ?? '')) throw new Error(`not a full commit id: ${commit}`);
  const word = WORDS[plan];
  if (!word) throw new Error(`unknown plan ${plan}`);
  return approved(word).some((a) => a.sha === commit) ? `${word}：${commit}\n` : null;
}

function main([plan, commit, out]) {
  const cwd = process.cwd();
  if (process.env.GITHUB_ACTIONS && commit !== process.env.GITHUB_SHA) throw new Error(`${commit} is not the commit of this run`);
  git(cwd, 'fetch', '-q', '--depth', '1', 'origin', '+refs/heads/claude/*:refs/remotes/origin/claude/*', '+refs/heads/supervisor-review-*:refs/remotes/origin/supervisor-review-*');
  const line = releaseOf(plan, commit, (word) => approvals(cwd, commit, word));
  if (line === null) {
    console.log(`::error title=${WAITS}::Nothing failed. Stage 2 of ${commit} waits for the line ${WORDS[plan]}：${commit} in a review; then press "Re-run failed jobs".`);
    process.exit(1);
  }
  writeFileSync(out, line);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
