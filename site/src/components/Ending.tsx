import { LICENCE, PROBLEMS, SOURCE } from '../lib/addresses.ts';
import { usePage } from '../PageContext.tsx';
import { Downloads } from './Downloads.tsx';
import { SavedDrive } from './SavedDrive.tsx';

export function Ending() {
  const { text } = usePage();
  return (
    <footer className="ending night">
      <div className="wide">
        <div className="ending__row">
          <div>
            <h2>{text('end.title')}</h2>
            <Downloads />
          </div>
          <SavedDrive />
        </div>
        <ul className="ending__links">
          <li>
            <a href={SOURCE}>{text('nav.source')}</a>
          </li>
          <li>
            <a href={PROBLEMS}>{text('end.problem')}</a>
          </li>
          <li>
            <a href={LICENCE}>{text('end.licence')}</a>
          </li>
        </ul>
      </div>
    </footer>
  );
}
