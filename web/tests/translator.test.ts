import assert from 'node:assert/strict';
import { test } from 'node:test';
import { resolveLanguage } from '../src/i18n/language.ts';
import { createTranslator } from '../src/i18n/translator.ts';
import type { Message } from '../src/types.ts';

const english = createTranslator('en');
const russian = createTranslator('ru');

test('counts take the form that the language needs', () => {
  const projects = (count: number) => russian.t('verdict.projects', { count });
  assert.deepEqual([1, 3, 11, 21].map(projects), [
    '1 проект с кодом',
    '3 проекта с кодом',
    '11 проектов с кодом',
    '21 проект с кодом',
  ]);
});

test('messages inside messages are translated too', () => {
  const state: Message = { key: 'list', args: { parts: [{ key: 'onlyCopy' }, { key: 'stashes', args: { count: 2 } }] } };
  const repo: Message = { key: 'repoInCloud', args: { cloud: 'OneDrive', state } };
  assert.equal(english.say(repo), 'In OneDrive. No online remote, this is the only copy, 2 stashes');
  assert.equal(russian.say(repo), 'Лежит в OneDrive. Копии в интернете нет, эта единственная, 2 записи в stash');
});

test('hiding names keeps the wording, numbers and public names', () => {
  const submodule: Message = {
    key: 'submoduleAtRisk',
    args: { name: 'libs/core', state: { key: 'unpushedCommits', args: { count: 12 } } },
  };
  assert.equal(english.say(submodule, true), 'Submodule ••••/••••: 12 unpushed commits');
  const file: Message = { key: 'inCloud', args: { what: { key: 'plain', args: { text: 'secret' } }, cloud: 'Dropbox' } };
  assert.equal(english.say(file, true), '••••••, in Dropbox');
});

test('braces in names stay as they are', () => {
  const title: Message = { key: 'ignoredFilesOf', args: { name: '{count} $& {name}' } };
  assert.equal(english.say(title), '{count} $& {name} (ignored files)');
});

test('sizes follow the language', () => {
  const size = 1.5 * 1024 ** 3;
  assert.equal(english.formatBytes(size), '1.5 GB');
  assert.equal(russian.formatBytes(size), '1,5 ГБ');
  assert.equal(createTranslator('fr').formatBytes(size), '1,5 Go');
  assert.equal(english.formatBytes(999), '999 B');
});

test('Windows decides the language until the user does', () => {
  assert.equal(resolveLanguage(null, ['ru-RU', 'en-US']), 'ru');
  assert.equal(resolveLanguage(null, ['uk', 'pt-PT']), 'pt-BR');
  assert.equal(resolveLanguage(null, ['zh-Hant-TW']), 'zh-CN');
  assert.equal(resolveLanguage(null, ['uk']), 'en');
  assert.equal(resolveLanguage('de', ['ru-RU']), 'de');
  assert.equal(resolveLanguage('removed-language', ['ru-RU']), 'ru');
});
