import {
  Box,
  Brain,
  CloudCheck,
  CodeXml,
  Container,
  Download,
  Files,
  Gamepad2,
  FolderSymlink,
  GitBranch,
  Globe,
  HardDrive,
  KeyRound,
  LayoutGrid,
  LockKeyhole,
  LogOut,
  Network,
  NotebookPen,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal,
  SquareTerminal,
  TriangleAlert,
  Usb,
  type LucideIcon,
} from 'lucide-react';
import type { Category, DriveChoice } from '../types.ts';
import type { Place } from './places.ts';
import type { TaskKind } from './tasks.ts';

export const CATEGORY_ICONS: Record<Category, LucideIcon> = {
  secrets: KeyRound,
  code: CodeXml,
  notes: NotebookPen,
  files: Files,
  browsers: Globe,
  games: Gamepad2,
  settings: SlidersHorizontal,
  virtual: Box,
  models: Brain,
  apps: LayoutGrid,
};

export const PLACE_ICONS: Record<Exclude<Place, 'lost' | 'unknown'>, LucideIcon> = {
  cloud: CloudCheck,
  redownload: Download,
  stays: HardDrive,
};

export const TASK_ICONS: Record<TaskKind, LucideIcon> = {
  recoveryKey: LockKeyhole,
  passwords: KeyRound,
  sync: RefreshCw,
  close: LogOut,
  wsl: SquareTerminal,
  docker: Container,
  trust: ShieldCheck,
  git: GitBranch,
  cloud: CloudCheck,
  licences: LayoutGrid,
  byHand: TriangleAlert,
  partition: HardDrive,
  take: Usb,
  links: FolderSymlink,
};

export function iconOfDrive({ kind, isPortable }: DriveChoice): LucideIcon {
  if (kind === 'network') return Network;
  return isPortable ? Usb : HardDrive;
}
