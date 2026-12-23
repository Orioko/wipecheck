/** The step in the middle of the window decides what the picture shows. */
export function followSteps(story: HTMLElement): void {
  const scene = story.querySelector<SVGElement>('[data-scene]')!;
  const steps = [...story.querySelectorAll<HTMLElement>('li[data-step]')];
  const observer = new IntersectionObserver(
    (entries) => {
      const current = entries.find(({ isIntersecting }) => isIntersecting)?.target as HTMLElement | undefined;
      if (!current) return;
      scene.dataset.step = current.dataset.step;
      for (const step of steps) step.classList.toggle('is-current', step === current);
    },
    { rootMargin: '-55% 0px -44%' },
  );
  for (const step of steps) observer.observe(step);
}
