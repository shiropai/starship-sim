// Red when a branch changes protected files or tests without a review that
// passes them: node tools/guard/guard.mjs <base> <head> [push]
// push: head was pushed onto base, so nothing of base may be missing from it.
// Rules: docs/decisions/0010-automatic-checks.md.
import { git, guard } from './lib.mjs';

const [base, head, how] = process.argv.slice(2);
if (!base || !head) throw new Error('usage: guard.mjs <base> <head>');
if (how === 'push' && git(process.cwd(), 'merge-base', base, head).trim() !== git(process.cwd(), 'rev-parse', `${base}^{commit}`).trim()) {
  throw new Error(`${base} is not contained in ${head}: history was rewritten`);
}
const { changes, open, notes } = guard(process.cwd(), base, head);
for (const n of notes) console.log(`note: ${n}`);
for (const c of changes) console.log(`${open.includes(c) ? 'NOT REVIEWED' : 'reviewed    '}  ${c.key}: ${c.why}`);
console.log(`${changes.length} protected change(s), ${open.length} without a review`);
if (open.length) {
  console.log('A review file must hold the line 放行提交：<full commit id>, for a commit of this branch with the same change.');
  process.exit(1);
}
