import type { ReactNode } from 'react';

interface SectionProps {
  /** Lets other parts of the page lead here. */
  id?: string;
  title: string;
  note?: string | undefined;
  children: ReactNode;
}

export function Section({ id, title, note, children }: SectionProps) {
  return (
    <section className="section" id={id} tabIndex={id ? -1 : undefined}>
      <header className="section__heading">
        <h2>{title}</h2>
        {note && <p>{note}</p>}
      </header>
      <div className="cards">{children}</div>
    </section>
  );
}
