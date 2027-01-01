// Determinism lint (spec §11.4 rev 188, prerequisite for C42): the Rust core
// must call transcendental functions only through core/src/math.rs (libm), so
// native tests and every browser produce bit-identical results.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../core/src', import.meta.url));
const banned = /\.(powf|powi|exp|exp2|ln|log|log2|log10|sin|cos|tan|sin_cos|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|exp_m1|ln_1p)\(/;
// nalgebra's rotations call the same functions inside (review 2027-01-02-h, section 1)
const rotations = /\b(from_axis_angle|from_scaled_axis|scaled_axis|from_euler_angles|euler_angles|axis_angle|angle_to|slerp|try_slerp|rotation_between|rotation_to|append_axisangle_linearized|powf)\(|\.angle\(|\b(UnitQuaternion|Rotation3)::(new|exp)\(/;
const calls = (line: string) => [banned, rotations].some((r) => r.test(line.split('//')[0]));

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((f) => {
    const p = join(dir, f);
    return statSync(p).isDirectory() ? files(p) : p.endsWith('.rs') ? [p] : [];
  });
}

it('core/src uses crate::math (libm) for transcendental functions', () => {
  const hits: string[] = [];
  for (const f of files(root)) {
    if (f.endsWith('math.rs')) continue;
    readFileSync(f, 'utf8').split('\n').forEach((line, i) => {
      if (calls(line)) hits.push(`${f}:${i + 1}: ${line.trim()}`);
    });
  }
  expect(hits).toEqual([]);
});

it('the check sees each of the functions of the machine, and not those of crate::math', () => {
  for (const code of ['let (s, c) = a.sin_cos();', 'UnitQuaternion::from_axis_angle(&axis, a)', 'UnitQuaternion::from_scaled_axis(w)', 'q.scaled_axis()', 'UnitQuaternion::from_euler_angles(a, b, c)', 'q.euler_angles()', 'p.slerp(&q, 0.5)', 'a.hypot(b)', 'q.angle()', 'u.angle(&v)', 'UnitQuaternion::new(w)', 'a.sin()'])
    expect(calls(`        ${code}`), code).toBe(true);
  for (const code of ['let s = crate::math::sin(a);', 'quat_exp(&w)', 'UnitQuaternion::new_normalize(q)', '// q.slerp(&p, 0.5)', 'self.angle = 1.0;', 'first_angle()'])
    expect(calls(`        ${code}`), code).toBe(false);
});
