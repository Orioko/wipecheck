import { ViewTransition } from 'react';
import { Report } from './components/report/Report.tsx';
import { ScanScreen } from './components/scan/ScanScreen.tsx';
import { StartScreen } from './components/start/StartScreen.tsx';
import { useScan } from './hooks/useScan.ts';
import { useSession } from './hooks/useSession.ts';
import { resolveLanguage } from './i18n/language.ts';
import { TranslationProvider } from './i18n/TranslationProvider.tsx';
import { sortIntoPlaces, type Scenario } from './lib/places.ts';
import { useSettings } from './settings/SettingsProvider.tsx';
import type { ScanReport } from './types.ts';

const countLosses = ({ items, systemDrive }: ScanReport, scenario: Scenario) =>
  sortIntoPlaces(items, scenario, systemDrive).lost.length;

function Screen() {
  const { stage, progress, start } = useScan();
  const session = useSession();

  function handleStart(scenario: Scenario): void {
    session.setScenario(scenario);
    void start();
  }

  function handleRescan(): void {
    session.prepareForScan();
    void start();
  }

  return (
    <ViewTransition key={stage.name} enter="screen-in" exit="screen-out" default="none">
      {stage.name === 'start' && <StartScreen error={stage.error} onStart={handleStart} />}
      {stage.name === 'scanning' && (
        <ScanScreen progress={progress} lossCount={stage.report && countLosses(stage.report, session.scenario)} />
      )}
      {stage.name === 'report' && <Report report={stage.report} session={session} onRescan={handleRescan} />}
    </ViewTransition>
  );
}

export function App() {
  const { settings } = useSettings();
  return (
    <TranslationProvider language={resolveLanguage(settings.language, navigator.languages)}>
      <Screen />
    </TranslationProvider>
  );
}
