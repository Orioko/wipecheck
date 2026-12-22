import { ArrowRight, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { IconTile } from '../ui/IconTile.tsx';

interface PlanCardProps {
  icon: LucideIcon;
  title: string;
  note: string;
  /** Where the card leads to, if that is a place on the disk. */
  path?: ReactNode;
  isDisabled?: boolean;
  /** Most likely the reason why the program was opened. */
  isExpected?: boolean;
  onChoose: () => void;
}

export function PlanCard({ icon, title, note, path, isDisabled, isExpected = false, onChoose }: PlanCardProps) {
  return (
    <button className="card plan" type="button" data-expected={isExpected} disabled={isDisabled} onClick={onChoose}>
      <IconTile icon={icon} tone="accent" />
      <span className="plan__text">
        <span className="plan__title">{title}</span>
        <span className="plan__note">{note}</span>
        {path}
      </span>
      <ArrowRight className="plan__arrow" aria-hidden="true" />
    </button>
  );
}
