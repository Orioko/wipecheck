import type { ScanReport } from '../types.ts';
import type { Backup } from '../hooks/useBackup.ts';
import { useSelection } from '../hooks/useSelection.ts';
import type { ItemsByPlace, Scenario } from '../lib/places.ts';
import { BackupBar } from './BackupBar.tsx';
import { LostItems } from './LostItems.tsx';
import { OtherItems } from './OtherItems.tsx';
import { Problems } from './Problems.tsx';
import { Verdict } from './Verdict.tsx';

interface ReportBodyProps {
  report: ScanReport;
  places: ItemsByPlace;
  scenario: Scenario;
  areNamesHidden: boolean;
  backup: Backup;
}

export function ReportBody({ report, places, scenario, areNamesHidden, backup }: ReportBodyProps) {
  const selection = useSelection(places.lost);

  return (
    <>
      <main className="report">
        <Verdict lost={places.lost} scenario={scenario} />
        <LostItems items={places.lost} selection={selection} areNamesHidden={areNamesHidden} />
        <OtherItems places={places} selection={selection} areNamesHidden={areNamesHidden} />
        <Problems problems={report.problems} areNamesHidden={areNamesHidden} />
      </main>
      <BackupBar
        selected={report.items.filter((item) => selection.ids.has(item.id))}
        scenario={scenario}
        systemDrive={report.systemDrive}
        suggestedDestination={report.suggestedDestination}
        areNamesHidden={areNamesHidden}
        backup={backup}
      />
    </>
  );
}
