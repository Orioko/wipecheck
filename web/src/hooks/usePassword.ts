import { useEffect, useState } from 'react';
import { hasPassword, setPassword } from '../lib/backend.ts';

export type CopyPassword = ReturnType<typeof usePassword>;

/** The password of the next copies. The window only knows whether there is one. */
export function usePassword() {
  const [isSet, setIsSet] = useState(false);
  /** A copy must not start before it is clear whether it gets encrypted. */
  const [isChanging, setIsChanging] = useState(true);

  useEffect(() => {
    hasPassword()
      .then(setIsSet, () => {})
      .finally(() => setIsChanging(false));
  }, []);

  async function change(password: string | null): Promise<void> {
    setIsChanging(true);
    try {
      await setPassword(password);
      setIsSet(password !== null);
    } finally {
      setIsChanging(false);
    }
  }

  return { isSet, isChanging, change };
}
