import type { InstallOutcome, InstallProgress, ProgramChoice } from '../types.ts';

/** What came out for every program. Nothing yet for the one that is being installed. */
export type InstallOutcomes = ReadonlyMap<string, InstallOutcome | null>;

export type ProgramState = 'ready' | 'installing' | InstallOutcome['state'];

export const addOutcome = (outcomes: InstallOutcomes, { id, outcome }: InstallProgress): InstallOutcomes =>
  new Map(outcomes).set(id, outcome);

export function stateOfProgram(program: ProgramChoice, outcomes: InstallOutcomes): ProgramState {
  const outcome = outcomes.get(program.id);
  if (outcome) return outcome.state;
  if (outcome === null) return 'installing';
  return program.isInstalled ? 'alreadyThere' : 'ready';
}

/** Another attempt can help after a failure. */
export function canInstall(program: ProgramChoice, outcomes: InstallOutcomes): boolean {
  const state = stateOfProgram(program, outcomes);
  return state === 'ready' || state === 'failed';
}

export const countIn = (programs: ProgramChoice[], outcomes: InstallOutcomes, wanted: ProgramState) =>
  programs.filter((program) => stateOfProgram(program, outcomes) === wanted).length;

/** Failures come first, because the user can do something about them. */
export function sortPrograms(programs: ProgramChoice[], outcomes: InstallOutcomes): ProgramChoice[] {
  const isFirst = (program: ProgramChoice) => stateOfProgram(program, outcomes) === 'failed';
  return [...programs.filter(isFirst), ...programs.filter((program) => !isFirst(program))];
}
