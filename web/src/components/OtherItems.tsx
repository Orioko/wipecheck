import type { Selection } from '../hooks/useSelection.ts';
import { formatBytes, totalBytes } from '../lib/format.ts';
import { PLACE_LABELS, type ItemsByPlace, type Place } from '../lib/places.ts';
import { ItemList } from './ItemList.tsx';
import { ItemRow } from './ItemRow.tsx';

interface OtherItemsProps {
  places: ItemsByPlace;
  selection: Selection;
  areNamesHidden: boolean;
}

const COLLAPSED_PLACES: Place[] = ['cloud', 'redownload', 'stays'];

export function OtherItems({ places, selection, areNamesHidden }: OtherItemsProps) {
  return COLLAPSED_PLACES.filter((place) => places[place].length > 0).map((place) => (
    <details key={place} className="other">
      <summary>
        <span className={`mark mark--${place}`} />
        <h2>{PLACE_LABELS[place]}</h2>
        <span className="muted">
          {places[place].length} · {formatBytes(totalBytes(places[place]))}
        </span>
      </summary>
      <ItemList
        items={places[place]}
        renderItem={(item) => <ItemRow key={item.id} item={item} areNamesHidden={areNamesHidden} selection={selection} />}
      />
    </details>
  ));
}
