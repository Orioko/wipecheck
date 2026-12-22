import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { FailedCopy } from '../../types.ts';
import { FileList } from '../ui/FileList.tsx';

export function CopyFailures({ failed, areNamesHidden }: { failed: FailedCopy[]; areNamesHidden: boolean }) {
  const { say } = useTranslation();
  return (
    <ul className="failures">
      {failed.map((failure, index) => (
        <li key={index}>
          <p>
            <b>{say(failure.title, areNamesHidden)}</b> {say(failure.message, areNamesHidden)}
          </p>
          <FileList {...failure} areNamesHidden={areNamesHidden} />
        </li>
      ))}
    </ul>
  );
}
