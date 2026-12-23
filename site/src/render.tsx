import { renderToStaticMarkup } from 'react-dom/server';
import type { Language } from '../../web/src/i18n/locales.ts';
import { DemoSection } from './components/DemoSection.tsx';
import { Ending } from './components/Ending.tsx';
import { Finds } from './components/Finds.tsx';
import { Head } from './components/Head.tsx';
import { Header } from './components/Header.tsx';
import { Hero } from './components/Hero.tsx';
import { LanguageOffer } from './components/LanguageOffer.tsx';
import { Questions } from './components/Questions.tsx';
import { Story } from './components/Story.tsx';
import { Trust } from './components/Trust.tsx';
import { createPage, PageContext } from './PageContext.tsx';

/** Both parts of the page as plain HTML, so it can be read without a script. */
export function renderPage(language: Language, base: string): { head: string; body: string } {
  const page = createPage(language, base);
  return {
    head: renderToStaticMarkup(
      <PageContext value={page}>
        <Head />
      </PageContext>,
    ),
    body: renderToStaticMarkup(
      <PageContext value={page}>
        <LanguageOffer />
        <Header />
        <main id="content">
          <Hero />
          <DemoSection />
          <Finds />
          <Story />
          <Trust />
          <Questions />
        </main>
        <Ending />
      </PageContext>,
    ),
  };
}
