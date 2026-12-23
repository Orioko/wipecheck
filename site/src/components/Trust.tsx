import { CodeXml, EyeOff, FileCheck, FolderOpen, MessageCircleQuestionMark, PencilOff } from 'lucide-react';
import { usePage } from '../PageContext.tsx';

const FACTS = [
  ['reads', PencilOff],
  ['private', EyeOff],
  ['checked', FileCheck],
  ['open', FolderOpen],
  ['limits', MessageCircleQuestionMark],
  ['source', CodeXml],
] as const;

export function Trust() {
  const { text } = usePage();
  return (
    <section className="section section--panel" id="trust">
      <div className="wide">
        <h2>{text('trust.title')}</h2>
        <dl className="facts">
          {FACTS.map(([id, Icon]) => (
            <div key={id}>
              <Icon aria-hidden="true" />
              <dt>{text(`trust.${id}.title`)}</dt>
              <dd>{text(`trust.${id}.text`)}</dd>
            </div>
          ))}
        </dl>
      </div>
    </section>
  );
}
