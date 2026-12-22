import type { Scenario } from '../lib/places.ts';

interface ToolbarProps {
  scenario: Scenario;
  systemDrive: string;
  areNamesHidden: boolean;
  isBusy: boolean;
  onScenarioChange: (scenario: Scenario) => void;
  onHideNamesChange: (areHidden: boolean) => void;
  onRescan: () => void;
}

export function Toolbar(props: ToolbarProps) {
  const scenarios: { id: Scenario; label: string }[] = [
    { id: 'reinstall', label: `Reinstall Windows (${props.systemDrive} only)` },
    { id: 'newPc', label: 'Move to a new PC (all drives)' },
  ];
  return (
    <header className="toolbar">
      <span className="toolbar__name">Wipecheck</span>
      <fieldset className="switch" disabled={props.isBusy}>
        <legend className="visually-hidden">What are you planning?</legend>
        {scenarios.map(({ id, label }) => (
          <label key={id} className="switch__option">
            <input type="radio" name="scenario" checked={props.scenario === id} onChange={() => props.onScenarioChange(id)} />
            <span>{label}</span>
          </label>
        ))}
      </fieldset>
      <label className="toolbar__check">
        <input type="checkbox" checked={props.areNamesHidden} onChange={(event) => props.onHideNamesChange(event.target.checked)} />
        Hide names for a screenshot
      </label>
      <button className="button button--quiet" type="button" disabled={props.isBusy} onClick={props.onRescan}>
        Scan again
      </button>
    </header>
  );
}
