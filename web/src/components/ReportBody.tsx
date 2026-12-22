import type { ScanReport } from '../types.ts';
import { useSelection } from '../hooks/useSelection.ts';
import type { ItemsByPlace, Scenario } from '../lib/places.ts';
import { BackupBar } from './BackupBar.tsx';
import { FateMap } from './FateMap.tsx';
import { LostItems } from './LostItems.tsx';
import { OtherItems } from './OtherItems.tsx';
import { Problems } from './Problems.tsx';
import { Verdict } from './Verdict.tsx';

interface ReportBodyProps {
  report: ScanReport;
  places: ItemsByPlace;
  scenario: Scenario;
  areNamesHidden: boolean;
}

export function ReportBody({ report, places, scenario, areNamesHidden }: ReportBodyProps) {
  const { selectedIds, toggle } = useSelection(places.lost);
  const selected = places.lost.filter((item) => selectedIds.has(item.id));

  return (
    <>
      <main className="report">
        <Verdict lost={places.lost} scenario={scenario} />
        <FateMap places={places} areNamesHidden={areNamesHidden} />
        <LostItems items={places.lost} selectedIds={selectedIds} areNamesHidden={areNamesHidden} onToggle={toggle} />
        <OtherItems places={places} areNamesHidden={areNamesHidden} />
        <Problems problems={report.problems} areNamesHidden={areNamesHidden} />
      </main>
      <BackupBar
        selected={selected}
        scenario={scenario}
        systemDrive={report.systemDrive}
        suggestedDestination={report.suggestedDestination}
        areNamesHidden={areNamesHidden}
      />
    </>
  );
}
