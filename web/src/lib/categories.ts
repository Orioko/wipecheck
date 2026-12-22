import type { Category, ReportItem } from '../types.ts';

const CATEGORIES: { id: Category; label: string }[] = [
  { id: 'secrets', label: 'Keys and secrets' },
  { id: 'code', label: 'Code' },
  { id: 'notes', label: 'Notes' },
  { id: 'files', label: 'Files' },
  { id: 'browsers', label: 'Browsers and mail' },
  { id: 'games', label: 'Game saves' },
  { id: 'settings', label: 'App settings' },
  { id: 'virtual', label: 'WSL and Docker' },
  { id: 'models', label: 'AI models' },
  { id: 'apps', label: 'Programs' },
];

export interface CategoryGroup {
  id: Category;
  label: string;
  items: ReportItem[];
}

export function groupByCategory(items: ReportItem[]): CategoryGroup[] {
  return CATEGORIES.map((category) => ({
    ...category,
    items: items.filter((item) => item.category === category.id),
  })).filter((group) => group.items.length > 0);
}
