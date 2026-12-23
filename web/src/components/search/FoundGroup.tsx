import type { ReactNode } from 'react';

interface FoundGroupProps {
  title: string;
  note: string | null;
  children: ReactNode;
}

export function FoundGroup({ title, note, children }: FoundGroupProps) {
  return (
    <section className="found">
      <h3>{title}</h3>
      {note && <p className="dialog__note">{note}</p>}
      <div className="card">{children}</div>
    </section>
  );
}
