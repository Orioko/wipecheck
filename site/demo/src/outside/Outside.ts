import type { TextKey } from '../../../src/i18n/texts.ts';

/** What Windows or another program would show on top of this one. */
export type OutsideWindow =
  | {
      kind: 'folder';
      /** Nothing for the list of drives. */
      folder: string;
      /** The file that the button was about. */
      chosen?: string;
      isChoosing?: boolean;
      /** Where the visitor finds the copy. */
      copyFolder?: string;
    }
  | { kind: 'guide'; name: string; page: string; folder: string }
  | { kind: 'list'; name: string; lines: string[] }
  | { kind: 'program'; name: string | { key: TextKey } };

/** `leave` takes the chosen folder, or nothing. */
export type OpenedWindow = OutsideWindow & { id: number; leave: (folder: string | null) => void };

/** Everything around the program. The newest window lies on top. */
export class Outside {
  private windows: readonly OpenedWindow[] = [];
  private readonly listeners = new Set<() => void>();
  private lastId = 0;

  getWindows = () => this.windows;

  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  /** Like Windows itself, it does not wait until the window is closed. */
  show = (window: OutsideWindow): void => void this.open(window);

  chooseFolder = (copyFolder?: string): Promise<string | null> =>
    this.open({ kind: 'folder', folder: '', isChoosing: true, copyFolder });

  private open(window: OutsideWindow): Promise<string | null> {
    this.lastId += 1;
    const id = this.lastId;
    return new Promise((resolve) => {
      const leave = (folder: string | null) => {
        this.change(this.windows.filter((opened) => opened.id !== id));
        resolve(folder);
      };
      this.change([...this.windows, { ...window, id, leave }]);
    });
  }

  private change(windows: readonly OpenedWindow[]): void {
    this.windows = windows;
    for (const listener of this.listeners) listener();
  }
}
