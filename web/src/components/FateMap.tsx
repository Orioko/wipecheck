import { useMemo, useState } from 'react';
import { maskText } from '../lib/format.ts';
import { createMapBlocks } from '../lib/mapBlocks.ts';
import { PLACES, PLACE_LABELS, type ItemsByPlace } from '../lib/places.ts';

interface FateMapProps {
  places: ItemsByPlace;
  areNamesHidden: boolean;
}

export function FateMap({ places, areNamesHidden }: FateMapProps) {
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const blocks = useMemo(() => createMapBlocks(places), [places]);
  const legend = PLACES.filter((place) => places[place].length > 0);
  const hovered = blocks.find((block) => block.item.id === hoveredId)?.item;
  const hoveredTitle = hovered && (areNamesHidden && hovered.titleIsPrivate ? maskText(hovered.title) : hovered.title);

  return (
    <figure className="fate">
      <div
        className="map"
        role="img"
        aria-label={legend.map((place) => `${PLACE_LABELS[place]}: ${places[place].length}`).join('. ')}
        onMouseLeave={() => setHoveredId(null)}
      >
        {blocks.map(({ key, place, item }) => (
          <span
            key={key}
            className={`map__block map__block--${place}${item.id === hoveredId ? ' map__block--active' : ''}`}
            onMouseEnter={() => setHoveredId(item.id)}
          />
        ))}
      </div>
      <figcaption className="legend">
        {legend.map((place) => (
          <span key={place} className="legend__entry">
            <span className={`legend__mark map__block--${place}`} />
            {PLACE_LABELS[place]} <b>{places[place].length}</b>
          </span>
        ))}
        <span className="legend__hint">{hovered ? `${hoveredTitle}: ${hovered.reason}` : 'Bigger items take more blocks. Not to scale.'}</span>
      </figcaption>
    </figure>
  );
}
