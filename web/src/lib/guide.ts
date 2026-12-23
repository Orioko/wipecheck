import type { InterfaceKey } from '../i18n/locales.ts';
import type { Translator } from '../i18n/translator.ts';
import type { BackupSummary, Category, ReportItem } from '../types.ts';
import { groupByCategory, type CategoryGroup } from './categories.ts';
import { escapeHtml } from './escapeHtml.ts';
import guideStyles from './guideStyles.ts';

/** Categories without a line here are never copied. */
const HOW_TO: Partial<Record<Category, InterfaceKey>> = {
  secrets: 'guide.secrets',
  code: 'guide.code',
  notes: 'guide.notes',
  files: 'guide.files',
  browsers: 'guide.browsers',
  games: 'guide.games',
  settings: 'guide.settings',
  apps: 'guide.apps',
};

/** The page moves together with the copy, so it links to the folders next to it. */
const linkTo = (place: string) => `./${place.split('\\').map(encodeURIComponent).join('/')}/`;

const tag = (name: string, text: string, className = '') =>
  `<${name}${className && ` class="${className}"`}>${escapeHtml(text)}</${name}>`;

/** An example for one file. The result does not go to the drive with the copy, where anybody could read it. */
const OPEN_BY_HAND = 'age -d -i wipecheck-key.age -o "$HOME\\notes.txt" "files\\Documents\\notes.txt.age"';

export interface CopyOrder {
  items: ReportItem[];
  /** What would be lost as well, but no copy can hold it. */
  byHand: ReportItem[];
}

/** Says how to put the files of one copy back. Opens in a browser on any PC, also without Wipecheck. */
export function composeGuide({ items, byHand }: CopyOrder, summary: BackupSummary, translator: Translator): string {
  const { t, say, formatDate, language } = translator;
  const { places, saved } = summary;
  const complete = new Set(saved);
  const copied = items.filter(({ id }) => places[id] !== undefined);

  function showItem({ id, title, path, reason, detail }: ReportItem): string {
    const mark = complete.has(id) ? '' : ` ${tag('strong', t('guide.incomplete'))}`;
    const link = `<a href="${escapeHtml(linkTo(places[id]!))}">${escapeHtml(say(title))}</a>`;
    const content = [reason, ...(detail ? [detail] : [])].map((text) => tag('small', say(text))).join('');
    const place = path && `<small>${escapeHtml(t('guide.place'))} ${tag('code', path)}</small>`;
    return `<li>${link}${mark}${content}${place}</li>`;
  }

  function showGroup({ id, items: group }: CategoryGroup): string {
    const howTo = HOW_TO[id];
    const isFromWindows = id === 'settings' && group.some((item) => item.path === '');
    const windows = isFromWindows ? tag('p', t('guide.windowsSettings')) : '';
    const heading = tag('h2', t(`category.${id}`)) + (howTo ? tag('p', t(howTo)) : '') + windows;
    return `<section>${heading}<ul>${group.map(showItem).join('')}</ul></section>`;
  }

  function showSecrecy(): string {
    if (summary.isEncrypted) {
      const command = `<pre>${tag('code', OPEN_BY_HAND)}</pre>`;
      return `<div class="warning">${tag('p', t('guide.encrypted'))}${tag('p', t('guide.encryptedByHand'))}${command}</div>`;
    }
    return copied.some((item) => item.sensitive) ? tag('p', t('guide.private'), 'warning') : '';
  }

  function showMissing(): string {
    const list = byHand.map(({ title, reason }) => `<li>${tag('b', say(title))}${tag('small', say(reason))}</li>`);
    const heading = tag('h2', t('guide.missingTitle')) + tag('p', t('guide.missing'));
    return `<section class="missing">${heading}${list.length > 0 ? `<ul>${list.join('')}</ul>` : ''}</section>`;
  }

  return `<!doctype html>
<html lang="${language}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
${tag('title', t('guide.open'))}
<style>${guideStyles}</style>
</head>
<body>
${tag('h1', t('guide.open'))}
${tag('p', t('guide.saved', { date: formatDate(new Date()) }))}
${tag('p', t(summary.hasProgram ? 'guide.autoBeside' : 'guide.auto', { button: t('plan.restore') }), 'quick')}
${tag('p', t('guide.about'))}
${showSecrecy()}
${showMissing()}
${groupByCategory(copied).map(showGroup).join('\n')}
</body>
</html>
`;
}
