import { Undo2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { NotNeededState } from '../../hooks/useNotNeeded.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';

const SHOWN_MS = 10_000;

interface LeftOutNoteProps {
  notNeeded: NotNeededState;
  areNamesHidden: boolean;
}

/** Lets the user take back what was left out. It goes by itself, but not from under the mouse or the keyboard. */
export function LeftOutNote({ notNeeded, areNamesHidden }: LeftOutNoteProps) {
  const { t, say } = useTranslation();
  const { latest, takeBack, forgetLatest } = notNeeded;
  const note = useRef<HTMLDivElement>(null);
  const undo = useRef<HTMLButtonElement>(null);
  const isShown = latest.length > 0;
  /* While the note goes, it still says what it was about. */
  const [items, setItems] = useState(latest);
  if (isShown && items !== latest) setItems(latest);

  useEffect(() => {
    if (!isShown) return;
    if (document.activeElement === document.body) undo.current?.focus({ preventScroll: true });
    const timer = setInterval(() => {
      if (!note.current?.matches(':hover, :has(:focus-visible)')) forgetLatest();
    }, SHOWN_MS);
    return () => clearInterval(timer);
  }, [isShown, latest, forgetLatest]);

  const [first] = items;
  const describe = () =>
    first && items.length === 1
      ? t('notNeeded.leftOutOne', { name: say(first.title, areNamesHidden && first.titleIsPrivate) })
      : t('notNeeded.leftOut', { count: items.length });

  return (
    <div className="left-out" ref={note} data-open={isShown} inert={!isShown}>
      <span role="status">{items.length > 0 && describe()}</span>
      <button className="button button--link" ref={undo} type="button" onClick={() => takeBack(latest)}>
        <Undo2 aria-hidden="true" />
        {t('notNeeded.undo')}
      </button>
    </div>
  );
}
