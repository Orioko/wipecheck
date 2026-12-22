import type { CopyPassword } from '../../hooks/usePassword.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CopyFolder } from '../../lib/copy.ts';
import type { ReportItem } from '../../types.ts';
import { PasswordButton } from './PasswordButton.tsx';

interface PasswordAdviceProps {
  pending: ReportItem[];
  password: CopyPassword;
  /** What was copied before. */
  folders: CopyFolder[];
  isBusy: boolean;
}

/** Who will be able to open the copy. */
export function PasswordAdvice({ pending, password, folders, isBusy }: PasswordAdviceProps) {
  const { t } = useTranslation();
  const isAtRisk = !password.isSet && pending.some((item) => item.sensitive);
  return (
    <div className="password-advice">
      {isAtRisk && <p className="dock__caution">{t('advice.notEncrypted')}</p>}
      {password.isSet && <p>{t('password.isSet')}</p>}
      <PasswordButton password={password} folders={folders} isDisabled={isBusy} />
    </div>
  );
}
