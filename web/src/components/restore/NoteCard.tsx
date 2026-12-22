import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { IconTile, type Tone } from '../ui/IconTile.tsx';

interface NoteCardProps {
  icon: LucideIcon;
  tone: Tone;
  title: string;
  note: string;
  action?: ReactNode;
  children?: ReactNode;
}

/** A card that shows everything at once and has nothing to tick. */
export function NoteCard({ icon, tone, title, note, action, children }: NoteCardProps) {
  return (
    <section className="card note">
      <IconTile icon={icon} tone={tone} />
      <div className="note__text">
        <h3 className="expander__title">{title}</h3>
        <p className="expander__note">{note}</p>
        {children}
      </div>
      {action}
    </section>
  );
}
