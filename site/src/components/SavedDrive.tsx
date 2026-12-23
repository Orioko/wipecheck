import { BLOCK, LABEL, lengthOf, PADDING, placeOf } from '../lib/driveDrawing.ts';
import { SAVED, SIZES } from '../lib/storyDrives.ts';

const [WIDTH, HEIGHT] = [lengthOf(SIZES.to[0]), lengthOf(SIZES.to[1])];

/** How the story ends: everything that would be lost lies on the other drive. */
export const SavedDrive = () => (
  <svg className="saved" viewBox={`-1 -1 ${WIDTH + 2} ${HEIGHT + LABEL + 2}`} aria-hidden="true">
    <rect className="scene__drive" width={WIDTH} height={HEIGHT} rx="10" />
    <text className="scene__name" x={PADDING} y={HEIGHT + LABEL - 6}>
      E:
    </text>
    {SAVED.map(({ to: [column, row] }) => (
      <rect
        key={`${column} ${row}`}
        className="saved__block"
        x={placeOf(column)}
        y={placeOf(row)}
        width={BLOCK}
        height={BLOCK}
        rx="3"
      />
    ))}
  </svg>
);
