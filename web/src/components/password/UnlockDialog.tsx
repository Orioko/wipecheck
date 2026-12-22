import { useRef } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { Dialog } from '../ui/Dialog.tsx';
import { UnlockForm, type UnlockFormProps } from './UnlockForm.tsx';

interface UnlockDialogProps extends Omit<UnlockFormProps, 'field'> {
  isOpen: boolean;
  onClose: () => void;
}

export function UnlockDialog({ isOpen, onClose, ...form }: UnlockDialogProps) {
  const { t } = useTranslation();
  const field = useRef<HTMLInputElement>(null);
  return (
    <Dialog title={t('password.enterTitle')} isOpen={isOpen} onClose={onClose} firstFocus={field}>
      {/* What was typed does not outlive the dialog. */}
      <UnlockForm key={String(isOpen)} field={field} {...form} />
    </Dialog>
  );
}
