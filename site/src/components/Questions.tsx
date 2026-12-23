import { ChevronDown } from 'lucide-react';
import { usePage } from '../PageContext.tsx';

const QUESTIONS = ['warning', 'missed', 'cannot', 'backup', 'password', 'system'] as const;

export function Questions() {
  const { text, program } = usePage();
  return (
    <section className="section" id="questions">
      <div className="wide questions">
        <h2>{text('questions.title')}</h2>
        <div className="questions__list">
          {QUESTIONS.map((id, index) => (
            <details key={id} open={index === 0}>
              <summary>
                <h3>{text(`questions.${id}.title`)}</h3>
                <ChevronDown aria-hidden="true" />
              </summary>
              <p>{text(`questions.${id}.text`, { part: program.t('unknown.title') })}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}
