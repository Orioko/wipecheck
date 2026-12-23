import { ArrowRight } from 'lucide-react';
import type { ReactNode } from 'react';

interface PlanCardProps {
  /** A picture or an icon. */
  image: ReactNode;
  title: string;
  note: string;
  /** Where the card leads to, if that is a place on the disk. */
  path?: ReactNode;
  isDisabled?: boolean;
  /** Most likely the reason why the program was opened. */
  isExpected?: boolean;
  onChoose: () => void;
}

export function PlanCard({ image, title, note, path, isDisabled, isExpected = false, onChoose }: PlanCardProps) {
  return (
    <button className="card plan" type="button" data-expected={isExpected} disabled={isDisabled} onClick={onChoose}>
      {image}
      <span className="plan__text">
        <span className="plan__title">{title}</span>
        <span className="plan__note">{note}</span>
        {path}
      </span>
      <ArrowRight className="plan__arrow" aria-hidden="true" />
    </button>
  );
}
