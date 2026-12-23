/** The program weighs more than the whole page, so it comes only when the visitor gets near. */
function loadNearby(frame: HTMLIFrameElement): void {
  const observer = new IntersectionObserver(
    ([entry]) => {
      if (!entry?.isIntersecting) return;
      observer.disconnect();
      if (!frame.src) frame.src = frame.dataset.src!;
    },
    { rootMargin: '400px' },
  );
  observer.observe(frame);
}

/** Marks the part that the window shows, and lets the links to the whole screen lead to the same part. */
export function followDemo(demo: HTMLElement): void {
  const frame = demo.querySelector('iframe')!;
  const acts = [...demo.querySelectorAll<HTMLAnchorElement>('[data-demo-act]')];
  const links = demo.querySelectorAll<HTMLAnchorElement>('[data-demo-open]');

  function show(event: MouseEvent, act: HTMLAnchorElement): void {
    if (event.ctrlKey || event.shiftKey || event.metaKey) return;
    event.preventDefault();
    /* The button "Back" of the browser leaves the page and does not go through the parts of the demo. */
    if (frame.src) frame.contentWindow!.location.replace(act.href);
    else frame.src = act.href;
    for (const other of acts) other.removeAttribute('aria-current');
    act.setAttribute('aria-current', 'true');
    for (const link of links) link.href = act.href;
  }

  for (const act of acts) act.addEventListener('click', (event) => show(event, act));
  loadNearby(frame);
}
