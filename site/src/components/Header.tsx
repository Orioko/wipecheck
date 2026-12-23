import type { TextKey } from '../i18n/texts.ts';
import { SOURCE } from '../lib/addresses.ts';
import { usePage } from '../PageContext.tsx';
import { LanguageMenu } from './LanguageMenu.tsx';
import { Logo } from './Logo.tsx';

const LINKS: [address: string, name: TextKey][] = [
  ['#demo', 'nav.demo'],
  ['#finds', 'nav.finds'],
  ['#story', 'nav.story'],
  ['#questions', 'nav.questions'],
  [SOURCE, 'nav.source'],
];

export function Header() {
  const { language, text, addresses } = usePage();
  return (
    <header className="header night">
      <a className="skip" href="#content">
        {text('nav.skip')}
      </a>
      <div className="wide header__row">
        <a className="brand" href={addresses.page(language)}>
          <Logo />
          Wipecheck
        </a>
        <nav className="header__links">
          {LINKS.map(([address, name]) => (
            <a key={address} href={address}>
              {text(name)}
            </a>
          ))}
        </nav>
        <LanguageMenu />
      </div>
    </header>
  );
}
