import { Channel, invoke } from '@tauri-apps/api/core';
import type { BackupSummary, Progress, ScanReport } from '../types.ts';

type OnProgress = (progress: Progress) => void;

async function invokeWithProgress<T>(command: string, args: Record<string, unknown>, onProgress: OnProgress): Promise<T> {
  let isRunning = true;
  const channel = new Channel<Progress>();
  channel.onmessage = (progress) => {
    if (isRunning) onProgress(progress);
  };
  try {
    return await invoke<T>(command, { ...args, onProgress: channel });
  } finally {
    isRunning = false;
  }
}

export const runScan = (onProgress: OnProgress) => invokeWithProgress<ScanReport>('scan', {}, onProgress);

export const runBackup = (ids: string[], destination: string, onProgress: OnProgress) =>
  invokeWithProgress<BackupSummary>('backup', { ids, destination }, onProgress);
