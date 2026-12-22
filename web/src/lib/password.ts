/** The core refuses shorter ones. */
export const SHORTEST_PASSWORD = 8;

export type PasswordProblem = 'short' | 'different';

/** Counts letters as people do, so that a letter outside of the common alphabets is not two. */
export function findProblem(password: string, repeated: string): PasswordProblem | null {
  if ([...password.normalize('NFC')].length < SHORTEST_PASSWORD) return 'short';
  return password === repeated ? null : 'different';
}
