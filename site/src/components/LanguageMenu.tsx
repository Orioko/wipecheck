import { Languages } from 'lucide-react';
import { LANGUAGES, LOCALES } from '../../../web/src/i18n/locales.ts';
import { usePage } from '../PageContext.tsx';

export function LanguageMenu() {
  const { language, text, addresses } = usePage();
  return (
    <details className="languages" data-languages>
      <summary>
        <Languages aria-hidden="true" />
        <span className="visually-hidden">{text('nav.language')}</span>
        <span className="languages__name">{LOCALES[language].name}</span>
      </summary>
      <ul>
        {LANGUAGES.map((other) => (
          <li key={other}>
            <a
              href={addresses.page(other)}
              lang={other}
              hrefLang={other}
              aria-current={other === language ? 'page' : undefined}
            >
              {LOCALES[other].name}
            </a>
          </li>
        ))}
      </ul>
    </details>
  );
}
