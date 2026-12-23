import { Archive, ArrowLeft, FolderOpen, HardDrive, LockKeyhole } from 'lucide-react';
import { useRef, useState } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useFocusOnMount } from '../../hooks/useFocusOnMount.ts';
import { useFoundCopies } from '../../hooks/useFoundCopies.ts';
import { useMood } from '../../hooks/useMood.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { browseCopies, openCopy } from '../../lib/backend.ts';
import { COPIES_FOLDER } from '../../lib/destination.ts';
import type { FoundCopy, RestoreReport } from '../../types.ts';
import { UnlockDialog } from '../password/UnlockDialog.tsx';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { PlanCard } from '../start/PlanCard.tsx';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { IconTile } from '../ui/IconTile.tsx';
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
  /** The copy that waits for its password. */
  const [locked, setLocked] = useState<FoundCopy | null>(null);
  /** Changes when the user closes the question for the password, and the copy that was being opened stays closed. */
  const attempt = useRef(0);
  const found = useFoundCopies(chosen.length === 0);
  const heading = useFocusOnMount<HTMLHeadingElement>();
  useMood('calm');
  const isChosen = ({ id }: FoundCopy) => chosen.some((copy) => copy.id === id);
  const copies = [...chosen, ...(found ?? []).filter((copy) => !isChosen(copy))];
  const isEmpty = copies.length === 0;

  async function open(id: string, password?: string): Promise<void> {
    const started = attempt.current;
    setIsOpening(true);
    try {
      const report = await openCopy(id, password);
      if (started === attempt.current) onOpen(report);
    } finally {
      setIsOpening(false);
    }
  }

  async function choose(copy: FoundCopy): Promise<void> {
    if (copy.password === 'nothing') return open(copy.id);
    setLocked(copy);
  }

  function dismiss(): void {
    if (!locked) return;
    attempt.current += 1;
    setLocked(null);
  }

  function skipLocked({ id }: FoundCopy): void {
    dismiss();
    opening.run(id);
  }

  function describePassword({ password }: FoundCopy): string[] {
    if (password === 'nothing') return [];
    return [t(password === 'some' ? 'restore.hasPasswordPartly' : 'restore.hasPassword')];
  }

  function describe(copy: FoundCopy): string {
    return [
      ...(copy.pcName && !areNamesHidden ? [copy.pcName] : []),
      t('backup.items', { count: copy.itemCount }),
      ...describePassword(copy),
    ].join(' · ');
  }

  /** A folder can hold the copies of several PCs, and then the user chooses once more. */
  async function browse(): Promise<void> {
    const located = await browseCopies();
    if (located) setChosen(located);
    if (located?.length === 1) await choose(located[0]!);
  }

  const opening = useAction(open);
  const choosing = useAction(choose);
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
          {copies.map((copy) => (
            <PlanCard
              key={copy.id}
              image={<IconTile icon={copy.password === 'nothing' ? Archive : LockKeyhole} tone="accent" />}
              title={t('restore.copyOf', { date: formatDate(new Date(copy.createdAt)) })}
              note={describe(copy)}
              path={<FilePath path={copy.folder} isHidden={areNamesHidden} />}
              isDisabled={isOpening}
              onChoose={() => choosing.run(copy)}
            />
          ))}
        </div>
        <button className="button button--soft intro__stop" type="button" disabled={isOpening} onClick={() => browsing.run()}>
          <FolderOpen aria-hidden="true" />
          {t('restore.browse')}
        </button>
        <ErrorNote error={choosing.error ?? opening.error ?? browsing.error} isHidden={areNamesHidden} />
      </main>
      <UnlockDialog
        isOpen={locked !== null}
        onClose={dismiss}
        onUnlock={(password) => open(locked!.id, password)}
        onSkip={locked?.password === 'some' ? () => skipLocked(locked) : undefined}
        areNamesHidden={areNamesHidden}
      />
    </div>
  );
}
