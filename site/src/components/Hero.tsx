import { MousePointerClick } from 'lucide-react';
import { usePage } from '../PageContext.tsx';
import { DiskMap } from './DiskMap.tsx';
import { Downloads } from './Downloads.tsx';

export function Hero() {
  const { text, program } = usePage();
  return (
    <section className="hero night">
      <div className="wide hero__grid">
        <h1>{program.t('start.title')}</h1>
        <div className="hero__side">
          <p className="hero__about">{text('hero.about')}</p>
          <Downloads />
          <a className="hero__try" href="#demo">
            <MousePointerClick aria-hidden="true" />
            {text('hero.try')}
          </a>
        </div>
        <DiskMap />
      </div>
    </section>
  );
}
