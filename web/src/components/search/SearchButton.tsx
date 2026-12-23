import { Search } from 'lucide-react';
import { useDeferredValue, useRef, useState } from 'react';
import { useFindShortcut } from '../../hooks/useFindShortcut.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { Dialog } from '../ui/Dialog.tsx';
import { IconButton } from '../ui/IconButton.tsx';
import { SearchResults, type SearchResultsProps } from './SearchResults.tsx';

export type SearchScope = Omit<SearchResultsProps, 'query'>;

export function SearchButton({ scope }: { scope: SearchScope }) {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [query, setQuery] = useState('');
  const shownQuery = useDeferredValue(query);
  const field = useRef<HTMLInputElement>(null);

  function open(): void {
    setQuery('');
    setIsOpen(true);
  }

  function openByKey(): void {
    if (isOpen) {
      field.current?.focus();
      field.current?.select();
    } else if (!document.querySelector('dialog[open]')) open();
  }
  useFindShortcut(openByKey);

  return (
    <>
      <IconButton icon={Search} label={t('search.title')} onClick={open} />
      <Dialog title={t('search.title')} isOpen={isOpen} onClose={() => setIsOpen(false)} firstFocus={field}>
        <label className="search">
          <Search aria-hidden="true" />
          <span className="visually-hidden">{t('search.field')}</span>
          <input
            ref={field}
            type="search"
            placeholder={t('search.field')}
            value={query}
            spellCheck={false}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
        <p className="dialog__note">{t('search.note')}</p>
        {isOpen && <SearchResults {...scope} query={shownQuery} />}
      </Dialog>
    </>
  );
}
