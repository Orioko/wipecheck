import { FileX } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Message } from '../../types.ts';
import { Expander } from '../ui/Expander.tsx';

/** Reminds that the copy does not have everything that was meant to be in it. */
export function AbsentCard({ titles, areNamesHidden }: { titles: Message[]; areNamesHidden: boolean }) {
  const { t, say } = useTranslation();
  return (
    <Expander
      icon={FileX}
      tone="caution"
      title={t('restore.absentTitle')}
      note={t('restore.absentNote')}
      aside={<b>{titles.length}</b>}
    >
      <ul className="items">
        {titles.map((title, index) => (
          <li key={index} className="item item--plain">
            {say(title, areNamesHidden)}
          </li>
        ))}
      </ul>
    </Expander>
  );
}
