import type { Category, ReportItem } from '../types.ts';

export const CATEGORIES: Category[] = [
  'secrets',
  'code',
  'notes',
  'files',
  'browsers',
  'games',
  'settings',
  'virtual',
  'models',
  'apps',
];

export interface CategoryGroup<Item = ReportItem> {
  id: Category;
  items: Item[];
}

export function groupByCategory<Item extends { category: Category }>(items: Item[]): CategoryGroup<Item>[] {
  const groups = CATEGORIES.map((id) => ({ id, items: items.filter((item) => item.category === id) }));
  return groups.filter((group) => group.items.length > 0);
}
