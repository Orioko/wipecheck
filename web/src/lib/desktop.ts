const isReload = ({ key, ctrlKey }: KeyboardEvent) => key === 'F5' || (ctrlKey && key.toLowerCase() === 'r');

const isAboutText = (target: EventTarget | null) =>
  target instanceof HTMLInputElement || String(getSelection()) !== '';

/** A reload would throw the report away in the middle of a copy, and a program has no page to reload. */
export function behaveLikeProgram(): void {
  addEventListener('keydown', (event) => {
    if (isReload(event)) event.preventDefault();
  });
  addEventListener('contextmenu', (event) => {
    if (!isAboutText(event.target)) event.preventDefault();
  });
}
