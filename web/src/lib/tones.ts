import type { Category } from '../types.ts';

/** Nobody can bring these back, so only they are red. */
const IRREPLACEABLE = new Set<Category>(['secrets', 'code', 'notes', 'files']);

export const toneOf = (category: Category) => (IRREPLACEABLE.has(category) ? 'risk' : 'accent');
