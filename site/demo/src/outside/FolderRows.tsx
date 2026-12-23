import { ChevronRight, File, Folder } from 'lucide-react';
import { useMemo } from 'react';
import { createTranslator } from '../../../../web/src/i18n/translator.ts';
import { iconOfDrive } from '../../../../web/src/lib/icons.ts';
import type { Entry } from '../disk/Disk.ts';
import { DRIVES } from '../madeUpDrives.ts';
import { useDemoTexts } from '../useDemoTexts.ts';

interface FolderRowsProps {
  entries: Entry[];
  /** The file that the visitor came for. */
  chosen?: string;
  onOpen: (folder: string) => void;
}

function describeFolder({ name, path }: Entry) {
  const drive = DRIVES.find(({ root }) => root === path);
  return drive ? { icon: iconOfDrive(drive), label: `${drive.label} (${name})` } : { icon: Folder, label: name };
}

export function FolderRows({ entries, chosen, onOpen }: FolderRowsProps) {
  const { language, text } = useDemoTexts();
  const { formatBytes } = useMemo(() => createTranslator(language), [language]);

  function drawRow(entry: Entry) {
    const { name, path, bytes } = entry;
    if (bytes !== null) {
      return (
        <span className="outside__row" aria-current={name === chosen || undefined}>
          <File aria-hidden="true" />
          <span className="outside__name">{name}</span>
          <small>{formatBytes(bytes)}</small>
        </span>
      );
    }
    const { icon: Icon, label } = describeFolder(entry);
    return (
      <button className="outside__row" type="button" onClick={() => onOpen(path)}>
        <Icon aria-hidden="true" />
        <span className="outside__name">{label}</span>
        <ChevronRight aria-hidden="true" />
      </button>
    );
  }

  if (entries.length === 0) return <p className="outside__empty">{text('demo.empty')}</p>;
  return (
    <ul>
      {entries.map((entry) => (
        <li key={entry.name}>{drawRow(entry)}</li>
      ))}
    </ul>
  );
}
