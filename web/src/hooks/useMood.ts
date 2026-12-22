import { useLayoutEffect } from 'react';

type Mood = 'calm' | 'risk' | 'safe';

/** Colours the light behind the window: warm while something can be lost, green when all is done. */
export function useMood(mood: Mood): void {
  useLayoutEffect(() => {
    document.documentElement.dataset.mood = mood;
  }, [mood]);
}
