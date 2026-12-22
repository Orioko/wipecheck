import type { BackupState } from '../hooks/useBackup.ts';
import type { Advice } from '../lib/backupAdvice.ts';
import { formatBytes, maskText } from '../lib/format.ts';
import { BackupResult } from './BackupResult.tsx';

interface BackupStatusProps {
  state: BackupState;
  advice: Advice | null;
  areNamesHidden: boolean;
}

export function BackupStatus({ state, advice, areNamesHidden }: BackupStatusProps) {
  const show = (text: string) => (areNamesHidden ? maskText(text) : text);
  if (state.status === 'copying' || state.status === 'stopping') {
    const copied = Math.min(state.copiedBytes, state.totalBytes);
    return (
      <div className="backup__status backup__progress">
        <progress value={copied} max={Math.max(state.totalBytes, 1)} aria-label="Copy progress" />
        <span>
          {formatBytes(copied)} of {formatBytes(state.totalBytes)}
        </span>
        <span className="muted">
          {show(state.label)}, {state.done + 1} of {state.total}
        </span>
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
  if (state.status === 'finished') return <BackupResult summary={state.summary} show={show} />;
  if (!advice) return null;
  return <p className={`backup__status ${advice.isWarning ? 'backup__status--warning' : 'muted'}`}>{advice.text}</p>;
}
