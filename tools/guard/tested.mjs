// Before a formal run: the four CI jobs must have passed on exactly this commit.
//   node tools/guard/tested.mjs <full commit id> [provenance.json]
// Only push runs count: a pull_request run tests the merge with main, which can
// be another tree. Rules: docs/decisions/0010-automatic-checks.md.
import { writeFileSync } from 'node:fs';
import { CI_CHECKS, REPO, checkProblems, gh } from './lib.mjs';

const [commit, out] = process.argv.slice(2);
if (!/^[0-9a-f]{40}$/.test(commit ?? '')) throw new Error('usage: tested.mjs <full commit id> [provenance.json]');
// The jobs after the gate check out the commit of the run itself.
if (process.env.GITHUB_ACTIONS && commit !== process.env.GITHUB_SHA) throw new Error(`${commit} is not the commit of this run (${process.env.GITHUB_SHA})`);
const api = (path) => JSON.parse(gh(`repos/${REPO}/${path}`));
const runs = api(`actions/workflows/ci.yml/runs?head_sha=${commit}&event=push&per_page=100`).workflow_runs
  .filter((r) => r.head_sha === commit).sort((a, b) => b.id - a.id);
if (!runs.length) throw new Error(`${commit}: CI has not run on this commit (push it to main, *-wip, *-fly or run/**)`);
const problems = checkProblems(api(`actions/runs/${runs[0].id}/jobs?per_page=100`).jobs, CI_CHECKS);
if (problems.length) throw new Error(`${commit}: ${problems.join('; ')}`);
const provenance = {
  kind: 'formal_run', commit, ci_run_id: runs[0].id,
  run_id: Number(process.env.GITHUB_RUN_ID) || null, run_attempt: Number(process.env.GITHUB_RUN_ATTEMPT) || null,
};
console.log(JSON.stringify(provenance));
if (out) writeFileSync(out, `${JSON.stringify(provenance, null, 2)}\n`);
