// May this pull request be merged? node tools/guard/gate.mjs <PR> [--merge]
// Run it from an up-to-date checkout of main (it refuses anywhere else). Prints every reason against;
// with --merge it merges (merge commit) only when there is none.
// Rules: docs/decisions/0010-automatic-checks.md.
import { CI_CHECKS, GUARD_CHECK, REPO, approvals, checkProblems, countProblems, gh, git, guard, jobLog, ownCopyProblems, testCounts } from './lib.mjs';

const pr = process.argv[2];
if (!/^\d+$/.test(pr ?? '')) throw new Error('usage: gate.mjs <PR number> [--merge]');
const cwd = process.cwd();
const api = (path) => JSON.parse(gh(`repos/${REPO}/${path}`));
const checks = (sha) => api(`commits/${sha}/check-runs?per_page=100`).check_runs.filter((r) => r.app.slug === 'github-actions');
const mainSha = () => api('git/ref/heads/main').object.sha;
const counts = (runs) => {
  const log = (name) => jobLog(runs.filter((r) => r.name === name).sort((a, b) => b.id - a.id)[0].id);
  return testCounts(log(CI_CHECKS[0]), log(CI_CHECKS[1]));
};

const info = api(`pulls/${pr}`);
const head = info.head.sha;
const main = mainSha();
const no = ownCopyProblems(cwd, main);
if (info.state !== 'open') no.push(`pull request is ${info.state}`);
if (info.draft) no.push('pull request is a draft');
if (info.base.ref !== 'main') no.push(`base is ${info.base.ref}, not main`);
if (info.head.repo?.full_name !== REPO) no.push('head is not a branch of this repository');

git(cwd, 'fetch', '-q', 'origin', '+refs/heads/*:refs/remotes/origin/*');
const behind = git(cwd, 'rev-list', '--count', `${head}..${main}`).trim();
if (behind !== '0') no.push(`main is not contained: ${behind} commit(s) missing`);

const headRuns = checks(head);
const mainRuns = checks(main);
const headProblems = checkProblems(headRuns, [...CI_CHECKS, GUARD_CHECK]);
const mainProblems = checkProblems(mainRuns, [...CI_CHECKS, GUARD_CHECK]);
no.push(...headProblems, ...mainProblems.map((p) => `main: ${p}`));
if (!checkProblems(headRuns, CI_CHECKS).length && !mainProblems.length) {
  const [m, h] = [counts(mainRuns), counts(headRuns)];
  console.log('tests, main:', JSON.stringify(m), '\ntests, head:', JSON.stringify(h));
  const fewer = countProblems(m, h);
  if (fewer.length && approvals(cwd, head, '測試數放行').some((a) => a.sha === head)) console.log('reviewed:', fewer.join('; '));
  else no.push(...fewer);
}
// Again here, with main's own copy of the rules.
no.push(...guard(cwd, main, head).open.map((c) => `not reviewed: ${c.key}: ${c.why}`));

console.log(`PR ${pr}, head ${head}, main ${main}`);
if (no.length) {
  console.log(`REFUSED\n- ${no.join('\n- ')}`);
  process.exit(1);
}
console.log('OK to merge');
if (process.argv.includes('--merge')) {
  if (mainSha() !== main) throw new Error('main moved while checking; run again');
  console.log(gh('-X', 'PUT', `repos/${REPO}/pulls/${pr}/merge`, '-f', 'merge_method=merge', '-f', `sha=${head}`));
}
