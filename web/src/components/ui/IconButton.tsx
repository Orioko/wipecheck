import type { LucideIcon } from 'lucide-react';

interface IconButtonProps {
  icon: LucideIcon;
  label: string;
  /** What the button belongs to, where a list has many with the same label. */
  about?: string;
  isPressed?: boolean;
  isDisabled?: boolean;
  className?: string;
  onClick: () => void;
}

export function IconButton({ icon: Icon, label, about, isPressed, isDisabled, className = '', onClick }: IconButtonProps) {
  return (
    <button
      className={`icon-button ${className}`}
      type="button"
      title={label}
      aria-label={about ? `${label}: ${about}` : label}
      aria-pressed={isPressed}
      disabled={isDisabled}
      onClick={onClick}
    >
      <Icon aria-hidden="true" />
    </button>
  );
}
