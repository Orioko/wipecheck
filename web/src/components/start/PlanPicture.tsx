import type { CSSProperties } from 'react';
import { PICTURES, type PictureId } from '../../lib/planPictures.ts';

const STEP = 14;
const BLOCK = 10;
const ROWS = 3;
const PADDING = 6;
const GAP = 22;

const lengthOf = (cells: number) => cells * STEP - (STEP - BLOCK) + 2 * PADDING;
const at = (cell: number) => PADDING + cell * STEP;

/** What happens to the files, told with the blocks of the logo. They move when the card is about to be pressed. */
export function PlanPicture({ id }: { id: PictureId }) {
  const { drives, blocks } = PICTURES[id];
  const height = lengthOf(ROWS);
  const otherX = lengthOf(drives[0]) + GAP;
  const places = drives.map((columns, index) => ({ x: index * otherX, width: lengthOf(columns) }));

  return (
    <svg
      className={`picture picture--${id}`}
      viewBox={`-1 -1 ${otherX + lengthOf(drives[1]) + 2} ${height + 2}`}
      aria-hidden="true"
    >
      {places.map(({ x, width }) => (
        <rect key={x} className="picture__drive" x={x} width={width} height={height} rx="7" />
      ))}
      {blocks.map(({ tone, from, to }, index) => {
        const way = to && { x: otherX + at(to[0]) - at(from[0]), y: at(to[1]) - at(from[1]) };
        const style = { '--order': index, '--x': `${way?.x ?? 0}px`, '--y': `${way?.y ?? 0}px` };
        return (
          <rect
            key={index}
            className={`picture__block picture__block--${tone}`}
            x={at(from[0])}
            y={at(from[1])}
            width={BLOCK}
            height={BLOCK}
            rx="2"
            style={style as CSSProperties}
          />
        );
      })}
    </svg>
  );
}
