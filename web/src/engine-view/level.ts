// C122 K5: which level of detail to draw (ruling 141, section 6). The switching distance
// is not fixed: it follows from the picture that is on the screen now.

export const LEVELS = ['lod2', 'lod1', 'lod0', 'closeup'] as const;
export type Level = (typeof LEVELS)[number];
/** Largest distance between a level and the close-up model [m]; the close-up model has 0. */
export type Errors = Readonly<Record<Level, number>>;

/** Width of one pixel at a distance [m], for a picture of `rows` real pixels. */
export function pixelSize(distance: number, verticalDeg: number, rows: number): number {
  if (!(distance >= 0) || !(rows > 0) || !(verticalDeg > 0 && verticalDeg < 180)) throw new RangeError(`no picture: ${distance} m, ${verticalDeg} deg, ${rows} rows`);
  return (2 * distance * Math.tan((verticalDeg * Math.PI) / 360)) / rows;
}

/** The roughest level that is wrong by no more than one pixel. */
export function levelFor(errors: Errors, pixel: number): Level {
  return LEVELS.find((l) => errors[l] <= pixel) ?? 'closeup';
}
