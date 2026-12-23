import { useEffect, useEffectEvent } from 'react';

/** The search of the browser does not see closed cards, so this one takes its place. */
export function useFindShortcut(onFind: () => void): void {
  const find = useEffectEvent(onFind);

  useEffect(() => {
    function handleKey(event: KeyboardEvent): void {
      if (!(event.ctrlKey || event.metaKey) || event.code !== 'KeyF' || document.querySelector('dialog[open]')) return;
      event.preventDefault();
      find();
    }
    addEventListener('keydown', handleKey);
    return () => removeEventListener('keydown', handleKey);
  }, []);
}
