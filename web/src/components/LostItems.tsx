import type { ReportItem } from '../types.ts';
import type { Selection } from '../hooks/useSelection.ts';
import { groupByCategory, type CategoryGroup } from '../lib/categories.ts';
import { formatBytes, totalBytes } from '../lib/format.ts';
import { ItemList } from './ItemList.tsx';
import { ItemRow } from './ItemRow.tsx';

interface LostItemsProps {
  items: ReportItem[];
  selection: Selection;
  areNamesHidden: boolean;
}

function GroupToggle({ group, selection }: { group: CategoryGroup; selection: Selection }) {
  const ids = group.items.filter((item) => item.canCopy).map((item) => item.id);
  if (ids.length < 2) return null;
  const areAllSelected = ids.every((id) => selection.ids.has(id));
  return (
    <button className="button button--link" type="button" onClick={() => selection.toggle(ids, !areAllSelected)}>
      {areAllSelected ? 'Clear' : 'Select all'}
    </button>
  );
}

export function LostItems({ items, selection, areNamesHidden }: LostItemsProps) {
  return groupByCategory(items).map((group) => (
    <section key={group.id} className="group">
      <header className="group__header">
        <h2>{group.label}</h2>
        <span className="muted">
          {group.items.length} · {formatBytes(totalBytes(group.items))}
        </span>
        <GroupToggle group={group} selection={selection} />
      </header>
      <ItemList
        items={group.items}
        renderItem={(item) => (
          <ItemRow key={item.id} item={item} areNamesHidden={areNamesHidden} selection={selection} isByHand={!item.canCopy} />
        )}
      />
    </section>
  ));
}
