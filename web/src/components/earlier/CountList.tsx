import { Check, Pencil, Plus, TriangleAlert, type LucideIcon } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ComparisonCounts } from '../../lib/comparison.ts';

const PARTS: { id: keyof ComparisonCounts; icon: LucideIcon }[] = [
  { id: 'same', icon: Check },
  { id: 'changed', icon: Pencil },
  { id: 'damaged', icon: TriangleAlert },
  { id: 'missing', icon: Plus },
];

export function CountList({ counts }: { counts: ComparisonCounts }) {
  const { t } = useTranslation();
  return (
    <ul className="counts">
      {PARTS.filter(({ id }) => counts[id] > 0).map(({ id, icon: Icon }) => (
        <li key={id} className={`count count--${id}`}>
          <Icon aria-hidden="true" />
          {t(`earlier.${id}`, { count: counts[id] })}
        </li>
      ))}
    </ul>
  );
}
