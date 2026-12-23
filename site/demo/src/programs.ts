import { pause } from '../../../web/src/lib/pause.ts';
import type { InstallProgress, ProgramsReport } from '../../../web/src/types.ts';
import { startWork } from './work.ts';

const INSTALL_MS = 900;
const STEAM = 'Valve.Steam';

const BY_HAND = ['Epson Scan 2', 'Wacom Tablet'];
const PROGRAMS = [
  { id: 'BlenderFoundation.Blender', name: 'Blender' },
  { id: 'Google.Chrome', name: 'Google Chrome' },
  { id: 'Obsidian.Obsidian', name: 'Obsidian' },
  { id: STEAM, name: 'Steam' },
  { id: 'Telegram.TelegramDesktop', name: 'Telegram Desktop' },
  { id: 'Microsoft.VisualStudioCode', name: 'Visual Studio Code' },
];

export const PROGRAM_NAMES = [...BY_HAND, ...PROGRAMS.map(({ name }) => name)].sort((left, right) =>
  left.localeCompare(right, 'en'),
);

/** What was installed in the old Windows, and how much of it is back. */
export class Programs {
  private readonly installed = new Set(['Google.Chrome']);

  get hasSteam(): boolean {
    return this.installed.has(STEAM);
  }

  list = (): ProgramsReport => ({
    hasWinget: true,
    byHand: BY_HAND,
    programs: PROGRAMS.map((program) => ({
      ...program,
      isComponent: false,
      isInstalled: this.installed.has(program.id),
    })),
  });

  async install(ids: string[], tell: (progress: InstallProgress) => void): Promise<void> {
    const work = startWork();
    for (const id of ids) {
      if (work.isStopped) return;
      tell({ id, outcome: null });
      await pause(INSTALL_MS);
      this.installed.add(id);
      tell({ id, outcome: { state: 'installed' } });
    }
  }
}
