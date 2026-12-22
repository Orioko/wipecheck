import { useState, type FormEvent } from 'react';
import type { ReportItem } from '../types.ts';
import type { Backup } from '../hooks/useBackup.ts';
import { pickFolder } from '../lib/backend.ts';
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
  backup: Backup;
}

export function BackupBar(props: BackupBarProps) {
  const { selected, suggestedDestination, areNamesHidden, backup } = props;
  const [destination, setDestination] = useState(suggestedDestination);
  const advice = getAdvice({ ...props, destination });

  function changeDestination(value: string): void {
    setDestination(value);
    backup.reset();
  }

  async function handleBrowse(): Promise<void> {
    const folder = await pickFolder();
    if (folder) changeDestination(folder);
  }

  function handleSubmit(event: FormEvent): void {
    event.preventDefault();
    void backup.start(selected.map((item) => item.id), destination);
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
            disabled={backup.isBusy}
            onChange={(event) => changeDestination(event.target.value)}
          />
        </label>
        <button className="button button--quiet" type="button" disabled={backup.isBusy} onClick={handleBrowse}>
          Browse
        </button>
        {backup.isBusy ? (
          <button className="button" type="button" disabled={backup.state.status === 'stopping'} onClick={backup.stop}>
            {backup.state.status === 'stopping' ? 'Stopping' : 'Stop'}
          </button>
        ) : (
          <button className="button" type="submit" disabled={selected.length === 0 || destination.trim() === ''}>
            Save a copy
          </button>
        )}
      </div>
      <BackupStatus state={backup.state} advice={advice} areNamesHidden={areNamesHidden} />
    </form>
  );
}
