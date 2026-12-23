import { isMotionReduced } from './motion.ts';

/** Without the stops at the things that were found. */
const READING_MS = 3200;
const STOP_MS = 520;

const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));
const nextFrame = () => new Promise<number>((resolve) => requestAnimationFrame(resolve));

function describe({ dataset }: HTMLElement): Node[] {
  const title = Object.assign(document.createElement('strong'), { textContent: dataset.title });
  const note = Object.assign(document.createElement('span'), { textContent: dataset.note });
  const path = Object.assign(document.createElement('code'), { textContent: dataset.path });
  return dataset.path ? [title, note, path] : [title, note];
}

const distanceTo = (cell: HTMLElement, { clientX, clientY }: MouseEvent) => {
  const { left, top, width, height } = cell.getBoundingClientRect();
  return Math.hypot(left + width / 2 - clientX, top + height / 2 - clientY);
};

/** Reads the drive square by square, and later names the red square under the mouse or the keyboard. */
export function startDiskMap(map: HTMLElement): void {
  const grid = map.querySelector<HTMLElement>('[data-map-cells]')!;
  const cells = [...grid.children] as HTMLElement[];
  const finds = cells.filter(({ dataset }) => dataset.title);
  const status = map.querySelector<HTMLElement>('[data-map-find]')!;
  const again = map.querySelector<HTMLButtonElement>('[data-map-again]')!;
  const result = [...status.childNodes];

  function choose(find: HTMLElement | null): void {
    for (const cell of finds) cell.classList.toggle('is-chosen', cell === find);
    status.replaceChildren(...(find ? describe(find) : result));
  }

  async function scan(): Promise<void> {
    map.dataset.map = 'reading';
    again.ariaDisabled = 'true';
    choose(null);
    status.replaceChildren(status.dataset.reading!);
    for (const cell of cells) cell.classList.remove('is-read');

    let read = 0;
    let before = await nextFrame();
    let progress = 0;
    while (read < cells.length) {
      const now = await nextFrame();
      progress += ((now - before) / READING_MS) * cells.length;
      before = now;
      while (read < Math.min(progress, cells.length)) {
        const cell = cells[read]!;
        cell.classList.add('is-read');
        read += 1;
        if (!cell.dataset.title) continue;
        choose(cell);
        await pause(STOP_MS);
        before = await nextFrame();
        progress = read;
      }
    }
    finish();
  }

  function finish(): void {
    map.dataset.map = 'done';
    choose(null);
    again.ariaDisabled = 'false';
  }

  const isDone = () => map.dataset.map === 'done';

  function chooseNearest(event: MouseEvent): void {
    if (!isDone()) return;
    const nearest = finds.toSorted((left, right) => distanceTo(left, event) - distanceTo(right, event))[0];
    if (nearest && !nearest.classList.contains('is-chosen')) choose(nearest);
  }

  grid.addEventListener('pointermove', chooseNearest);
  grid.addEventListener('click', chooseNearest);
  grid.addEventListener('focusin', ({ target }) => {
    if (isDone()) choose(target as HTMLElement);
  });
  again.addEventListener('click', () => {
    if (isDone()) void scan();
  });
  if (isMotionReduced()) {
    again.hidden = true;
    finish();
  } else void scan();
}
