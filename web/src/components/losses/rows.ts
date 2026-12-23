import type { IdSet } from '../../hooks/useIdSet.ts';
import type { NotNeededState } from '../../hooks/useNotNeeded.ts';
import type { ReportItem } from '../../types.ts';

/** What every row of the report needs to know. */
export interface RowContext {
  selection: IdSet;
  notNeeded: NotNeededState;
  saved: ReadonlySet<string>;
  /** In the copy, but without a part that the user has to save. */
  partlySaved: ReadonlySet<string>;
  /** How many files of an item an earlier copy has in another state. */
  changed: ReadonlyMap<string, number>;
  /** Items whose files in an earlier copy are damaged or gone. */
  damaged: ReadonlySet<string>;
  /** Cannot be copied, and the user has saved it in another way. */
  savedByHand: ReadonlySet<string>;
  isBusy: boolean;
  areNamesHidden: boolean;
}

/** Rows that still have a checkbox. */
export const listOpen = (items: ReportItem[], { saved }: Pick<RowContext, 'saved'>) =>
  items.filter((item) => item.canCopy && !saved.has(item.id));

export type SavedState = 'no' | 'partly' | 'yes';

export function savedStateOf(id: string, { saved, partlySaved }: RowContext): SavedState {
  if (!saved.has(id)) return 'no';
  return partlySaved.has(id) ? 'partly' : 'yes';
}

/** A card is ready only when nothing in it is left to do, also by hand. */
export function cardStateOf(items: ReportItem[], rows: RowContext): SavedState {
  const states = items.map((item) => (rows.savedByHand.has(item.id) ? 'yes' : savedStateOf(item.id, rows)));
  if (states.every((state) => state === 'yes')) return 'yes';
  const isCopied = items.every((item) => !item.canCopy || rows.saved.has(item.id));
  return isCopied && items.some((item) => item.canCopy) ? 'partly' : 'no';
}

export const leftByHand = (items: ReportItem[], { savedByHand }: RowContext) =>
  items.filter((item) => !item.canCopy && !savedByHand.has(item.id)).length;
