import type { Message, ReportItem } from '../types.ts';

/** The reason that all items have in common. It is enough to say it once. */
export function findSharedReason(items: ReportItem[]): Message | null {
  const [first] = items;
  if (!first || items.length === 1) return null;
  const reason = JSON.stringify(first.reason);
  return items.every((item) => JSON.stringify(item.reason) === reason) ? first.reason : null;
}
