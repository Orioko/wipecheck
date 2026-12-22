import { useEffect } from 'react';

const WATCH_MS = 3000;

/** Runs when the screen opens, when the user returns to the window, and all the time while something new is expected. */
export function useRefresh(refresh: () => void, isExpecting: boolean): void {
  useEffect(() => {
    refresh();
    addEventListener('focus', refresh);
    return () => removeEventListener('focus', refresh);
  }, [refresh]);

  useEffect(() => {
    if (!isExpecting) return;
    const timer = setInterval(refresh, WATCH_MS);
    return () => clearInterval(timer);
  }, [isExpecting, refresh]);
}
