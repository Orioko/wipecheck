import type { ReportItem } from '../types.ts';
import { groupByCategory } from '../lib/categories.ts';
import { countLabel, formatBytes, totalBytes } from '../lib/format.ts';
import type { Scenario } from '../lib/places.ts';

interface VerdictProps {
  lost: ReportItem[];
  scenario: Scenario;
}

export function Verdict({ lost, scenario }: VerdictProps) {
  const action = scenario === 'reinstall' ? 'Wipe this PC today' : 'Leave this PC behind today';
  if (lost.length === 0) return <h1>{action} and nothing we checked would be lost.</h1>;
  return (
    <div className="verdict">
      <h1>
        {action} and you lose <strong className="verdict__count">{countLabel(lost.length, 'thing')}</strong>.
      </h1>
      <p className="muted">
        {groupByCategory(lost)
          .map((group) => `${group.label} ${group.items.length}`)
          .join(' · ')}
        . {formatBytes(totalBytes(lost))} in total, without folders you can rebuild, such as node_modules.
      </p>
    </div>
  );
}
