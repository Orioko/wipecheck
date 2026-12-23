import { RotateCcw } from 'lucide-react';
import type { TextKey } from '../i18n/texts.ts';
import { layOutDrive, type Cell, type CellKind } from '../lib/diskMap.ts';
import { usePage } from '../PageContext.tsx';

const LEGEND: [kind: CellKind, name: TextKey][] = [
  ['only', 'legend.only'],
  ['online', 'legend.online'],
  ['returns', 'legend.returns'],
  ['free', 'legend.free'],
];

function Square({ cell: { kind, item } }: { cell: Cell }) {
  const { program } = usePage();
  if (!item) return <i className={kind} aria-hidden="true" />;
  const [title, note] = [program.say(item.title), program.say(item.reason)];
  return (
    <button
      className={kind}
      type="button"
      aria-label={`${title}. ${note}`}
      data-title={title}
      data-note={note}
      data-path={item.path}
    />
  );
}

/** Drive C: as a map. A scan goes over it square by square and names what exists only there. */
export function DiskMap() {
  const { text } = usePage();
  const cells = layOutDrive();
  const count = cells.filter(({ kind }) => kind === 'only').length;
  return (
    <figure className="map" data-map>
      <figcaption className="visually-hidden">{text('map.about', { count })}</figcaption>
      <p className="map__title">{text('map.title')}</p>
      <div className="map__cells" data-map-cells>
        {cells.map((cell, index) => (
          <Square key={index} cell={cell} />
        ))}
      </div>
      <div className="map__status">
        <p className="map__find" aria-hidden="true" data-map-find data-reading={text('map.reading', { drive: 'C:' })}>
          <strong>{text('map.done', { count })}</strong>
          <span className="map__hint">{text('map.hint')}</span>
        </p>
        <button className="map__again" type="button" aria-disabled="true" data-map-again>
          <RotateCcw aria-hidden="true" />
          {text('map.again')}
        </button>
      </div>
      <ul className="legend" aria-hidden="true">
        {LEGEND.map(([kind, name]) => (
          <li key={kind}>
            <i className={kind} />
            {text(name)}
          </li>
        ))}
      </ul>
    </figure>
  );
}
