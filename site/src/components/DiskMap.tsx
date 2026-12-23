import { RotateCcw } from 'lucide-react';
import type { TextKey } from '../i18n/texts.ts';
import { layOutDrive, type Cell, type CellKind } from '../lib/diskMap.ts';
import { usePage } from '../PageContext.tsx';

const LEGEND: [kind: CellKind, name: TextKey][] = [
  ['only', 'legend.only'],
  ['online', 'legend.online'],
  ['returns', 'legend.returns'],
];

function Square({ cell: { kind, item } }: { cell: Cell }) {
  const { program } = usePage();
  if (!item) return <i className={kind} />;
  return (
    <i className={kind} data-title={program.say(item.title)} data-note={program.say(item.reason)} data-path={item.path} />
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
      <div className="map__cells" aria-hidden="true" data-map-cells>
        {cells.map((cell, index) => (
          <Square key={index} cell={cell} />
        ))}
      </div>
      <div className="map__status" aria-hidden="true">
        <p className="map__find" data-map-find data-reading={text('map.reading', { drive: 'C:' })}>
          <strong>{text('map.done', { count })}</strong>
          <span>{text('map.hint')}</span>
        </p>
        <ul className="legend">
          {LEGEND.map(([kind, name]) => (
            <li key={kind}>
              <i className={kind} />
              {text(name)}
            </li>
          ))}
        </ul>
      </div>
      <button className="map__again" type="button" data-map-again hidden>
        <RotateCcw aria-hidden="true" />
        {text('map.again')}
      </button>
    </figure>
  );
}
