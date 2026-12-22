/** The page has to look right without the files of the program. */
export default `
:root { color-scheme: light dark; --line: light-dark(#d8dde6, #3a4150); --muted: light-dark(#566072, #a5afc0); }
body { counter-reset: step; max-width: 44rem; margin: 0 auto; padding: 3rem 1.5rem; font: 1rem/1.6 "Segoe UI", system-ui, sans-serif; }
h1 { margin: 0 0 0.5rem; font-size: 2rem; line-height: 1.2; }
h2 { margin: 0; font-size: 1.25rem; }
section { margin-top: 1.5rem; padding: 1.25rem 1.5rem; border: 1px solid var(--line); border-radius: 0.75rem; }
section:not(.missing) { counter-increment: step; }
section:not(.missing) h2::before { content: counter(step) ". "; }
section > p { margin: 0.25rem 0 0; color: var(--muted); }
ul { margin: 1rem 0 0; padding: 0; list-style: none; }
li { padding: 0.6rem 0; border-top: 1px solid var(--line); }
li small { display: block; color: var(--muted); font-size: 0.85rem; overflow-wrap: anywhere; }
li code { font-size: 1em; user-select: all; }
li strong { margin-left: 0.5rem; color: light-dark(#a14400, #ffb27a); font-size: 0.85rem; }
.warning { padding: 0.9rem 1.1rem; border-radius: 0.75rem; background: light-dark(#fff1dc, #40301a); }
.warning p { margin: 0 0 0.6rem; }
pre { margin: 0; overflow-x: auto; }
@media print {
  body { max-width: none; padding: 0; font-size: 0.85rem; }
  li { break-inside: avoid; }
}
`;
