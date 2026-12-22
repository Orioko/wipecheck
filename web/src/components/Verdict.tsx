import type { ReportItem } from '../types.ts';
import type { Scenario } from '../lib/places.ts';
import { describeLosses } from '../lib/verdict.ts';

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
        {action} and you lose <strong className="verdict__losses">{describeLosses(lost)}</strong>.
      </h1>
      <p className="muted">
        No cloud folder or Git host covers what is listed below. Folders that tools rebuild, such as node_modules, are
        left out.
      </p>
    </div>
  );
}
