import { useState, type ReactNode } from 'react';
import type { ReportItem } from '../types.ts';

interface ItemListProps {
  items: ReportItem[];
  renderItem: (item: ReportItem) => ReactNode;
}

const COLLAPSED_LENGTH = 6;

export function ItemList({ items, renderItem }: ItemListProps) {
  const [isExpanded, setIsExpanded] = useState(false);
  const hiddenCount = items.length - COLLAPSED_LENGTH;
  const canCollapse = hiddenCount > 1;
  const visible = canCollapse && !isExpanded ? items.slice(0, COLLAPSED_LENGTH) : items;

  return (
    <>
      <ul className="items">{visible.map(renderItem)}</ul>
      {canCollapse && (
        <button className="button button--link" type="button" onClick={() => setIsExpanded(!isExpanded)}>
          {isExpanded ? 'Show fewer' : `Show ${hiddenCount} more`}
        </button>
      )}
    </>
  );
}
