import { Check } from 'lucide-react';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';

export function DoneButton({ isDone, onChange }: { isDone: boolean; onChange: (isDone: boolean) => void }) {
  const { t } = useTranslation();
  return (
    <button className="task__done" type="button" aria-pressed={isDone} onClick={() => onChange(!isDone)}>
      <span className="task__tick">
        <Check aria-hidden="true" />
      </span>
      {t(isDone ? 'task.isDone' : 'task.markDone')}
    </button>
  );
}
