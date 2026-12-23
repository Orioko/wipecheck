export const wantsStillness = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Moves the page only as far as needed. */
export const bringIntoSight = (part: Element | null) =>
  part?.scrollIntoView({ behavior: wantsStillness() ? 'instant' : 'smooth', block: 'nearest' });

/** Scrolls to a part of the report and lets it nod, so the eye finds it. */
export function showPart(id: string, block: ScrollLogicalPosition = 'start'): void {
  const part = document.getElementById(id);
  if (!part) return;
  part.scrollIntoView({ behavior: wantsStillness() ? 'instant' : 'smooth', block });
  part.focus({ preventScroll: true });
  if (!wantsStillness()) part.animate({ scale: [1, 1.015, 1] }, { duration: 500, delay: 250, easing: 'ease-out' });
}
