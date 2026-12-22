import { useState, type FormEvent } from 'react';
import type { ReportItem } from '../types.ts';
import { useBackup } from '../hooks/useBackup.ts';
import { getAdvice } from '../lib/backupAdvice.ts';
import { countLabel, formatBytes, totalBytes } from '../lib/format.ts';
import type { Scenario } from '../lib/places.ts';
import { BackupStatus } from './BackupStatus.tsx';

interface BackupBarProps {
  selected: ReportItem[];
  scenario: Scenario;
  systemDrive: string;
  suggestedDestination: string;
  areNamesHidden: boolean;
}

export function BackupBar(props: BackupBarProps) {
  const { selected, suggestedDestination, areNamesHidden } = props;
  const [destination, setDestination] = useState(suggestedDestination);
  const { state, start, reset } = useBackup();
  const isCopying = state.status === 'copying';
  const advice = getAdvice({ ...props, destination });

  function handleDestinationChange(value: string): void {
    setDestination(value);
    reset();
  }

  function handleSubmit(event: FormEvent): void {
    event.preventDefault();
    void start(selected.map((item) => item.id), destination);
  }

  return (
    <form className="backup" onSubmit={handleSubmit}>
      <div className="backup__row">
        <p className="backup__total">
          <b>{countLabel(selected.length, 'item')}</b> selected, {formatBytes(totalBytes(selected))}
        </p>
        <label className="backup__field">
          <span>Copy to</span>
          <input
            value={destination}
            placeholder="E:\backup"
            spellCheck={false}
            disabled={isCopying}
            onChange={(event) => handleDestinationChange(event.target.value)}
          />
        </label>
        <button className="button" type="submit" disabled={isCopying || selected.length === 0 || destination.trim() === ''}>
          {isCopying ? 'Copying' : 'Save a copy'}
        </button>
      </div>
      <BackupStatus state={state} advice={advice} areNamesHidden={areNamesHidden} />
    </form>
  );
}
