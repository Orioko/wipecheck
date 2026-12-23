import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Unchecked } from '../../lib/unchecked.ts';
import { FilePath } from '../ui/FilePath.tsx';

export function UncheckedRows({ places, areNamesHidden }: { places: Unchecked[]; areNamesHidden: boolean }) {
  const { say } = useTranslation();
  return (
    <ul className="items">
      {places.map(({ path, message }) => (
        <li key={`${path} ${message?.key}`} className="item item--plain">
          {message && <span>{say(message, areNamesHidden)}</span>}
          <FilePath path={path} isHidden={areNamesHidden} />
        </li>
      ))}
    </ul>
  );
}
