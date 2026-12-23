import { Download, MousePointerClick } from 'lucide-react';
import { DOWNLOAD } from '../lib/addresses.ts';
import { usePage } from '../PageContext.tsx';
import { DiskMap } from './DiskMap.tsx';

export function Hero() {
  const { text, program } = usePage();
  return (
    <section className="hero night">
      <div className="wide hero__grid">
        <h1>{program.t('start.title')}</h1>
        <div className="hero__side">
          <p className="hero__about">{text('hero.about')}</p>
          <div className="buttons">
            <a className="button button--main" href={DOWNLOAD}>
              <Download aria-hidden="true" />
              {text('hero.download')}
            </a>
            <a className="button" href="#demo">
              <MousePointerClick aria-hidden="true" />
              {text('hero.try')}
            </a>
          </div>
          <p className="hero__facts">{text('hero.facts')}</p>
        </div>
        <DiskMap />
      </div>
    </section>
  );
}
