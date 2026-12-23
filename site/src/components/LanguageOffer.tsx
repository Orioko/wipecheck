import { LANGUAGES } from '../../../web/src/i18n/locales.ts';
import { createTexts } from '../i18n/texts.ts';
import { usePage } from '../PageContext.tsx';

/** One link for every other language. The script shows the one that the visitor prefers. */
export function LanguageOffer() {
  const { language, addresses } = usePage();
  return (
    <div className="offer" data-offer hidden>
      {LANGUAGES.filter((other) => other !== language).map((other) => (
        <a key={other} href={addresses.page(other)} lang={other} hrefLang={other} hidden>
          {createTexts(other)('nav.offer')}
        </a>
      ))}
    </div>
  );
}
