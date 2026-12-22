import type { ReactNode } from 'react';

/** Grows and shrinks to the height of its content. */
export function Collapse({ isOpen, id, children }: { isOpen: boolean; id?: string; children: ReactNode }) {
  return (
    <div className="collapse" id={id} data-open={isOpen} inert={!isOpen}>
      <div className="collapse__content">{children}</div>
    </div>
  );
}
