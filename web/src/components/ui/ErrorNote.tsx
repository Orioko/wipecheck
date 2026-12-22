import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Message } from '../../types.ts';

export function ErrorNote({ error, isHidden = false }: { error: Message | null; isHidden?: boolean }) {
  const { say } = useTranslation();
  return (
    error && (
      <p className="notice notice--risk" role="alert">
        {say(error, isHidden)}
      </p>
    )
  );
}
