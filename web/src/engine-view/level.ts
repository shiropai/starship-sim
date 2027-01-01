// C122 K5: which level of detail to draw (ruling 141, section 6). The switching distance
// is not fixed: it follows from the picture that is on the screen now.

export const LEVELS = ['lod2', 'lod1', 'lod0', 'closeup'] as const;
export type Level = (typeof LEVELS)[number];
/** Largest distance between a level and the close-up model [m]; the close-up model has 0. */
export type Errors = Readonly<Record<Level, number>>;

/**
 * Width of one pixel at a distance [m], for a picture of `rows` real pixels. Off the middle
 * of the picture the same length covers more pixels, 1/cos² of the angle; `tanOff` is the
 * tangent of that angle (ruling 145).
 */
export function pixelSize(distance: number, verticalDeg: number, rows: number, tanOff: number): number {
  if (!(distance >= 0) || !(tanOff >= 0) || !(rows > 0) || !(verticalDeg > 0 && verticalDeg < 180)) throw new RangeError(`no picture: ${distance} m, ${verticalDeg} deg, ${rows} rows`);
  return (2 * distance * Math.tan((verticalDeg * Math.PI) / 360)) / rows / (1 + tanOff ** 2);
}

/** Tangent of the largest angle off the middle of the picture at which any of the points
 * (x, y, z in the frame of the camera, which looks along -z) is seen; no more than the corner. */
export function farthestOff(points: readonly (readonly [number, number, number])[], verticalDeg: number, aspect: number): number {
  const corner = Math.tan((verticalDeg * Math.PI) / 360) * Math.hypot(1, aspect);
  return points.reduce((most, [x, y, z]) => Math.max(most, z < 0 ? Math.min(corner, Math.hypot(x, y) / -z) : corner), 0);
}

/** The roughest level that is wrong by no more than one pixel. */
export function levelFor(errors: Errors, pixel: number): Level {
  return LEVELS.find((l) => errors[l] <= pixel) ?? 'closeup';
}
