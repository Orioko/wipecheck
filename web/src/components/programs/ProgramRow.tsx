import { useId } from 'react';
import type { InterfaceKey } from '../../i18n/locales.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { canInstall, stateOfProgram, type InstallOutcomes, type ProgramState } from '../../lib/programs.ts';
import type { ProgramChoice } from '../../types.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';

const STATES: Partial<Record<ProgramState, InterfaceKey>> = {
  installing: 'programs.installing',
  installed: 'programs.installed',
  alreadyThere: 'programs.alreadyThere',
  needsRestart: 'programs.needsRestart',
};

/** The colour of the row, as in the report about losses. */
const SAVED: Record<ProgramState, 'no' | 'partly' | 'yes'> = {
  ready: 'no',
  installing: 'no',
  failed: 'no',
  needsRestart: 'partly',
  installed: 'yes',
  alreadyThere: 'yes',
};

interface ProgramRowProps {
  program: ProgramChoice;
  outcomes: InstallOutcomes;
  isTicked: boolean;
  isBusy: boolean;
  onTick: (isTicked: boolean) => void;
}

export function ProgramRow({ program, outcomes, isTicked, isBusy, onTick }: ProgramRowProps) {
  const { t, say } = useTranslation();
  const titleId = useId();
  const state = stateOfProgram(program, outcomes);
  const outcome = outcomes.get(program.id);
  const text = STATES[state];
  const isOpen = canInstall(program, outcomes);

  function renderMark() {
    if (state === 'installing') return <span className="spinner" aria-hidden="true" />;
    if (!isOpen) return <DrawnCheck />;
    return (
      <input
        className="checkbox"
        type="checkbox"
        aria-labelledby={titleId}
        checked={isTicked}
        disabled={isBusy}
        onChange={(event) => onTick(event.target.checked)}
      />
    );
  }

  return (
    <li className="item" data-saved={SAVED[state]}>
      <label className="item__label">
        <span className="item__mark">{renderMark()}</span>
        <span className="item__text">
          <span className="item__title" id={titleId}>
            {program.name}
          </span>
          {outcome?.state === 'failed' && <span className="item__caution">{say(outcome.message)}</span>}
        </span>
      </label>
      {text && <span className="item__size">{t(text)}</span>}
    </li>
  );
}
