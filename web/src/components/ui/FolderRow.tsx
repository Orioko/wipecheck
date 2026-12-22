import { FolderOpen } from 'lucide-react';
import type { ReactNode } from 'react';
import { useAction } from '../../hooks/useAction.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { ErrorNote } from './ErrorNote.tsx';
import { FilePath } from './FilePath.tsx';

interface FolderRowProps {
  path: string;
  areNamesHidden: boolean;
  onOpen: () => Promise<void>;
  /** More buttons for the folder. */
  children?: ReactNode;
}

export function FolderRow({ path, areNamesHidden, onOpen, children }: FolderRowProps) {
  const { t } = useTranslation();
  const opening = useAction(onOpen);
  return (
    <li>
      <span className="folder">
        <FilePath path={path} isHidden={areNamesHidden} />
        <button className="button button--link" type="button" onClick={opening.run}>
          <FolderOpen aria-hidden="true" />
          {t('backup.openFolder')}
        </button>
      </span>
      <ErrorNote error={opening.error} isHidden={areNamesHidden} />
      {children}
    </li>
  );
}
