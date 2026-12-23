import { Expand, Minus, Square, X } from 'lucide-react';
import type { Act } from '../../demo/src/answers.ts';
import type { TextKey } from '../i18n/texts.ts';
import { usePage } from '../PageContext.tsx';
import { Logo } from './Logo.tsx';

const FRAME = 'demo-window';
const ACTS: [act: Act, name: TextKey][] = [
  ['before', 'demo.before'],
  ['after', 'demo.after'],
];

/** The real window of the program. Only the PC behind it is made up. */
export function DemoSection() {
  const { language, text, addresses } = usePage();
  return (
    <section className="section">
      <div className="wide" id="demo">
        <div className="demo__intro">
          <h2>{text('demo.title')}</h2>
          <p className="section__note">{text('demo.note')}</p>
        </div>
        <noscript>
          <p className="section__note">{text('demo.needsScript')}</p>
        </noscript>
        <div className="demo" data-demo>
          <nav className="tabs" aria-label={text('demo.tabs')}>
            {ACTS.map(([act, name], index) => (
              <a
                key={act}
                href={addresses.demo(language, act)}
                target={FRAME}
                aria-current={index === 0 ? 'true' : undefined}
                data-demo-act
              >
                {text(name)}
              </a>
            ))}
          </nav>
          <a className="demo__open" href={addresses.demo(language, 'before')} data-demo-open>
            <Expand aria-hidden="true" />
            {text('demo.open')}
          </a>
          <div className="window">
            <div className="window__bar" aria-hidden="true">
              <Logo />
              Wipecheck
              <span className="window__buttons">
                <Minus />
                <Square />
                <X />
              </span>
            </div>
            <iframe name={FRAME} title={text('demo.window')} data-src={addresses.demo(language, 'before')} />
            <a className="window__cover" href={addresses.demo(language, 'before')} data-demo-open>
              <span className="button button--main">
                <Expand aria-hidden="true" />
                {text('demo.open')}
              </span>
            </a>
          </div>
        </div>
      </div>
    </section>
  );
}
