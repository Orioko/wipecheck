import type { IdSet } from '../../hooks/useIdSet.ts';

/** What every row of the report needs to know. */
export interface RowContext {
  selection: IdSet;
  saved: ReadonlySet<string>;
  /** In the copy, but without a part that the user has to save. */
  partlySaved: ReadonlySet<string>;
  isBusy: boolean;
  areNamesHidden: boolean;
}

export type SavedState = 'no' | 'partly' | 'yes';

export function savedStateOf(id: string, { saved, partlySaved }: RowContext): SavedState {
  if (!saved.has(id)) return 'no';
  return partlySaved.has(id) ? 'partly' : 'yes';
}
