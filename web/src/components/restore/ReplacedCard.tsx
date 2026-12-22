import { FolderInput } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openReplaced } from '../../lib/backend.ts';
import { FolderRow } from '../ui/FolderRow.tsx';
import { NoteCard } from './NoteCard.tsx';

export function ReplacedCard({ folders, areNamesHidden }: { folders: string[]; areNamesHidden: boolean }) {
  const { t } = useTranslation();
  return (
    <NoteCard icon={FolderInput} tone="quiet" title={t('restore.replacedTitle')} note={t('restore.replacedNote')}>
      <ul className="folders">
        {folders.map((folder) => (
          <FolderRow key={folder} path={folder} areNamesHidden={areNamesHidden} onOpen={() => openReplaced(folder)} />
        ))}
      </ul>
    </NoteCard>
  );
}
