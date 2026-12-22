import { useRef, useState, type RefObject, type SyntheticEvent } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import type { CopyPassword } from '../../hooks/usePassword.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { CopyFolder } from '../../lib/copy.ts';
import { findProblem, SHORTEST_PASSWORD } from '../../lib/password.ts';
import { ErrorNote } from '../ui/ErrorNote.tsx';
import { PasswordField } from './PasswordField.tsx';
import { PasswordNotes } from './PasswordNotes.tsx';

interface NewPasswordFormProps {
  password: CopyPassword;
  /** What was copied before. */
  folders: CopyFolder[];
  firstField: RefObject<HTMLInputElement | null>;
  onDone: () => void;
}

export function NewPasswordForm({ password, folders, firstField, onDone }: NewPasswordFormProps) {
  const { t } = useTranslation();
  const [text, setText] = useState('');
  const [repeated, setRepeated] = useState('');
  const [isShown, setIsShown] = useState(false);
  const [isTried, setIsTried] = useState(false);
  const secondField = useRef<HTMLInputElement>(null);
  const { run, error, isRunning } = useAction(async (next: string | null) => {
    await password.change(next);
    onDone();
  });
  const problem = findProblem(text, repeated);
  /* Nobody is told about a mistake while still typing. */
  const isDifferent = problem === 'different' && (isTried || repeated.length >= text.length);

  function submit(event: SyntheticEvent): void {
    event.preventDefault();
    if (isRunning) return;
    if (!problem) return run(text);
    setIsTried(true);
    (problem === 'short' ? firstField : secondField).current?.focus();
  }

  return (
    <form className="password-form" onSubmit={submit}>
      <PasswordNotes folders={folders} />
      <PasswordField
        label={t('password.field')}
        value={text}
        onChange={setText}
        isShown={isShown}
        onShow={setIsShown}
        hint={t('password.short', { count: SHORTEST_PASSWORD })}
        isWrong={isTried && problem === 'short'}
        isNew
        isLocked={isRunning}
        input={firstField}
      />
      <PasswordField
        label={t('password.repeat')}
        value={repeated}
        onChange={setRepeated}
        isShown={isShown}
        hint={isDifferent ? t('password.different') : ''}
        isWrong={isDifferent}
        isNew
        isLocked={isRunning}
        input={secondField}
      />
      <ErrorNote error={error} />
      <div className="dialog__buttons">
        {password.isSet && (
          <button
            className="button button--link password-form__remove"
            type="button"
            disabled={isRunning}
            onClick={() => run(null)}
          >
            {t('password.remove')}
          </button>
        )}
        <button className="button" type="submit" disabled={isRunning}>
          {isRunning ? t('password.saving') : t(password.isSet ? 'password.change' : 'password.add')}
        </button>
      </div>
    </form>
  );
}
