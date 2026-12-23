import { FolderX, SearchX } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { listUnchecked } from '../../lib/unchecked.ts';
import type { ScanReport } from '../../types.ts';
import { Expander } from '../ui/Expander.tsx';
import { Section } from '../ui/Section.tsx';
import { UncheckedRows } from './UncheckedRows.tsx';

/** Reminds that the report does not cover everything. */
export function UncheckedSection({ report, areNamesHidden }: { report: ScanReport; areNamesHidden: boolean }) {
  const { t } = useTranslation();
  const places = listUnchecked(report);
  const groups = [
    { icon: SearchX, title: t('problems.title'), places: places.filter(({ message }) => message) },
    { icon: FolderX, title: t('skipped.title'), places: places.filter(({ message }) => !message) },
  ].filter((group) => group.places.length > 0);
  if (groups.length === 0) return null;
  return (
    <Section title={t('unchecked.title')} note={t('unchecked.note')}>
      {groups.map((group) => (
        <Expander key={group.title} icon={group.icon} tone="caution" title={group.title} aside={<b>{group.places.length}</b>}>
          <UncheckedRows places={group.places} areNamesHidden={areNamesHidden} />
        </Expander>
      ))}
    </Section>
  );
}
