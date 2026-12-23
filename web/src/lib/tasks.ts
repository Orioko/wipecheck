import type { MessageKey } from '../i18n/locales.ts';
import type { Message, ReportItem, ScanReport, SkippedLink } from '../types.ts';
import type { ItemsByPlace, Scenario } from './places.ts';
import { describeUploads, type UploadNote } from './uploads.ts';

export type TaskKind =
  | 'close'
  | 'trust'
  | 'git'
  | 'recoveryKey'
  | 'passwords'
  | 'wsl'
  | 'docker'
  | 'byHand'
  | 'cloud'
  | 'sync'
  | 'licences'
  | 'partition'
  | 'take'
  | 'links';

/** Something that copying files does not solve, so the user has to do it. */
export interface Task {
  id: string;
  kind: TaskKind;
  items: ReportItem[];
  name: Message | null;
  /** The name says something about the user, so it is hidden together with other names. */
  isNamePrivate?: boolean;
  /** All places of the copy, if the task is about the copy. */
  folders?: string[];
  links?: SkippedLink[];
  partitions?: Partition[];
  /** Says more than the usual text of a cloud. */
  uploads?: UploadNote | null;
}

/** A part of the disk with Windows, as Windows Setup shows it. */
export interface Partition {
  name: string;
  bytes: number | null;
  isWindows: boolean;
}

/** Tasks for every finding on its own, and tasks that cover all their findings at once. */
const SINGLE: Partial<Record<MessageKey, TaskKind>> = {
  recoveryKeyHint: 'recoveryKey',
  exportPasswordsHint: 'passwords',
  checkSyncHint: 'sync',
  closeAppHint: 'close',
  wslExportHint: 'wsl',
  dockerExportHint: 'docker',
};
const SHARED: Partial<Record<MessageKey, TaskKind>> = { trustRepoHint: 'trust', licencesHint: 'licences' };

const ORDER: TaskKind[] = [
  'close',
  'trust',
  'git',
  'recoveryKey',
  'passwords',
  'wsl',
  'docker',
  'byHand',
  'cloud',
  'sync',
  'licences',
];
const BEFORE_COPY = new Set<TaskKind>(['close', 'trust', 'git']);

export const plain = (text: string): Message => ({ key: 'plain', args: { text } });

export const isBeforeCopy = ({ kind }: Task) => BEFORE_COPY.has(kind);

function cloudOf({ fate, reason }: ReportItem): string | null {
  const cloud = reason.args?.cloud;
  return fate === 'cloud' && typeof cloud === 'string' ? cloud : null;
}

function kindOf(item: ReportItem, isLost: boolean): TaskKind | null {
  const hint = item.manualStep?.key;
  const kind = hint && (SINGLE[hint] ?? SHARED[hint]);
  if (kind) return kind;
  if (item.detail?.key === 'gitMissing') return 'git';
  if (cloudOf(item)) return 'cloud';
  return isLost && !item.canCopy ? 'byHand' : null;
}

const isShared = (kind: TaskKind) => kind === 'trust' || kind === 'git' || kind === 'licences';

function nameOf(kind: TaskKind, item: ReportItem): Message | null {
  if (isShared(kind)) return null;
  if (kind === 'cloud') return plain(cloudOf(item) ?? '');
  const app = item.manualStep?.args?.app ?? item.manualStep?.args?.name;
  return typeof app === 'string' ? plain(app) : item.title;
}

function groupOf(kind: TaskKind, item: ReportItem): string {
  if (kind === 'cloud') return `cloud ${cloudOf(item)}`;
  return isShared(kind) ? kind : `${kind} ${item.id}`;
}

/** Names the findings, so a task that was done opens again when the next scan adds something to it. */
const idOf = ({ kind, items, uploads }: Omit<Task, 'id'>) =>
  [kind, ...(uploads ? Object.values(uploads) : []), ...items.map((item) => item.id).sort()].join(' ');

/** What stays on other drives needs no work. */
export function listTasks(places: ItemsByPlace): Task[] {
  const groups = new Map<string, Omit<Task, 'id'>>();
  for (const item of [...places.lost, ...places.cloud, ...places.redownload]) {
    const kind = kindOf(item, places.lost.includes(item));
    if (!kind) continue;
    const key = groupOf(kind, item);
    const name = nameOf(kind, item);
    const isNamePrivate = name === item.title && item.titleIsPrivate;
    const group = groups.get(key) ?? { kind, items: [], name, isNamePrivate };
    group.items.push(item);
    groups.set(key, group);
  }
  for (const group of groups.values()) {
    const cloud = group.kind === 'cloud' && group.items[0] && cloudOf(group.items[0]);
    if (cloud) group.uploads = describeUploads(cloud, places.lost, places.cloud);
  }
  return [...groups.values()]
    .map((group) => ({ ...group, id: idOf(group) }))
    .sort((left, right) => ORDER.indexOf(left.kind) - ORDER.indexOf(right.kind));
}

/** Drives next to Windows survive only if the user deletes nothing but the partition with Windows. */
export function listPartitionTasks(report: ScanReport, scenario: Scenario): Task[] {
  const { besideWindows, systemDrive, windowsBytes } = report;
  if (scenario !== 'reinstall' || besideWindows.length === 0) return [];
  const others = besideWindows.map(({ drive, totalBytes }) => ({ name: drive, bytes: totalBytes, isWindows: false }));
  const partitions = [{ name: `Windows (${systemDrive})`, bytes: windowsBytes, isWindows: true }, ...others];
  const id = ['partition', ...others.map(({ name }) => name)].join(' ');
  return [{ id, kind: 'partition', items: [], name: null, partitions }];
}

/** Findings of tasks of one kind that are still open. */
export function openItems(tasks: Task[], kind: TaskKind, done: ReadonlySet<string>): ReadonlySet<string> {
  const open = tasks.filter((task) => task.kind === kind && !done.has(task.id));
  return new Set(open.flatMap((task) => task.items.map((item) => item.id)));
}

/** A new scan sees by itself whether a program is open, and it starts with no copy. */
export const isRecheckedByScan = (taskId: string) => /^(close|take|links) /.test(taskId);
