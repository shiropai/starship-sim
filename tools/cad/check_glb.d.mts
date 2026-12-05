// Types for tools/cad/check_glb.mjs (C63).
import type { GlbMetrics } from './glb_inspect.mjs';
export function checkGlbFiles(root: string): { file: string; metrics: GlbMetrics; failed: string[]; unexpected: string[]; stale: string[] }[];
