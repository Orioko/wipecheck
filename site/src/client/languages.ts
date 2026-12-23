const primary = (language: string) => language.split('-')[0]!.toLowerCase();

/** A click next to the menu, the way of the keyboard out of it, or Escape closes it. */
export function closeOutside(menu: HTMLDetailsElement): void {
  addEventListener('click', ({ target }) => {
    if (!menu.contains(target as Node)) menu.open = false;
  });
  menu.addEventListener('focusout', ({ relatedTarget }) => {
    if (relatedTarget && !menu.contains(relatedTarget as Node)) menu.open = false;
  });
  menu.addEventListener('keydown', ({ key }) => {
    if (key !== 'Escape') return;
    menu.open = false;
    menu.querySelector('summary')!.focus();
  });
}

/** Offers the page in the language of the browser instead of leading there without asking. */
export function offerLanguage(offer: HTMLElement): void {
  const links = new Map([...offer.querySelectorAll('a')].map((link) => [primary(link.hreflang), link]));
  const here = primary(document.documentElement.lang);
  const preferred = navigator.languages.map(primary).find((language) => language === here || links.has(language));
  const link = links.get(preferred ?? here);
  if (!link) return;
  link.hidden = false;
  offer.hidden = false;
}
