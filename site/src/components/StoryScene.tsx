import type { CSSProperties } from 'react';
import { BLOCK, LABEL, lengthOf, PADDING, placeOf } from '../lib/driveDrawing.ts';
import { REST, SAVED, SIZES } from '../lib/storyDrives.ts';

const GAP = 46;

const HEIGHT = lengthOf(SIZES.from[1]);
const OTHER_X = lengthOf(SIZES.from[0]) + GAP;
const WIDTH = OTHER_X + lengthOf(SIZES.to[0]);

const DRIVES = [
  { name: 'C:', x: 0, width: lengthOf(SIZES.from[0]) },
  { name: 'E:', x: OTHER_X, width: lengthOf(SIZES.to[0]) },
];

const place = (order: number, x = 0, y = 0) => ({ '--order': order, '--x': `${x}px`, '--y': `${y}px` }) as CSSProperties;

/** Two drives. The steps of the story next to it decide where the squares are. */
export function StoryScene() {
  return (
    <svg
      className="scene"
      viewBox={`-1 -1 ${WIDTH + 2} ${HEIGHT + LABEL + 2}`}
      data-scene
      data-step="look"
      aria-hidden="true"
    >
      {DRIVES.map(({ name, x, width }) => (
        <g key={name}>
          <rect className="scene__drive" x={x} width={width} height={HEIGHT} rx="10" />
          <text className="scene__name" x={x + PADDING} y={HEIGHT + LABEL - 6}>
            {name}
          </text>
        </g>
      ))}
      {REST.map(({ at: [column, row], isBack }, index) => (
        <rect
          key={index}
          className={isBack ? 'block block--back' : 'block'}
          x={placeOf(column)}
          y={placeOf(row)}
          width={BLOCK}
          height={BLOCK}
          rx="3"
          style={place(column + row)}
        />
      ))}
      {SAVED.map(({ from, to }, index) => {
        const way = place(index, OTHER_X + placeOf(to[0]) - placeOf(from[0]), placeOf(to[1]) - placeOf(from[1]));
        const box = { x: placeOf(from[0]), y: placeOf(from[1]), width: BLOCK, height: BLOCK, rx: 3, style: way };
        return (
          <g key={index}>
            <rect className="block block--copy" {...box} />
            <rect className="block block--own" {...box} />
          </g>
        );
      })}
      <rect className="scene__beam" x="0" y="4" width="3" height={HEIGHT - 8} rx="1.5" />
    </svg>
  );
}
