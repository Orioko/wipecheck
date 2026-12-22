import { Channel, invoke } from '@tauri-apps/api/core';
import type { BackupProgress, BackupSummary, ScanProgress, ScanReport } from '../types.ts';

async function invokeWithProgress<Result, Progress>(
  command: string,
  args: Record<string, unknown>,
  onProgress: (progress: Progress) => void,
): Promise<Result> {
  let isRunning = true;
  const channel = new Channel<Progress>();
  channel.onmessage = (progress) => {
    if (isRunning) onProgress(progress);
  };
  try {
    return await invoke<Result>(command, { ...args, onProgress: channel });
  } finally {
    isRunning = false;
  }
}

export const runScan = (onProgress: (progress: ScanProgress) => void) =>
  invokeWithProgress<ScanReport, ScanProgress>('scan', {}, onProgress);

export const runBackup = (ids: string[], destination: string, onProgress: (progress: BackupProgress) => void) =>
  invokeWithProgress<BackupSummary, BackupProgress>('backup', { ids, destination }, onProgress);

export const stopBackup = () => invoke<void>('stop_backup');
export const pickFolder = () => invoke<string | null>('pick_folder');
export const openBackup = () => invoke<void>('open_backup');
