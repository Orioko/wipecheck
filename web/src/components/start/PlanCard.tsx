import { ArrowRight, type LucideIcon } from 'lucide-react';
import { IconTile } from '../ui/IconTile.tsx';

interface PlanCardProps {
  icon: LucideIcon;
  title: string;
  note: string;
  onChoose: () => void;
}

export function PlanCard({ icon, title, note, onChoose }: PlanCardProps) {
  return (
    <button className="card plan" type="button" onClick={onChoose}>
      <IconTile icon={icon} tone="accent" />
      <span className="plan__text">
        <span className="plan__title">{title}</span>
        <span className="plan__note">{note}</span>
      </span>
      <ArrowRight className="plan__arrow" aria-hidden="true" />
    </button>
  );
}
