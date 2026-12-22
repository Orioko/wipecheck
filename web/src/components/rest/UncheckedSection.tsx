import { FolderX, SearchX } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { ScanReport } from '../../types.ts';
import { Expander } from '../ui/Expander.tsx';
import { FilePath } from '../ui/FilePath.tsx';
import { Section } from '../ui/Section.tsx';

/** Reminds that the report does not cover everything. */
export function UncheckedSection({ report, areNamesHidden }: { report: ScanReport; areNamesHidden: boolean }) {
  const { t, say } = useTranslation();
  const { problems, skipped } = report;
  if (problems.length + skipped.length === 0) return null;
  return (
    <Section title={t('unchecked.title')} note={t('unchecked.note')}>
      {problems.length > 0 && (
        <Expander icon={SearchX} tone="caution" title={t('problems.title')} aside={<b>{problems.length}</b>}>
          <ul className="items">
            {problems.map(({ path, message }) => (
              <li key={`${path} ${message.key}`} className="item item--plain">
                <span>{say(message, areNamesHidden)}</span>
                <FilePath path={path} isHidden={areNamesHidden} />
              </li>
            ))}
          </ul>
        </Expander>
      )}
      {skipped.length > 0 && (
        <Expander icon={FolderX} tone="caution" title={t('skipped.title')} aside={<b>{skipped.length}</b>}>
          <ul className="items">
            {skipped.map((folder) => (
              <li key={folder} className="item item--plain">
                <FilePath path={folder} isHidden={areNamesHidden} />
              </li>
            ))}
          </ul>
        </Expander>
      )}
    </Section>
  );
}
