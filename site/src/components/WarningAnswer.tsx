import { RELEASE } from '../lib/addresses.ts';
import { usePage } from '../PageContext.tsx';

export function WarningAnswer() {
  const { text } = usePage();
  return (
    <>
      <p>{text('questions.warning.text')}</p>
      <ol className="questions__steps">
        <li>{text('questions.warning.more')}</li>
        <li>{text('questions.warning.run')}</li>
      </ol>
      <p>{text('questions.warning.blocked')}</p>
      <p>
        {text('questions.warning.check')} <a href={RELEASE}>{text('download.files')}</a>
      </p>
    </>
  );
}
