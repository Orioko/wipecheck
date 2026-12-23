import { startTransition, useState, ViewTransition } from 'react';
import { CrashGuard } from './components/CrashGuard.tsx';
import { Report } from './components/report/Report.tsx';
import { RestoreScreen } from './components/restore/RestoreScreen.tsx';
import { ScanScreen } from './components/scan/ScanScreen.tsx';
import { StartScreen } from './components/start/StartScreen.tsx';
import { useBackup } from './hooks/useBackup.ts';
import { useLastCopy } from './hooks/useLastCopy.ts';
import { useScan } from './hooks/useScan.ts';
import { useSession } from './hooks/useSession.ts';
import { resolveLanguage } from './i18n/language.ts';
import { TranslationProvider } from './i18n/TranslationProvider.tsx';
import { sortIntoPlaces, type Scenario } from './lib/places.ts';
import { useSettings } from './settings/SettingsProvider.tsx';
import type { ScanReport } from './types.ts';

function Screen() {
  const session = useSession();
  const { notNeeded } = useSettings().settings;
  const [isRestoring, setIsRestoring] = useState(false);
  const backup = useBackup();
  const lastCopy = useLastCopy(backup);
  const { stage, progress, start, stop } = useScan((report) => {
    session.prepareForReport();
    lastCopy.startOver(report);
  });

  function handleStart(scenario: Scenario): void {
    session.setScenario(scenario);
    void start();
  }

  const countLosses = ({ items, systemDrive }: ScanReport) =>
    sortIntoPlaces(items, { scenario: session.scenario, systemDrive, notNeeded }).lost.length;

  if (isRestoring) {
    return <RestoreScreen session={session} onLeave={() => startTransition(() => setIsRestoring(false))} />;
  }
  return (
    <ViewTransition key={stage.name} enter="screen-in" exit="screen-out" default="none">
      {stage.name === 'start' && (
        <StartScreen
          error={stage.error}
          onStart={handleStart}
          onRestore={() => startTransition(() => setIsRestoring(true))}
        />
      )}
      {stage.name === 'scanning' && (
        <ScanScreen
          progress={progress}
          lossCount={stage.report && countLosses(stage.report)}
          canStop={stage.canStop}
          onStop={stop}
        />
      )}
      {stage.name === 'report' && (
        <Report
          report={stage.report}
          session={session}
          backup={backup}
          lastCopy={lastCopy}
          onRescan={() => void start()}
        />
      )}
    </ViewTransition>
  );
}

export function App() {
  const { settings } = useSettings();
  return (
    <TranslationProvider language={resolveLanguage(settings.language, navigator.languages)}>
      <CrashGuard>
        <Screen />
      </CrashGuard>
    </TranslationProvider>
  );
}
