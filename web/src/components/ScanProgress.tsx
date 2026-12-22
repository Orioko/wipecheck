interface ScanProgressProps {
  label: string;
  done: number;
  total: number;
}

const BLOCKS = 120;

export function ScanProgress({ label, done, total }: ScanProgressProps) {
  const filled = Math.round((done / total) * BLOCKS);
  return (
    <main className="intro">
      <h1>Scanning this PC</h1>
      <div className="map" role="progressbar" aria-label="Scan progress" aria-valuemin={0} aria-valuemax={total} aria-valuenow={done}>
        {Array.from({ length: BLOCKS }, (_, index) => (
          <span key={index} className={`map__block map__block--${index < filled ? 'checked' : 'empty'}`} />
        ))}
      </div>
      <p aria-live="polite">
        {done === 0 ? label : `Checked: ${label}`}
        <span className="muted"> · {done} of {total}</span>
      </p>
      <p className="intro__note">Large drives can take a few minutes.</p>
    </main>
  );
}
