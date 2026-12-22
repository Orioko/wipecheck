import { ChevronDown, type LucideIcon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';
import { Collapse } from './Collapse.tsx';
import { IconTile, type Tone } from './IconTile.tsx';

interface ExpanderProps {
  /** Lets other parts of the page lead here. */
  id?: string;
  icon: LucideIcon;
  tone: Tone;
  title: string;
  note?: string;
  aside?: ReactNode;
  isDone?: boolean;
  /** Something to press before the title, outside the button that opens the card. */
  lead?: ReactNode;
  /** Opens the card when it becomes true. */
  needsUser?: boolean;
  /** Stands under the title and stays in sight also when the card is closed. */
  bar?: ReactNode;
  children: ReactNode;
}

export function Expander(props: ExpanderProps) {
  const { id, icon, tone, title, note, aside, isDone, lead, needsUser = false, bar, children } = props;
  const [isOpen, setIsOpen] = useState(needsUser);
  const [neededUser, setNeededUser] = useState(needsUser);
  const contentId = useId();
  if (needsUser !== neededUser) {
    setNeededUser(needsUser);
    if (needsUser) setIsOpen(true);
  }
  return (
    <section className="card expander" id={id} tabIndex={id ? -1 : undefined} data-open={isOpen}>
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
      {bar}
      <Collapse isOpen={isOpen} id={contentId}>
        {children}
      </Collapse>
    </section>
  );
}
