import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { runnerImport } from 'vite';
import { LANGUAGES } from '../../web/src/i18n/locales.ts';
import { fillPage } from '../pagesPlugin.ts';
import { INSTALLER, PORTABLE } from '../src/lib/downloads.ts';

type Renderer = typeof import('../src/render.tsx');

const SITE = path.resolve(import.meta.dirname, '..');
const { module } = await runnerImport<Renderer>(path.join(SITE, 'src/render.tsx'));
const pages = LANGUAGES.map((language) => ({ language, ...module.renderPage(language, '/wipecheck/') }));

const valuesOf = (html: string, attribute: string) =>
  [...html.matchAll(new RegExp(` ${attribute}="([^"]*)"`, 'g'))].map((match) => match[1]!);

for (const { language, head, body } of pages) {
  test(`the ${language} page is complete`, () => {
    assert.doesNotMatch(head + body, /undefined|\[object|\{\w+\}/);
    assert.equal(body.match(/<h1/g)?.length, 1);
    assert.equal(valuesOf(head, 'hrefLang').length, LANGUAGES.length + 1);
  });

  test(`links inside of the ${language} page lead somewhere`, () => {
    const ids = valuesOf(body, 'id');
    assert.equal(new Set(ids).size, ids.length, 'an id is used twice');
    const targets = valuesOf(body, 'href').filter((href) => href.startsWith('#'));
    assert.ok(targets.length > 3);
    for (const target of targets) assert.ok(ids.includes(target.slice(1)), target);
  });

  test(`both files can be downloaded from the top and the end of the ${language} page`, () => {
    const links = valuesOf(body, 'href');
    for (const file of [INSTALLER, PORTABLE]) assert.equal(links.filter((link) => link === file).length, 2);
  });

  test(`the demo opens in ${language}`, () => {
    const demos = [...valuesOf(body, 'href'), ...valuesOf(body, 'data-src')].filter((href) => href.includes('/demo/'));
    assert.ok(demos.length >= 3);
    for (const demo of demos) assert.ok(demo.includes(`lang=${language}&amp;`), demo);
  });
}

test('the template turns into a page of the language', () => {
  const template = readFileSync(path.join(SITE, 'index.html'), 'utf8');
  for (const { language, head, body } of pages) {
    const page = fillPage(template, language, { head, body });
    assert.equal(valuesOf(page, 'lang')[0], language);
    assert.ok(page.includes(head) && page.includes(body));
    assert.doesNotMatch(page, /<!--/);
  }
});

test('the page has the icon of the program', () => {
  const read = (file: string) => readFileSync(path.join(SITE, file), 'utf8');
  assert.equal(read('public/icon.svg'), read('../web/public/icon.svg'));
});
