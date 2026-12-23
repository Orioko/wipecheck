import { useEffect, useRef, useState } from 'react';
import { resolveLanguage } from '../../../web/src/i18n/language.ts';
import { useSettings } from '../../../web/src/settings/SettingsProvider.tsx';
import { createTexts } from '../../src/i18n/texts.ts';
import { folderOf } from '../../src/lib/addresses.ts';

const NOTICE_MS = 4500;

/** Without the page around it nothing else says that this is a demo. */
const isAlone = window.parent === window;

/** `attempts` tells of buttons that lead out of the program. */
export function DemoFrame({ attempts }: { attempts: EventTarget }) {
  const { settings } = useSettings();
  const language = resolveLanguage(settings.language, navigator.languages);
  const text = createTexts(language);
  const notice = useRef<HTMLParagraphElement>(null);
  const [count, setCount] = useState(0);

  useEffect(() => {
    const showNotice = () => setCount((known) => known + 1);
    attempts.addEventListener('leave', showNotice);
    return () => attempts.removeEventListener('leave', showNotice);
  }, [attempts]);

  /* A popover lies above the dialogs of the program. Opening it again brings it above a newer one. */
  useEffect(() => {
    const element = notice.current;
    if (count === 0 || !element) return;
    element.showPopover?.();
    const timer = setTimeout(() => element.hidePopover?.(), NOTICE_MS);
    return () => {
      clearTimeout(timer);
      element.hidePopover?.();
    };
  }, [count]);

  return (
    <>
      <p className="demo-notice" popover="manual" role="status" ref={notice}>
        {count > 0 && text('demo.outside')}
      </p>
      {isAlone && (
        <aside className="demo-bar">
          {text('demo.isDemo')}
          <a href={`${import.meta.env.BASE_URL}${folderOf(language)}`}>{text('demo.back')}</a>
        </aside>
      )}
    </>
  );
}
