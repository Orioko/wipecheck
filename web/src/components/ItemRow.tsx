import type { ReportItem } from '../types.ts';
import { formatBytes, maskText } from '../lib/format.ts';

interface ItemRowProps {
  item: ReportItem;
  areNamesHidden: boolean;
  selection?: { isSelected: boolean; onChange: (isSelected: boolean) => void };
}

export function ItemRow({ item, areNamesHidden, selection }: ItemRowProps) {
  const show = (text: string) => (areNamesHidden ? maskText(text) : text);
  const title = item.titleIsPrivate ? show(item.title) : item.title;
  const isByHand = selection && !item.canCopy;

  return (
    <li className="item">
      <label className="item__label">
        {selection && item.canCopy && (
          <input type="checkbox" checked={selection.isSelected} onChange={(event) => selection.onChange(event.target.checked)} />
        )}
        <span className="item__title">{title}</span>
        {item.sensitive && <span className="tag">Private</span>}
        {isByHand && <span className="tag">By hand</span>}
      </label>
      <span className="item__size">{item.sizeBytes === null ? '' : formatBytes(item.sizeBytes)}</span>
      <div className="item__text">
        <p>{item.reason}</p>
        {item.detail && <p className="muted">{show(item.detail)}</p>}
        {item.manualStep && <p className="muted">{item.manualStep}</p>}
        <p className="item__path">{show(item.path)}</p>
      </div>
    </li>
  );
}
