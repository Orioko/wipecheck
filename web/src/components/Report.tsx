import { useMemo, useState } from 'react';
import type { ScanReport } from '../types.ts';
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

  return (
    <>
      <Toolbar
        scenario={scenario}
        systemDrive={report.systemDrive}
        areNamesHidden={areNamesHidden}
        onScenarioChange={setScenario}
        onHideNamesChange={setAreNamesHidden}
        onRescan={onRescan}
      />
      <ReportBody key={scenario} report={report} places={places} scenario={scenario} areNamesHidden={areNamesHidden} />
    </>
  );
}
