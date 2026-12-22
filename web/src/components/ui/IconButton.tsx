import type { LucideIcon } from 'lucide-react';

interface IconButtonProps {
  icon: LucideIcon;
  label: string;
  isPressed?: boolean;
  isDisabled?: boolean;
  className?: string;
  onClick: () => void;
}

export function IconButton({ icon: Icon, label, isPressed, isDisabled, className = '', onClick }: IconButtonProps) {
  return (
    <button
      className={`icon-button ${className}`}
      type="button"
      title={label}
      aria-label={label}
      aria-pressed={isPressed}
      disabled={isDisabled}
      onClick={onClick}
    >
      <Icon aria-hidden="true" />
    </button>
  );
}
