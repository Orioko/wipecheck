import type { Message, ScanReport } from '../types.ts';

/** A place that the report does not cover. */
export interface Unchecked {
  path: string;
  /** Nothing if the user has skipped it. */
  message: Message | null;
}

export const listUnchecked = ({ problems, skipped }: Pick<ScanReport, 'problems' | 'skipped'>): Unchecked[] => [
  ...problems,
  ...skipped.map((path) => ({ path, message: null })),
];
