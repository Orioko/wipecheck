export const BLOCK = 16;
export const PADDING = 12;
/** Room for the letter under a drive. */
export const LABEL = 26;

const STEP = 21;

export const lengthOf = (cells: number) => cells * STEP - (STEP - BLOCK) + 2 * PADDING;
export const placeOf = (cell: number) => PADDING + cell * STEP;
