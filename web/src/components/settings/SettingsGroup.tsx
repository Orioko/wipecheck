import type { ReactNode } from 'react';

export function SettingsGroup({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <section className="settings__group">
      <h3>{title}</h3>
      {note && <p className="settings__note">{note}</p>}
      <div className="card rows">{children}</div>
    </section>
  );
}
