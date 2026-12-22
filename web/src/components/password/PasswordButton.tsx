import { LockKeyhole } from 'lucide-react';
import { useRef, useState } from 'react';
import type { CopyPassword } from '../../hooks/usePassword.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CopyFolder } from '../../lib/copy.ts';
import { Dialog } from '../ui/Dialog.tsx';
import { NewPasswordForm } from './NewPasswordForm.tsx';

interface PasswordButtonProps {
  password: CopyPassword;
  /** What was copied before. */
  folders: CopyFolder[];
  isDisabled: boolean;
}

export function PasswordButton({ password, folders, isDisabled }: PasswordButtonProps) {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const firstField = useRef<HTMLInputElement>(null);
  return (
    <>
      <button className="button button--link" type="button" disabled={isDisabled} onClick={() => setIsOpen(true)}>
        <LockKeyhole aria-hidden="true" />
        {t(password.isSet ? 'password.change' : 'password.add')}
      </button>
      <Dialog title={t(password.isSet ? 'password.change' : 'password.title')} isOpen={isOpen} onClose={() => setIsOpen(false)} firstFocus={firstField}>
        {/* What was typed does not outlive the dialog. */}
        <NewPasswordForm
          key={String(isOpen)}
          password={password}
          folders={folders}
          firstField={firstField}
          onDone={() => setIsOpen(false)}
        />
      </Dialog>
    </>
  );
}
