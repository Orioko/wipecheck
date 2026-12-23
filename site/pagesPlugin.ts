import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { runnerImport, type Plugin } from 'vite';
import { folderOf } from './src/lib/addresses.ts';
import { LANGUAGES, type Language } from '../web/src/i18n/locales.ts';

type Renderer = typeof import('./src/render.tsx');

const RENDERER = path.resolve(import.meta.dirname, 'src/render.tsx');

const languageOf = (address: string, base: string) =>
  LANGUAGES.find((language) => address.split('?')[0] === `${base}${folderOf(language)}`);

/** Functions keep `$` in the texts as it is. */
export const fillPage = (template: string, language: Language, { head, body }: ReturnType<Renderer['renderPage']>) =>
  template
    .replace('lang="en"', () => `lang="${language}"`)
    .replace('<!--head-->', () => head)
    .replace('<!--body-->', () => body);

/** Turns the one template into a page for every language. */
export function languagePages(): Plugin {
  let base = '/';
  return {
    name: 'language-pages',

    configResolved(config) {
      base = config.base;
    },

    configureServer(server) {
      server.middlewares.use(async (request, response, next) => {
        const language = languageOf(request.url ?? '', base);
        if (!language) return next();
        try {
          const { renderPage } = (await server.ssrLoadModule(RENDERER)) as Renderer;
          const file = await readFile(path.join(server.config.root, 'index.html'), 'utf8');
          const page = fillPage(file, language, renderPage(language, base));
          response.setHeader('Content-Type', 'text/html');
          response.end(await server.transformIndexHtml('/index.html', page));
        } catch (error) {
          next(error);
        }
      });
    },

    async writeBundle({ dir }) {
      const folder = dir!;
      const { module } = await runnerImport<Renderer>(RENDERER);
      const template = await readFile(path.join(folder, 'index.html'), 'utf8');
      await Promise.all(
        LANGUAGES.map(async (language) => {
          const target = path.join(folder, folderOf(language));
          await mkdir(target, { recursive: true });
          await writeFile(path.join(target, 'index.html'), fillPage(template, language, module.renderPage(language, base)));
        }),
      );
    },
  };
}
