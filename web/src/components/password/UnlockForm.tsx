import { useEffect, useState, type RefObject, type SyntheticEvent } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { PasswordField } from './PasswordField.tsx';

export interface UnlockFormProps {
  onUnlock: (password: string) => Promise<void>;
  /** Opens the rest without the encrypted copies. */
  onSkip?: () => void;
  areNamesHidden: boolean;
  field: RefObject<HTMLInputElement | null>;
}

export function UnlockForm({ onUnlock, onSkip, areNamesHidden, field }: UnlockFormProps) {
  const { t, say } = useTranslation();
  const [text, setText] = useState('');
  const [tried, setTried] = useState('');
  const [isShown, setIsShown] = useState(false);
  const { run, error, isRunning } = useAction(onUnlock);
  const problem = isRunning || text !== tried ? null : error;

  /* The next attempt can be typed at once. */
  useEffect(() => {
    if (!error) return;
    field.current?.focus();
    field.current?.select();
  }, [error, field]);

  function submit(event: SyntheticEvent): void {
    event.preventDefault();
    if (text === '' || isRunning) return;
    setTried(text);
    run(text);
  }

  return (
    <form className="password-form" onSubmit={submit}>
      <p className="dialog__note">{t('password.enterNote')}</p>
      <PasswordField
        label={t('password.field')}
        value={text}
        onChange={setText}
        isShown={isShown}
        onShow={setIsShown}
        hint={problem ? say(problem, areNamesHidden) : ''}
        isWrong={problem !== null}
        isLocked={isRunning}
        input={field}
      />
      <div className="dialog__buttons">
        {onSkip && (
          <button className="button button--soft" type="button" disabled={isRunning} onClick={onSkip}>
            {t('password.skip')}
          </button>
        )}
        <button className="button" type="submit" disabled={text === '' || isRunning}>
          {t(isRunning ? 'password.opening' : 'password.open')}
        </button>
      </div>
    </form>
  );
}
