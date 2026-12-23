import { usePage } from '../PageContext.tsx';
import { StoryScene } from './StoryScene.tsx';

const STEPS = ['look', 'save', 'wipe', 'return'] as const;

export function Story() {
  const { text } = usePage();
  return (
    <section className="section" id="story">
      <div className="wide">
        <h2>{text('story.title')}</h2>
        <div className="story" data-story>
          <div className="story__scene">
            <StoryScene />
          </div>
          <ol className="story__steps">
            {STEPS.map((step) => (
              <li key={step} data-step={step}>
                <h3>{text(`story.${step}.title`)}</h3>
                <p>{text(`story.${step}.text`)}</p>
              </li>
            ))}
          </ol>
        </div>
      </div>
    </section>
  );
}
