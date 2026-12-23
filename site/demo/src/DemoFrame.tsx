import { folderOf } from '../../src/lib/addresses.ts';
import type { Disk } from './disk/Disk.ts';
import type { Outside } from './outside/Outside.ts';
import { OutsideWindows } from './outside/OutsideWindows.tsx';
import { useDemoTexts } from './useDemoTexts.ts';

/** Without the page around it nothing else says that this is a demo. */
const isAlone = window.parent === window;

/** What the demo adds to the program. */
export function DemoFrame({ outside, disk }: { outside: Outside; disk: Disk }) {
  const { language, text } = useDemoTexts();
  return (
    <>
      <OutsideWindows outside={outside} disk={disk} />
      {isAlone && (
        <aside className="demo-bar">
          {text('demo.isDemo')}
          <a href={`${import.meta.env.BASE_URL}${folderOf(language)}`}>{text('demo.back')}</a>
        </aside>
      )}
    </>
  );
}
