import type { InterfaceKey } from '../i18n/locales.ts';

export interface Sample {
  /** In milliseconds. */
  at: number;
  /** What was really moved, without the files that were in place already. */
  bytes: number;
}

/** Big and small files alternate, so the speed is that of the last half a minute. */
const WINDOW_MS = 30_000;
/** Earlier than that every guess is wrong. */
const SHORTEST_MS = 5_000;
const HOUR = 60;

export const addSample = (samples: Sample[], sample: Sample): Sample[] =>
  [...samples, sample].filter(({ at }) => sample.at - at <= WINDOW_MS);

/** Nothing while the speed is not known or nothing moves. */
export function estimateMinutes(samples: Sample[], bytesLeft: number): number | null {
  const [first, last] = [samples[0], samples.at(-1)];
  if (!first || !last || last.at - first.at < SHORTEST_MS || last.bytes <= first.bytes) return null;
  const speed = (last.bytes - first.bytes) / (last.at - first.at);
  return bytesLeft / speed / 60_000;
}

/** The longer it takes, the rougher the answer. */
export function describeMinutes(minutes: number): { key: InterfaceKey; count: number } {
  if (minutes < 1) return { key: 'backup.lastMinute', count: 1 };
  if (minutes >= 1.5 * HOUR) return { key: 'backup.hoursLeft', count: Math.round(minutes / HOUR) };
  const step = minutes > 10 ? 5 : 1;
  return { key: 'backup.minutesLeft', count: Math.ceil(minutes / step) * step };
}
