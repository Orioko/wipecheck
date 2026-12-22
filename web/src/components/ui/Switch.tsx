import type { CSSProperties } from 'react';

interface SwitchProps<Id extends string> {
  name: string;
  legend: string;
  options: { id: Id; label: string }[];
  value: Id;
  isDisabled?: boolean;
  onChange: (id: Id) => void;
}

export function Switch<Id extends string>({ name, legend, options, value, isDisabled, onChange }: SwitchProps<Id>) {
  const place = { '--count': options.length, '--index': options.findIndex(({ id }) => id === value) };
  return (
    <fieldset className="switch" style={place as CSSProperties} disabled={isDisabled}>
      <legend className="visually-hidden">{legend}</legend>
      <span className="switch__thumb" aria-hidden="true" />
      {options.map(({ id, label }) => (
        <label key={id} className="switch__option">
          <input type="radio" name={name} checked={value === id} onChange={() => onChange(id)} />
          <span>{label}</span>
        </label>
      ))}
    </fieldset>
  );
}
