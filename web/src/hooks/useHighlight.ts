import { useEffect, type RefObject } from 'react';
import { findWords } from '../lib/search.ts';

/** The styles know the marked words by this name. */
const NAME = 'found';

function* textsIn(container: HTMLElement, places: string): Generator<Text> {
  for (const place of container.querySelectorAll(places)) {
    const walker = document.createTreeWalker(place, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) yield walker.currentNode as Text;
  }
}

function toRange(text: Text, [start, end]: [number, number]): Range {
  const range = new Range();
  range.setStart(text, start);
  range.setEnd(text, end);
  return range;
}

/** Marks the words of a query without touching the elements that show them. */
export function useHighlight(container: RefObject<HTMLElement | null>, places: string, query: string): void {
  useEffect(() => {
    const element = container.current;
    if (!element || !('highlights' in CSS)) return;

    function mark(): void {
      const ranges = [...textsIn(element!, places)].flatMap((text) =>
        findWords(text.data, query).map((found) => toRange(text, found)),
      );
      CSS.highlights.set(NAME, new Highlight(...ranges));
    }
    mark();
    /* A long list adds rows later. */
    const observer = new MutationObserver(mark);
    observer.observe(element, { childList: true, subtree: true });
    return () => {
      observer.disconnect();
      CSS.highlights.delete(NAME);
    };
  }, [container, places, query]);
}
