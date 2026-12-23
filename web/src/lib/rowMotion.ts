import { wantsStillness } from './motion.ts';

const rowOf = (part: Element | null) => part?.closest<HTMLElement>('[data-item]') ?? null;

const rowsOf = (ids: string[]) =>
  ids.flatMap((id) => [...document.querySelectorAll<HTMLElement>(`[data-item="${id}"]`)]);

/** The keyboard goes on from the next row, not from the top of the page. */
function moveFocus(leaving: HTMLElement[]): void {
  const row = rowOf(document.activeElement);
  if (!row || !leaving.includes(row)) return;
  const next = row.nextElementSibling ?? row.previousElementSibling;
  if (next instanceof HTMLElement) next.focus({ preventScroll: true });
}

const rowsOfCard = (card: Element) => [...card.querySelectorAll<HTMLElement>('[data-item]')];

/** Cards in which no row stays. */
function listEmptied(rows: HTMLElement[]): HTMLElement[] {
  const cards = new Set(rows.flatMap((row) => row.closest<HTMLElement>('.expander') ?? []));
  return [...cards].filter((card) => rowsOfCard(card).every((row) => rows.includes(row)));
}

function fold(part: HTMLElement): Promise<unknown> {
  const open = { height: `${part.offsetHeight}px`, opacity: 1, overflow: 'clip' };
  const closed = { height: '0px', paddingBlock: '0px', opacity: 0, overflow: 'clip' };
  return part.animate([open, closed], { duration: 260, easing: 'cubic-bezier(0.3, 0, 0.2, 1)', fill: 'forwards' }).finished;
}

/** Lets rows close up before they leave their list, and a card together with its last row. */
export async function foldAway(ids: string[]): Promise<void> {
  const rows = rowsOf(ids);
  moveFocus(rows);
  if (wantsStillness()) return;
  const cards = listEmptied(rows);
  const alone = rows.filter((row) => !cards.some((card) => card.contains(row)));
  await Promise.all([...cards, ...alone].map(fold));
}

/** Shows where rows have come back to, also when their card is closed. */
export function welcomeBack(ids: string[]): void {
  if (wantsStillness()) return;
  const rows = rowsOf(ids);
  const cards = new Set(rows.flatMap((row) => row.closest('.expander') ?? []));
  const glow = 'color-mix(in srgb, var(--accent) 18%, transparent)';
  for (const row of rows) row.animate([{ background: glow }, {}], { duration: 1400, easing: 'ease-out' });
  for (const card of cards) card.animate({ scale: [1, 1.015, 1] }, { duration: 500, easing: 'ease-out' });
}
