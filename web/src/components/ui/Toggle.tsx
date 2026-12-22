import { useId, type ReactNode } from 'react';

interface ToggleProps {
  label: ReactNode;
  note?: string;
  isOn: boolean;
  isDisabled?: boolean;
  onChange: (isOn: boolean) => void;
}

export function Toggle({ label, note, isOn, isDisabled, onChange }: ToggleProps) {
  const noteId = useId();
  return (
    <label className="row">
      <span className="row__text">
        <span>{label}</span>
        {note && (
          <span id={noteId} className="row__note">
            {note}
          </span>
        )}
      </span>
      <input
        className="toggle"
        type="checkbox"
        role="switch"
        aria-describedby={note ? noteId : undefined}
        checked={isOn}
        disabled={isDisabled}
        onChange={(event) => onChange(event.target.checked)}
      />
    </label>
  );
}
