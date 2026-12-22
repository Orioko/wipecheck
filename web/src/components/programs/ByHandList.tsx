import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { openProgramList } from '../../lib/backend.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { LongList } from '../ui/LongList.tsx';

/** Programs that winget does not know. */
export function ByHandList({ names }: { names: string[] }) {
  const { t } = useTranslation();
  const opening = useAction(openProgramList);
  return (
    <section className="by-hand">
      <h4>{t('programs.byHandTitle', { count: names.length })}</h4>
      <p className="by-hand__note">{t('programs.byHandNote')}</p>
      <LongList items={names}>{(name) => <li key={name}>{name}</li>}</LongList>
      <button className="button button--link" type="button" onClick={() => opening.run()}>
        {t('restore.openList')}
      </button>
      <ErrorNote error={opening.error} />
    </section>
  );
}
