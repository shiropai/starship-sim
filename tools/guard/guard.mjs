// Red when a branch changes protected files or tests without a review that
// passes them: node tools/guard/guard.mjs <base> <head>
// Rules: docs/decisions/0010-automatic-checks.md.
import { guard } from './lib.mjs';

const [base, head] = process.argv.slice(2);
if (!base || !head) throw new Error('usage: guard.mjs <base> <head>');
const { changes, open, notes } = guard(process.cwd(), base, head);
for (const n of notes) console.log(`note: ${n}`);
for (const c of changes) console.log(`${open.includes(c) ? 'NOT REVIEWED' : 'reviewed    '}  ${c.key}: ${c.why}`);
console.log(`${changes.length} protected change(s), ${open.length} without a review`);
if (open.length) {
  console.log('A review file must hold the line 放行提交：<full commit id>, for a commit of this branch with the same change.');
  process.exit(1);
}
