import { pause } from '../../../web/src/lib/pause.ts';
import type { BackupProgress, Message, ScanProgress } from '../../../web/src/types.ts';

const TICK_MS = 90;
const COPYING_MS = 9000;
const STEP_MS = 130;

export interface Piece {
  label: Message;
  bytes: number;
}

/** Only one thing runs at a time, and the user can stop it. */
let current = { isStopped: false };

export const startWork = () => (current = { isStopped: false });

export function stopWork(): void {
  current.isStopped = true;
}

/** Tells how far the work is. Resolves to `false` if it was stopped. */
export async function passSteps(labels: Message[], tell: (progress: ScanProgress) => void): Promise<boolean> {
  const work = startWork();
  for (const [done, label] of labels.entries()) {
    if (work.isStopped) return false;
    tell({ label, done, total: labels.length });
    await pause(STEP_MS);
  }
  return !work.isStopped;
}

/** Resolves to the number of pieces that were finished. */
export async function moveBytes(pieces: Piece[], tell: (progress: BackupProgress) => void): Promise<number> {
  const work = startWork();
  const totalBytes = pieces.reduce((sum, { bytes }) => sum + bytes, 0);
  const total = pieces.length;
  let before = 0;
  for (const [done, { label, bytes }] of pieces.entries()) {
    const ticks = Math.max(1, Math.round((bytes / (totalBytes || 1)) * (COPYING_MS / TICK_MS)));
    for (let tick = 0; tick < ticks; tick += 1) {
      if (work.isStopped) return done;
      tell({ label, done, total, copiedBytes: before + (bytes * tick) / ticks, keptBytes: 0, totalBytes });
      await pause(TICK_MS);
    }
    before += bytes;
  }
  return total;
}
