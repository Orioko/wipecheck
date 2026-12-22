import { maskText } from '../../lib/maskText.ts';

/** One line with the whole path in the tooltip. */
export function FilePath({ path, isHidden }: { path: string; isHidden: boolean }) {
  const shown = isHidden ? maskText(path) : path;
  return (
    <span className="path" title={shown}>
      {shown}
    </span>
  );
}
