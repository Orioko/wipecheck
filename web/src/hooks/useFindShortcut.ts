import { useEffectEvent, useLayoutEffect } from 'react';

/** The search of the browser does not see closed cards, so this one takes its place. */
export function useFindShortcut(onFind: () => void): void {
  const find = useEffectEvent(onFind);

  /* Other effects wait until the screens have changed places, and by then the keys have already been pressed. */
  useLayoutEffect(() => {
    function handleKey(event: KeyboardEvent): void {
      /* AltGr counts as Ctrl and Alt, and types a character on some keyboards. */
      if (!(event.ctrlKey || event.metaKey) || event.altKey || event.code !== 'KeyF') return;
      event.preventDefault();
      find();
    }
    addEventListener('keydown', handleKey);
    return () => removeEventListener('keydown', handleKey);
  }, []);
}
