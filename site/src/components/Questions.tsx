import { ChevronDown } from 'lucide-react';
import { answerId, QUESTIONS, type Question } from '../lib/questions.ts';
import { usePage } from '../PageContext.tsx';
import { WarningAnswer } from './WarningAnswer.tsx';

function Answer({ question }: { question: Question }) {
  const { text, program } = usePage();
  if (question === 'warning') return <WarningAnswer />;
  return text(`questions.${question}.text`, { part: program.t('unknown.title') })
    .split('\n')
    .map((paragraph) => <p key={paragraph}>{paragraph}</p>);
}

export function Questions() {
  const { text } = usePage();
  return (
    <section className="section" id="questions">
      <div className="wide questions">
        <h2>{text('questions.title')}</h2>
        <div className="questions__list">
          {QUESTIONS.map((question, index) => (
            <details key={question} open={index === 0}>
              <summary>
                <h3>{text(`questions.${question}.title`)}</h3>
                <ChevronDown aria-hidden="true" />
              </summary>
              <div className="questions__answer" id={answerId(question)}>
                <Answer question={question} />
              </div>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}
