import { Download } from 'lucide-react';
import { DOWNLOAD, LICENCE, PROBLEMS, SOURCE } from '../lib/addresses.ts';
import { usePage } from '../PageContext.tsx';
import { SavedDrive } from './SavedDrive.tsx';

export function Ending() {
  const { text } = usePage();
  return (
    <footer className="ending night">
      <div className="wide">
        <div className="ending__row">
          <div>
            <h2>{text('end.title')}</h2>
            <p className="ending__text">{text('end.text')}</p>
            <a className="button button--main" href={DOWNLOAD}>
              <Download aria-hidden="true" />
              {text('hero.download')}
            </a>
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
