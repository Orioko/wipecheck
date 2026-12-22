import type { BackupSummary, FailedCopy } from '../types.ts';
import { openBackup } from '../lib/backend.ts';
import { countLabel } from '../lib/format.ts';

interface BackupResultProps {
  summary: BackupSummary;
  show: (text: string) => string;
}

function Failure({ failure, show }: { failure: FailedCopy; show: (text: string) => string }) {
  const hiddenCount = failure.fileCount - failure.files.length;
  return (
    <div className="message message--error">
      <p>
        {show(failure.title)}: {show(failure.message)}
      </p>
      <ul className="backup__files">
        {failure.files.map((file) => (
          <li key={file} className="item__path">
            {show(file)}
          </li>
        ))}
      </ul>
      {hiddenCount > 0 && <p>{countLabel(hiddenCount, 'more file')}, all listed in manifest.json</p>}
    </div>
  );
}

export function BackupResult({ summary, show }: BackupResultProps) {
  const { copied, failed, folder, cancelled } = summary;
  return (
    <div className="backup__status" role="status">
      <p>
        {cancelled ? 'Stopped. Complete copies of ' : 'Saved '}
        {countLabel(copied, 'item')} {cancelled ? 'are in ' : 'to '}
        <span className="item__path">{show(folder)}</span>{' '}
        <button className="button button--link" type="button" onClick={() => void openBackup()}>
          Open folder
        </button>
      </p>
      {cancelled && <p className="muted">manifest.json lists what is still missing.</p>}
      {failed.length > 0 && (
        <div className="backup__failures">
          {failed.map((failure) => (
            <Failure key={`${failure.title}${failure.files[0]}`} failure={failure} show={show} />
          ))}
        </div>
      )}
    </div>
  );
}
