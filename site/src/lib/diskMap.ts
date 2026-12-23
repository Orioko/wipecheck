import type { ReportItem } from '../../../web/src/types.ts';
import { findItem } from '../../demo/src/madeUpItems.ts';

export type CellKind = 'only' | 'online' | 'returns' | 'free';

export interface Cell {
  kind: CellKind;
  item?: ReportItem;
}

const CELLS = 432;
/** Behind this cell the drive is empty. */
const USED = 372;

/** Where the things lie that exist only here. */
const FINDS = new Map([
  [29, 'shop'],
  [83, 'ssh'],
  [122, 'skyrim'],
  [171, 'chrome'],
  [208, 'wifi'],
  [254, 'vault'],
  [301, 'recordings'],
  [349, 'vscode'],
]);

/** Always gives the same numbers, so that every visitor and every build sees the same drive. */
function createRandom(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 48271) % 2147483647;
    return state / 2147483647;
  };
}

/** Files of a kind lie next to each other, as on a real drive. */
export function layOutDrive(): Cell[] {
  const random = createRandom(20261);
  let kind: CellKind = 'returns';
  let left = 0;
  return Array.from({ length: CELLS }, (_, index) => {
    const id = FINDS.get(index);
    if (id) return { kind: 'only', item: findItem(id) };
    if (index > USED) return { kind: 'free' };
    if (left === 0) {
      const chance = random();
      kind = chance < 0.24 ? 'online' : chance < 0.36 ? 'free' : 'returns';
      left = Math.ceil(random() * (kind === 'returns' ? 16 : 5));
    }
    left -= 1;
    return { kind };
  });
}
