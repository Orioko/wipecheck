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

export interface CategoryGroup {
  id: Category;
  items: ReportItem[];
}

export function groupByCategory(items: ReportItem[]): CategoryGroup[] {
  const groups = CATEGORIES.map((id) => ({ id, items: items.filter((item) => item.category === id) }));
  return groups.filter((group) => group.items.length > 0);
}
