// Types for tools/cad/glb_inspect.mjs (C63).
export interface GlbMetrics {
  bbox_m: [number[], number[]];
  size_m: number[];
  triangles: number;
  draw_calls: number;
  uv_present: boolean;
  uv_in_unit_range: boolean;
  tangents: boolean;
  non_manifold_edges: number;
  nodes: string[];
  file_bytes: number;
}
export function parseGlb(bytes: Uint8Array): { json: unknown; bin: Uint8Array | null };
export function inspectGlb(bytes: Uint8Array): GlbMetrics;
export function nodePoints(bytes: Uint8Array): Record<string, number[][]>;
export function primitiveData(bytes: Uint8Array): [string, Record<string, number[]>][];
