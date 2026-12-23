import { Download } from 'lucide-react';
import { INSTALLER, PORTABLE } from '../lib/downloads.ts';
import { answerId } from '../lib/questions.ts';
import { usePage } from '../PageContext.tsx';

export function Downloads() {
  const { text } = usePage();
  return (
    <div className="downloads">
      <div className="buttons">
        <a className="button button--main" href={INSTALLER}>
          <Download aria-hidden="true" />
          <span>
            {text('download.installer')}
            <small>{text('download.installerFor')}</small>
          </span>
        </a>
        <a className="button" href={PORTABLE}>
          <Download aria-hidden="true" />
          <span>
            {text('download.portable')}
            <small>{text('download.portableFor')}</small>
          </span>
        </a>
      </div>
      <p className="downloads__systems">
        {text('download.systems')} <a href={`#${answerId('warning')}`}>{text('download.warning')}</a>
      </p>
    </div>
  );
}
