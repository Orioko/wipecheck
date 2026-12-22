import type { MessageKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { CATEGORIES } from '../../lib/categories.ts';
import { CHECKS } from '../../lib/checks.ts';
import { CATEGORY_ICONS } from '../../lib/icons.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';

/** Lights up a category when all its checks are over. */
export function CheckChips({ checked }: { checked: ReadonlySet<MessageKey> }) {
  const { t } = useTranslation();
  return (
    <ul className="chips">
      {CATEGORIES.map((category) => {
        const Icon = CATEGORY_ICONS[category];
        const isDone = CHECKS[category].every((check) => checked.has(check));
        return (
          <li key={category} className="chip" data-done={isDone}>
            {isDone ? <DrawnCheck /> : <Icon aria-hidden="true" />}
            {t(`category.${category}`)}
          </li>
        );
      })}
    </ul>
  );
}
