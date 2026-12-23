import { usePage } from '../PageContext.tsx';

const HOME = 'C:\\Users\\sam';

const FINDS = [
  { id: 'code', place: `${HOME}\\projects\\shop-api` },
  { id: 'keys', place: `${HOME}\\.ssh` },
  { id: 'saves', place: `${HOME}\\Documents\\My Games` },
  { id: 'browser', place: `${HOME}\\AppData\\Local\\Google\\Chrome` },
  { id: 'wifi', place: 'C:\\ProgramData\\Microsoft\\Wlansvc' },
  { id: 'notes', place: `${HOME}\\Second Brain` },
  { id: 'stray', place: 'C:\\Recordings' },
  { id: 'apps', place: `${HOME}\\AppData\\Roaming` },
] as const;

export function Finds() {
  const { text } = usePage();
  return (
    <section className="section section--panel" id="finds">
      <div className="wide">
        <h2>{text('finds.title')}</h2>
        <p className="section__note">{text('finds.note')}</p>
        <ul className="finds">
          {FINDS.map(({ id, place }) => (
            <li key={id}>
              <h3>{text(`finds.${id}.title`)}</h3>
              <p>{text(`finds.${id}.text`)}</p>
              <code>{place}</code>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
