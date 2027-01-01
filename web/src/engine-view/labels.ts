// C122 K4: what the page says about the parts of a model. Every word about a part comes
// from the `extras` of its node in the glTF file; a model without them is not shown.

export type Basis = 'sourced' | 'photo_estimate' | 'convention' | 'schematic';
export type PartLabel = { readonly name: string; readonly label: string; readonly basis: Basis; readonly note: string };

const BASES: readonly string[] = ['sourced', 'photo_estimate', 'convention', 'schematic'];
const isText = (x: unknown): x is string => typeof x === 'string' && x.trim() !== '';

/** The words of one part; throws if the file does not say what its shape rests on. */
export function partLabel(name: string, extras: Readonly<Record<string, unknown>> | undefined): PartLabel {
  const { label, basis, note } = extras ?? {};
  if (!isText(label) || !isText(note) || !isText(basis) || !BASES.includes(basis)) {
    throw new Error(`模型檔沒有寫「${name}」的形狀依據，所以不顯示這個模型`);
  }
  return { name, label, basis: basis as Basis, note };
}

/** The statement at the head of a part's note, such as 「示意，非真實幾何」. */
export const statement = (p: PartLabel): string => p.note.split('；')[0];

/** One line for each statement that schematic parts in view make, with their names. */
export function schematicLines(parts: readonly PartLabel[]): readonly string[] {
  const drawn = parts.filter((p) => p.basis === 'schematic');
  return [...new Set(drawn.map(statement))].map((s) => `${s}：${drawn.filter((p) => statement(p) === s).map((p) => p.label).join('、')}`);
}
