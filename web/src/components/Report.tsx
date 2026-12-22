import { useMemo, useState } from 'react';
import type { ScanReport } from '../types.ts';
import { useBackup } from '../hooks/useBackup.ts';
import { sortIntoPlaces, type Scenario } from '../lib/places.ts';
import { ReportBody } from './ReportBody.tsx';
import { Toolbar } from './Toolbar.tsx';

interface ReportProps {
  report: ScanReport;
  onRescan: () => void;
}

export function Report({ report, onRescan }: ReportProps) {
  const [scenario, setScenario] = useState<Scenario>('reinstall');
  const [areNamesHidden, setAreNamesHidden] = useState(false);
  const places = useMemo(() => sortIntoPlaces(report.items, scenario, report.systemDrive), [report, scenario]);
  const backup = useBackup();

  function handleScenarioChange(next: Scenario): void {
    setScenario(next);
    backup.reset();
  }

  return (
    <>
      <Toolbar
        scenario={scenario}
        systemDrive={report.systemDrive}
        areNamesHidden={areNamesHidden}
        isBusy={backup.isBusy}
        onScenarioChange={handleScenarioChange}
        onHideNamesChange={setAreNamesHidden}
        onRescan={onRescan}
      />
      <ReportBody
        key={scenario}
        report={report}
        places={places}
        scenario={scenario}
        areNamesHidden={areNamesHidden}
        backup={backup}
      />
    </>
  );
}
