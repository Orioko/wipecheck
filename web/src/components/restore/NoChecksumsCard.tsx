import { ShieldQuestion } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { NoteCard } from './NoteCard.tsx';

export function NoChecksumsCard() {
  const { t } = useTranslation();
  return (
    <NoteCard
      icon={ShieldQuestion}
      tone="caution"
      title={t('restore.noChecksumsTitle')}
      note={t('restore.noChecksumsNote')}
    />
  );
}
