import type { ReportItem } from '../types.ts';
import type { Scenario } from './places.ts';

export interface Advice {
  text: string;
  isWarning: boolean;
}

interface AdviceInput {
  selected: ReportItem[];
  scenario: Scenario;
  systemDrive: string;
  destination: string;
}

export function getAdvice({ selected, scenario, systemDrive, destination }: AdviceInput): Advice | null {
  if (scenario === 'reinstall' && destination.trim().toUpperCase().startsWith(systemDrive.toUpperCase())) {
    return { text: `${systemDrive} will be wiped together with this copy. Pick another drive.`, isWarning: true };
  }
  const notes = [
    scenario === 'newPc' && 'Use a drive that you can take to the new PC.',
    selected.some((item) => item.sensitive) && 'The copy holds keys and passwords and is not encrypted.',
  ].filter(Boolean);
  return notes.length > 0 ? { text: notes.join(' '), isWarning: false } : null;
}
