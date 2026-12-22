import { BookOpen } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openGuide } from '../../lib/backend.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';

/** Opens the page inside a copy that says how to put the files back. */
export function GuideButton({ folder }: { folder: string }) {
  const { t } = useTranslation();
  const opening = useAction(() => openGuide(folder));
  return (
    <>
      <button className="button button--link folders__guide" type="button" onClick={opening.run}>
        <BookOpen aria-hidden="true" />
        {t('guide.open')}
      </button>
      <ErrorNote error={opening.error} />
    </>
  );
}
