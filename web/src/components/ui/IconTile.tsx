import type { LucideIcon } from 'lucide-react';
import { DrawnCheck } from './DrawnCheck.tsx';

export type Tone = 'accent' | 'risk' | 'safe' | 'caution' | 'quiet';

interface IconTileProps {
  icon: LucideIcon;
  tone: Tone;
  /** Turns the tile over to a green tick. */
  isDone?: boolean;
}

export function IconTile({ icon: Icon, tone, isDone = false }: IconTileProps) {
  return (
    <span className={`tile tile--${isDone ? 'safe' : tone}`} aria-hidden="true">
      {isDone ? <DrawnCheck /> : <Icon />}
    </span>
  );
}
