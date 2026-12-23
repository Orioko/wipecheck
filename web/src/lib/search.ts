const HYPHENS_AND_ACCENTS = /[-\u2010\u0300-\u036f]/g;

/** "Schlüssel" is found by "schlussel", and "Wi-Fi" by "wifi". */
const simplify = (text: string) => text.normalize('NFKD').replace(HYPHENS_AND_ACCENTS, '').toLowerCase();

const wordsOf = (query: string) => query.split(/\s+/).map(simplify).filter(Boolean);

/** Every word has to be somewhere in one of the texts of an item. */
export function findItems<Item>(items: Item[], query: string, textsOf: (item: Item) => string[]): Item[] {
  const words = wordsOf(query);
  if (words.length === 0) return [];
  return items.filter((item) => {
    const text = simplify(textsOf(item).join('\n'));
    return words.every((word) => text.includes(word));
  });
}

/** Where the words of a query stand in a text. */
export function findWords(text: string, query: string): [start: number, end: number][] {
  /* The simple text is shorter or longer, so every character of it remembers where it comes from. */
  const origins: [start: number, end: number][] = [];
  let simple = '';
  let at = 0;
  for (const character of text) {
    const simplified = simplify(character);
    for (let index = 0; index < simplified.length; index += 1) origins.push([at, at + character.length]);
    simple += simplified;
    at += character.length;
  }

  const found: [start: number, end: number][] = [];
  for (const word of wordsOf(query)) {
    for (let start = simple.indexOf(word); start !== -1; start = simple.indexOf(word, start + word.length)) {
      found.push([origins[start]![0], origins[start + word.length - 1]![1]]);
    }
  }
  return found;
}
