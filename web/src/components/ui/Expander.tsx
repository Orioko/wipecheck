import { ChevronDown, type LucideIcon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { Collapse } from './Collapse.tsx';
import { IconTile, type Tone } from './IconTile.tsx';

interface ExpanderProps {
  icon: LucideIcon;
  tone: Tone;
  title: string;
  note?: string;
  aside: ReactNode;
  isDone?: boolean;
  /** Something to press before the title, outside the button that opens the card. */
  lead?: ReactNode;
  children: ReactNode;
}

export function Expander({ icon, tone, title, note, aside, isDone, lead, children }: ExpanderProps) {
  const [isOpen, setIsOpen] = useState(false);
  const contentId = useId();
  return (
    <section className="card expander" data-open={isOpen}>
      <div className="expander__header">
        {lead}
        <button
          className="expander__button"
          type="button"
          aria-expanded={isOpen}
          aria-controls={contentId}
          onClick={() => setIsOpen(!isOpen)}
        >
          <IconTile icon={icon} tone={tone} isDone={isDone} />
          <span className="expander__text">
            <span className="expander__title">{title}</span>
            {note && <span className="expander__note">{note}</span>}
          </span>
          <span className="expander__aside">{aside}</span>
          <ChevronDown className="expander__arrow" aria-hidden="true" />
        </button>
      </div>
      <Collapse isOpen={isOpen} id={contentId}>
        {children}
      </Collapse>
    </section>
  );
}
