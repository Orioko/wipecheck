const simplify = (text: string) => text.normalize('NFKC').toLocaleLowerCase();

/** Every word has to be somewhere in one of the texts of an item. */
export function findItems<Item>(items: Item[], query: string, textsOf: (item: Item) => string[]): Item[] {
  const words = simplify(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  return items.filter((item) => {
    const text = simplify(textsOf(item).join('\n'));
    return words.every((word) => text.includes(word));
  });
}
