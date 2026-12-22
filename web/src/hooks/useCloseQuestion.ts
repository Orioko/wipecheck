import { useEffect, useState } from 'react';
import { watchClosing } from '../lib/backend.ts';

/** Asks before the window closes in the middle of saving. The question goes away when there is nothing left to stop. */
export function useCloseQuestion(isSaving: boolean) {
  const [isAsked, setIsAsked] = useState(false);
  useEffect(() => watchClosing(() => setIsAsked(true)), []);
  useEffect(() => {
    if (!isSaving) setIsAsked(false);
  }, [isSaving]);
  return { isAsked, dismiss: () => setIsAsked(false) };
}
