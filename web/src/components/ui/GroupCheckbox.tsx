import { useEffect, useRef } from 'react';

interface GroupCheckboxProps {
  label: string;
  checkedCount: number;
  count: number;
  isDisabled?: boolean;
  onChange: (isChecked: boolean) => void;
}

/** One checkbox for a whole group, with a dash when only a part is checked. */
export function GroupCheckbox({ label, checkedCount, count, isDisabled, onChange }: GroupCheckboxProps) {
  const input = useRef<HTMLInputElement>(null);
  const isFull = checkedCount === count;
  const isPartial = !isFull && checkedCount !== 0;

  useEffect(() => {
    if (input.current) input.current.indeterminate = isPartial;
  }, [isPartial]);

  return (
    <input
      ref={input}
      className="checkbox"
      type="checkbox"
      title={label}
      aria-label={label}
      checked={isFull}
      disabled={isDisabled}
      onChange={() => onChange(!isFull)}
    />
  );
}
