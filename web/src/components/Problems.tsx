import type { ScanProblem } from '../types.ts';
import { countLabel, maskText } from '../lib/format.ts';

interface ProblemsProps {
  problems: ScanProblem[];
  areNamesHidden: boolean;
}

export function Problems({ problems, areNamesHidden }: ProblemsProps) {
  if (problems.length === 0) return null;
  return (
    <details className="other">
      <summary>
        <h2>Could not check fully</h2>
        <span className="muted">{countLabel(problems.length, 'place')}</span>
      </summary>
      <ul className="items">
        {problems.map(({ path, message }) => (
          <li key={`${path}${message}`} className="item">
            <div className="item__text">
              <p>{areNamesHidden ? maskText(message) : message}</p>
              <p className="item__path">{areNamesHidden ? maskText(path) : path}</p>
            </div>
          </li>
        ))}
      </ul>
    </details>
  );
}
