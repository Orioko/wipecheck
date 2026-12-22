import { Archive, ArrowLeft, FolderOpen, HardDrive } from 'lucide-react';
import { useState } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useFocusOnMount } from '../../hooks/useFocusOnMount.ts';
import { useFoundCopies } from '../../hooks/useFoundCopies.ts';
import { useMood } from '../../hooks/useMood.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { browseCopies, openCopy } from '../../lib/backend.ts';
import { COPIES_FOLDER } from '../../lib/destination.ts';
import type { FoundCopy, RestoreReport } from '../../types.ts';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { PlanCard } from '../start/PlanCard.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { Ring } from '../ui/Ring.tsx';

interface ChooseCopyProps {
  areNamesHidden: boolean;
  onOpen: (report: RestoreReport) => void;
  onLeave: () => void;
}

export function ChooseCopy({ areNamesHidden, onOpen, onLeave }: ChooseCopyProps) {
  const { t, formatDate } = useTranslation();
  const [chosen, setChosen] = useState<FoundCopy[]>([]);
  const [isOpening, setIsOpening] = useState(false);
  const found = useFoundCopies(chosen.length === 0);
  const heading = useFocusOnMount<HTMLHeadingElement>();
  useMood('calm');
  const isChosen = ({ id }: FoundCopy) => chosen.some((copy) => copy.id === id);
  const copies = [...chosen, ...(found ?? []).filter((copy) => !isChosen(copy))];
  const isEmpty = copies.length === 0;

  async function open(id: string): Promise<void> {
    setIsOpening(true);
    try {
      onOpen(await openCopy(id));
    } finally {
      setIsOpening(false);
    }
  }

  /** A folder can hold the copies of several PCs, and then the user chooses once more. */
  async function browse(): Promise<void> {
    const located = await browseCopies();
    if (located?.length === 1) return open(located[0]!.id);
    if (located) setChosen(located);
  }

  const opening = useAction(open);
  const browsing = useAction(browse);

  return (
    <div className="screen">
      <div className="corner corner--start">
        <IconButton icon={ArrowLeft} label={t('restore.back')} onClick={onLeave} />
      </div>
      <div className="corner">
        <SettingsButton />
      </div>
      <main className="intro">
        <Ring value={0} size="medium" isSearching={isEmpty} isShared>
          <HardDrive className="intro__drive" aria-hidden="true" />
        </Ring>
        <h1 ref={heading} tabIndex={-1}>
          {t(isEmpty ? 'restore.whereTitle' : 'restore.chooseTitle')}
        </h1>
        <p className="intro__about">
          {isEmpty ? t('restore.whereNote', { folder: COPIES_FOLDER }) : t('restore.chooseNote')}
        </p>
        <div className="plans plans--list" aria-live="polite">
          {isEmpty && <p className="plans__empty">{t('restore.searching')}</p>}
          {copies.map(({ id, folder, pcName, createdAt, itemCount }) => (
            <PlanCard
              key={id}
              icon={Archive}
              title={t('restore.copyOf', { date: formatDate(new Date(createdAt)) })}
              note={[...(pcName && !areNamesHidden ? [pcName] : []), t('backup.items', { count: itemCount })].join(' · ')}
              path={<FilePath path={folder} isHidden={areNamesHidden} />}
              isDisabled={isOpening}
              onChoose={() => opening.run(id)}
            />
          ))}
        </div>
        <button className="button button--soft intro__stop" type="button" disabled={isOpening} onClick={() => browsing.run()}>
          <FolderOpen aria-hidden="true" />
          {t('restore.browse')}
        </button>
        <ErrorNote error={opening.error ?? browsing.error} isHidden={areNamesHidden} />
      </main>
    </div>
  );
}
