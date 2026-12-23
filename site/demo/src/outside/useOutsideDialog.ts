import { useEffect, useRef } from 'react';
import type { OpenedWindow } from './Outside.ts';

/** As long as the window fades out, see `outside.css`. */
const FADE_MS = 160;

/** Opens the dialog at once, and tells the answer when the dialog is out of sight. */
export function useOutsideDialog(leave: OpenedWindow['leave']) {
  const dialog = useRef<HTMLDialogElement>(null);
  const answer = useRef<string | null>(null);

  useEffect(() => dialog.current?.showModal(), []);

  function close(folder: string | null = null): void {
    answer.current = folder;
    dialog.current?.close();
  }

  return { dialog, close, handleClose: () => void setTimeout(() => leave(answer.current), FADE_MS) };
}
