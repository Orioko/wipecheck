type Cell = [column: number, row: number];

const COLUMNS = 9;
const ROWS = 6;

/** The way of everything that exists only on drive C:, from there to the other drive. */
export const SAVED: { from: Cell; to: Cell }[] = [
  { from: [2, 0], to: [0, 0] },
  { from: [6, 1], to: [1, 0] },
  { from: [0, 2], to: [2, 0] },
  { from: [4, 2], to: [3, 0] },
  { from: [7, 3], to: [0, 1] },
  { from: [1, 4], to: [1, 1] },
  { from: [5, 4], to: [2, 1] },
  { from: [3, 5], to: [3, 1] },
];

const isSaved = ([column, row]: Cell) => SAVED.some(({ from }) => from[0] === column && from[1] === row);

/** Windows and its programs, as they fill the drive before and after. A fresh Windows takes less. */
export const REST: { at: Cell; isBack: boolean }[] = Array.from({ length: COLUMNS * ROWS }, (_, index): Cell => [
  index % COLUMNS,
  Math.floor(index / COLUMNS),
])
  .filter((cell) => !isSaved(cell))
  .map((at) => ({ at, isBack: at[1] < 3 }));

export const SIZES = { from: [COLUMNS, ROWS], to: [4, ROWS] } satisfies Record<string, Cell>;
