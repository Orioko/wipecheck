/** Marks the part that the window shows, and lets the links to the whole screen lead to the same part. */
export function followDemo(demo: HTMLElement): void {
  const acts = [...demo.querySelectorAll<HTMLAnchorElement>('[data-demo-act]')];
  const links = demo.querySelectorAll<HTMLAnchorElement>('[data-demo-open]');
  for (const act of acts) {
    act.addEventListener('click', () => {
      for (const other of acts) other.removeAttribute('aria-current');
      act.setAttribute('aria-current', 'true');
      for (const link of links) link.href = act.href;
    });
  }
}
