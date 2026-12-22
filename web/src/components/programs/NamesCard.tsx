import { LayoutGrid } from 'lucide-react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openProgramList } from '../../lib/backend.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { NoteCard } from '../restore/NoteCard.tsx';

/** For copies that have only the names of the programs. */
export function NamesCard() {
  const { t } = useTranslation();
  const opening = useAction(openProgramList);
  return (
    <NoteCard
      icon={LayoutGrid}
      tone="accent"
      title={t('restore.programsTitle')}
      note={t('restore.programsNote')}
      action={
        <button className="button button--soft" type="button" onClick={() => opening.run()}>
          {t('restore.openList')}
        </button>
      }
    >
      <ErrorNote error={opening.error} />
    </NoteCard>
  );
}
