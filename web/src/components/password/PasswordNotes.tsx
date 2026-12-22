import { EyeOff, History, KeyRound, TriangleAlert } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { findSecrecy, type CopyFolder } from '../../lib/copy.ts';

/** What people have to know before they rely on a password. */
export function PasswordNotes({ folders }: { folders: CopyFolder[] }) {
  const { t } = useTranslation();
  return (
    <ul className="password-form__notes">
      <li className="password-form__warning">
        <TriangleAlert aria-hidden="true" />
        {t('password.note')}
      </li>
      <li>
        <KeyRound aria-hidden="true" />
        {t('password.keep')}
      </li>
      <li>
        <EyeOff aria-hidden="true" />
        {t('password.visible')}
      </li>
      {folders.length > 0 && (
        <li>
          <History aria-hidden="true" />
          {t(findSecrecy(folders) === 'open' ? 'password.earlier' : 'password.earlierLocked')}
        </li>
      )}
    </ul>
  );
}
