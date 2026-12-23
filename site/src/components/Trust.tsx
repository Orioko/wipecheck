import { EyeOff, FileCheck, PencilOff } from 'lucide-react';
import { usePage } from '../PageContext.tsx';

/** Whoever lets a stranger's program look at all files asks for these first. */
const PROMISES = [
  ['reads', PencilOff],
  ['private', EyeOff],
  ['checked', FileCheck],
] as const;
const MORE = ['open', 'limits', 'source'] as const;

export function Trust() {
  const { text } = usePage();
  return (
    <section className="section section--panel" id="trust">
      <div className="wide">
        <h2>{text('trust.title')}</h2>
        <dl className="promises">
          {PROMISES.map(([id, Icon]) => (
            <div key={id}>
              <Icon aria-hidden="true" />
              <dt>{text(`trust.${id}.title`)}</dt>
              <dd>{text(`trust.${id}.text`)}</dd>
            </div>
          ))}
        </dl>
        <dl className="facts">
          {MORE.map((id) => (
            <div key={id}>
              <dt>{text(`trust.${id}.title`)}</dt>
              <dd>{text(`trust.${id}.text`)}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}
