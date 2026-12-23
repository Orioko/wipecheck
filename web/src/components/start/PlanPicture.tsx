import type { CSSProperties } from 'react';
import { PICTURES, type PictureId } from '../../lib/planPictures.ts';

const STEP = 14;
const BLOCK = 10;
const ROWS = 3;
const PADDING = 6;
const GAP = 22;
const FOOT = 9;

const lengthOf = (cells: number) => cells * STEP - (STEP - BLOCK) + 2 * PADDING;
const at = (cell: number) => PADDING + cell * STEP;

const HEIGHT = lengthOf(ROWS);
/** A PC stands on a foot, and a stick has a plug. */
const STAND = `v${FOOT - 1} m-9 0 h18`;
const PLUG = `m-5 0 v${FOOT - 2} h10 v-${FOOT - 2}`;

/** What happens to the files, told with the blocks of the logo. They move when the card is about to be pressed. */
export function PlanPicture({ id }: { id: PictureId }) {
  const { drives, blocks } = PICTURES[id];
  const otherX = lengthOf(drives[0].columns) + GAP;
  const places = drives.map(({ columns, isPc }, index) => ({ isPc, x: index * otherX, width: lengthOf(columns) }));

  return (
    <svg
      className={`picture picture--${id}`}
      viewBox={`-1 -1 ${otherX + lengthOf(drives[1].columns) + 2} ${HEIGHT + FOOT + 2}`}
      aria-hidden="true"
    >
      {places.map(({ x, width, isPc }) => (
        <g key={x} className="picture__drive">
          <path d={`M${x + width / 2} ${HEIGHT} ${isPc ? STAND : PLUG}`} />
          <rect x={x} width={width} height={HEIGHT} rx="7" />
        </g>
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
