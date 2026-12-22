import type { InterfaceKey } from '../i18n/locales.ts';
import type { Values } from '../i18n/translator.ts';
import {
  closeApp,
  exportWsl,
  findRecoveryKey,
  openBrowser,
  openDocker,
  openPage,
  pickFolder,
  showItem,
  trustRepos,
} from './backend.ts';
import type { Task, TaskKind } from './tasks.ts';

export interface TaskContext {
  destination: string;
  onRescan: () => void;
}

/** `isDone` is set only when the program itself has finished the work. */
export interface TaskOutcome {
  isDone?: boolean;
  note?: { key: InterfaceKey; values?: Values };
}

type Action = (task: Task, context: TaskContext) => Promise<TaskOutcome>;
/** Every link and every folder of a copy has a button of its own instead. */
export type ActionKind = Exclude<TaskKind, 'links' | 'take' | 'partition'>;

const firstId = (task: Task) => task.items[0]?.id ?? '';

/** An action that only opens something, because the user does the rest. */
const opening =
  (open: (task: Task) => Promise<void>): Action =>
  async (task) => {
    await open(task);
    return {};
  };

const showFirstItem = opening((task) => showItem(firstId(task)));

async function openSettingsOfBrowser(task: Task): Promise<TaskOutcome> {
  const page = await openBrowser(firstId(task));
  return { note: page ? { key: 'task.pageCopied', values: { page } } : { key: 'task.findPage' } };
}

async function saveWsl(task: Task, { destination }: TaskContext): Promise<TaskOutcome> {
  const folder = destination || (await pickFolder());
  if (!folder) return {};
  const path = await exportWsl(firstId(task), folder);
  return { isDone: true, note: { key: 'task.archive', values: { path } } };
}

const ACTIONS: Record<ActionKind, Action> = {
  recoveryKey: opening(findRecoveryKey),
  passwords: openSettingsOfBrowser,
  sync: openSettingsOfBrowser,
  close: async (task) => {
    await closeApp(firstId(task));
    return { isDone: true };
  },
  wsl: saveWsl,
  docker: opening(openDocker),
  trust: async (task, { onRescan }) => {
    await trustRepos(task.items.map((item) => item.id));
    onRescan();
    return {};
  },
  git: opening(() => openPage('gitDownload')),
  cloud: showFirstItem,
  licences: opening(() => openPage('installedPrograms')),
  byHand: showFirstItem,
};

/** Some work can only be done outside of the program. */
export const hasAction = (kind: TaskKind): kind is ActionKind => kind in ACTIONS;

export const runTask = (kind: ActionKind, task: Task, context: TaskContext) => ACTIONS[kind](task, context);
