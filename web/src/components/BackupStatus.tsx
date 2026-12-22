import type { BackupState } from '../hooks/useBackup.ts';
import type { Advice } from '../lib/backupAdvice.ts';
import { countLabel, maskText } from '../lib/format.ts';

interface BackupStatusProps {
  state: BackupState;
  advice: Advice | null;
  areNamesHidden: boolean;
}

export function BackupStatus({ state, advice, areNamesHidden }: BackupStatusProps) {
  const show = (text: string) => (areNamesHidden ? maskText(text) : text);
  if (state.status === 'copying') {
    return (
      <div className="backup__status" role="status">
        <progress value={state.done} max={state.total} /> {show(state.label)}, {state.done + 1} of {state.total}
      </div>
    );
  }
  if (state.status === 'failed') {
    return (
      <p className="message message--error" role="alert">
        {show(state.message)}
      </p>
    );
  }
  if (state.status === 'finished') {
    const { copied, failed, folder } = state.summary;
    return (
      <div className="backup__status" role="status">
        <p>
          Saved {countLabel(copied, 'item')} to <span className="item__path">{show(folder)}</span>
        </p>
        {failed.map((item) => (
          <p key={item.title} className="message message--error">
            {show(item.title)}: {show(item.message)}
          </p>
        ))}
      </div>
    );
  }
  if (!advice) return null;
  return <p className={`backup__status ${advice.isWarning ? 'backup__status--warning' : 'muted'}`}>{advice.text}</p>;
}
