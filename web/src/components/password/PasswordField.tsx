import { Eye, EyeOff } from 'lucide-react';
import { useId, type RefObject } from 'react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { IconButton } from '../ui/IconButton.tsx';

interface PasswordFieldProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
  isShown: boolean;
  /** Only the first of two fields has the button. */
  onShow?: (isShown: boolean) => void;
  /** What a good password needs, or what is wrong with this one. */
  hint: string;
  isWrong?: boolean;
  isNew?: boolean;
  /** While the password is being used. The keyboard stays in the field. */
  isLocked: boolean;
  input?: RefObject<HTMLInputElement | null>;
}

export function PasswordField(props: PasswordFieldProps) {
  const { label, value, onChange, isShown, onShow, hint, isWrong = false, isNew = false, isLocked, input } = props;
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="password">
      <label htmlFor={id}>{label}</label>
      <div className="password__box">
        <input
          ref={input}
          id={id}
          type={isShown ? 'text' : 'password'}
          value={value}
          readOnly={isLocked}
          autoComplete={isNew ? 'new-password' : 'off'}
          autoCapitalize="off"
          spellCheck={false}
          aria-invalid={isWrong}
          aria-describedby={`${id}-hint`}
          onChange={(event) => onChange(event.target.value)}
        />
        {onShow && (
          <IconButton
            icon={isShown ? EyeOff : Eye}
            label={t('password.show')}
            isPressed={isShown}
            onClick={() => onShow(!isShown)}
          />
        )}
      </div>
      <p className={`password__hint ${isWrong ? 'password__hint--wrong' : ''}`} id={`${id}-hint`} aria-live="polite">
        {hint}
      </p>
    </div>
  );
}
