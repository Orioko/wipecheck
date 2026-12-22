import type { ReportState } from '../../hooks/useReport.ts';
import type { Session } from '../../hooks/useSession.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { totalBytes } from '../../lib/totalBytes.ts';
import { CopyProgress } from './CopyProgress.tsx';
import { CopyReady } from './CopyReady.tsx';
import { CopyResult } from './CopyResult.tsx';
import { DestinationDialog } from './DestinationDialog.tsx';

/** Stays at the bottom of the window: what to copy, how it goes, and what came out of it. */
export function CopyDock({ state, session }: { state: ReportState; session: Session }) {
  const { places, pending, inUse, openApps, destination, password, backup, progress, selection, isBusy } = state;
  const { scenario, areNamesHidden, setFolder } = session;
  const { t, say } = useTranslation();
  const { status } = backup.state;
  const isOver = status === 'finished' || status === 'failed';
  const nextParts = progress.parts.filter((part) => part.id !== 'copy' && !part.isDone);
  const isReady = status === 'idle' || (isOver && (pending.length > 0 || status === 'failed'));

  function handleStart(): void {
    /* The next part of the copy goes to the same drive, even if another one has more space by then. */
    setFolder(destination.folder);
    const byHand = places.lost.filter((item) => !item.canCopy);
    void backup.start({ items: pending, byHand }, destination.folder, inUse);
  }

  function handleChoose(folder: string): void {
    setFolder(folder);
    destination.setIsChoosing(false);
  }

  return (
    <aside className="dock" id="copy" tabIndex={-1}>
      <div className="dock__panel" key={status === 'stopping' ? 'copying' : status}>
        {(backup.state.status === 'copying' || backup.state.status === 'stopping') && (
          <CopyProgress
            state={backup.state}
            title={
              backup.state.label
                ? t('backup.copying', { label: say(backup.state.label, areNamesHidden) })
                : t('backup.checking')
            }
            name={t('backup.progress')}
            onStop={backup.stop}
          />
        )}
        {(backup.state.status === 'finished' || backup.state.status === 'failed') && (
          <CopyResult
            state={backup.state}
            copy={backup.copy}
            nextParts={isReady ? [] : nextParts}
            leftOut={isReady ? [] : progress.unsaved}
            onAdd={(ids) => selection.toggle(ids, true)}
            areNamesHidden={areNamesHidden}
          />
        )}
        {isReady && (
          <CopyReady
            pending={pending}
            openApps={openApps}
            scenario={scenario}
            destination={destination}
            password={password}
            folders={backup.copy.folders}
            areNamesHidden={areNamesHidden}
            isRepeated={status === 'finished'}
            isBusy={isBusy}
            onStart={handleStart}
          />
        )}
      </div>
      <DestinationDialog
        destination={destination}
        scenario={scenario}
        neededBytes={totalBytes(pending)}
        onChoose={handleChoose}
      />
    </aside>
  );
}
