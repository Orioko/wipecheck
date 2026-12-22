import type { ReportItem } from '../types.ts';
import { groupByCategory, type CategoryGroup } from '../lib/categories.ts';
import { ItemList } from './ItemList.tsx';
import { ItemRow } from './ItemRow.tsx';

interface LostItemsProps {
  items: ReportItem[];
  selectedIds: Set<string>;
  areNamesHidden: boolean;
  onToggle: (ids: string[], isSelected: boolean) => void;
}

function GroupToggle({ group, selectedIds, onToggle }: Pick<LostItemsProps, 'selectedIds' | 'onToggle'> & { group: CategoryGroup }) {
  const ids = group.items.filter((item) => item.canCopy).map((item) => item.id);
  if (ids.length < 2) return null;
  const areAllSelected = ids.every((id) => selectedIds.has(id));
  return (
    <button className="button button--link" type="button" onClick={() => onToggle(ids, !areAllSelected)}>
      {areAllSelected ? 'Clear' : 'Select all'}
    </button>
  );
}

export function LostItems({ items, selectedIds, areNamesHidden, onToggle }: LostItemsProps) {
  return groupByCategory(items).map((group) => (
    <section key={group.id} className="group">
      <header className="group__header">
        <h2>{group.label}</h2>
        <GroupToggle group={group} selectedIds={selectedIds} onToggle={onToggle} />
      </header>
      <ItemList
        items={group.items}
        renderItem={(item) => (
          <ItemRow
            key={item.id}
            item={item}
            areNamesHidden={areNamesHidden}
            selection={{ isSelected: selectedIds.has(item.id), onChange: (isSelected) => onToggle([item.id], isSelected) }}
          />
        )}
      />
    </section>
  ));
}
