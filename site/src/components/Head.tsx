import { LANGUAGES } from '../../../web/src/i18n/locales.ts';
import { usePage } from '../PageContext.tsx';

/** What search engines and messengers show of the page. */
export function Head() {
  const { language, text, addresses } = usePage();
  const [title, description] = [text('meta.title'), text('meta.description')];
  return (
    <>
      <title>{title}</title>
      <meta name="description" content={description} />
      <link rel="canonical" href={addresses.fullPage(language)} />
      {LANGUAGES.map((other) => (
        <link key={other} rel="alternate" hrefLang={other} href={addresses.fullPage(other)} />
      ))}
      <link rel="alternate" hrefLang="x-default" href={addresses.fullPage('en')} />
      <meta property="og:type" content="website" />
      <meta property="og:url" content={addresses.fullPage(language)} />
      <meta property="og:title" content={title} />
      <meta property="og:description" content={description} />
      <meta property="og:image" content={addresses.preview} />
      <meta name="twitter:card" content="summary_large_image" />
    </>
  );
}
