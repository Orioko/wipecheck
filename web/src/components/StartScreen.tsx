interface StartScreenProps {
  error: string | null;
  onStart: () => void;
}

export function StartScreen({ error, onStart }: StartScreenProps) {
  return (
    <main className="intro">
      <h1>What would you lose if you wiped this PC today?</h1>
      <p>
        Wipecheck looks for things that exist only on this computer: unpushed code, <code>.env</code> files, SSH keys,
        game saves, notes and folders that no cloud covers.
      </p>
      <button className="button" type="button" onClick={onStart}>
        Scan this PC
      </button>
      {error && (
        <p className="message message--error" role="alert">
          The scan stopped: {error}
        </p>
      )}
      <p className="intro__note">The scan only reads. It changes nothing, and nothing is sent to the internet.</p>
    </main>
  );
}
