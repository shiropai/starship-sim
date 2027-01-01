// C64: how the mask layers of data/models/materials.yaml lie on a material. This is
// the rule itself; the shader of the scene must give the same numbers.

export type Surface = { readonly color: readonly [number, number, number]; readonly metallic: number; readonly roughness: number };
/** `mask`: value of the picture at this point; `amount`: how much of the layer there is now. */
export type Layer = { readonly surface: Surface; readonly mask: number; readonly amount: number };

const isShare = (x: number) => x >= 0 && x <= 1;

/** The surface seen through all layers, the first one lowest. Colours are linear. */
export function layered(base: Surface, layers: readonly Layer[]): Surface {
  return layers.reduce((below, { surface, mask, amount }) => {
    if (!isShare(mask) || !isShare(amount)) throw new RangeError(`mask ${mask} and amount ${amount} must be between 0 and 1`);
    const w = mask * amount;
    const mix = (a: number, b: number) => a * (1 - w) + b * w;
    const [r, g, b] = below.color.map((c, i) => mix(c, surface.color[i]));
    return { color: [r, g, b], metallic: mix(below.metallic, surface.metallic), roughness: mix(below.roughness, surface.roughness) };
  }, base);
}
