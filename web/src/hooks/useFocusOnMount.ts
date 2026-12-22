import { useEffect, useRef } from 'react';

/** Tells a screen reader that the screen has changed, and lets the keyboard go on from its beginning. */
export function useFocusOnMount<Element extends HTMLElement>() {
  const element = useRef<Element>(null);
  useEffect(() => element.current?.focus({ preventScroll: true }), []);
  return element;
}
