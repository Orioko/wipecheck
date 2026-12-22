import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addOutcome, canInstall, countIn, sortPrograms, stateOfProgram, type InstallOutcomes } from '../src/lib/programs.ts';
import type { InstallOutcome, ProgramChoice } from '../src/types.ts';

const sample = (id: string, isInstalled = false): ProgramChoice => ({ id, name: id, isComponent: false, isInstalled });
const failure: InstallOutcome = { state: 'failed', message: { key: 'installOffline' } };

test('only programs that are not there can be installed', () => {
  const outcomes: InstallOutcomes = new Map<string, InstallOutcome | null>([
    ['now', null],
    ['done', { state: 'installed' }],
    ['restart', { state: 'needsRestart' }],
    ['broken', failure],
  ]);
  const programs = [sample('done'), sample('restart'), sample('now'), sample('there', true), sample('new'), sample('broken')];
  const open = programs.filter((program) => canInstall(program, outcomes)).map((program) => program.id);
  assert.deepEqual(open, ['new', 'broken']);
  assert.equal(stateOfProgram(sample('now'), outcomes), 'installing');
  assert.equal(countIn(programs, outcomes, 'failed'), 1);
  assert.equal(sortPrograms(programs, outcomes)[0]?.id, 'broken');
});

test('the outcome replaces the note that a program is being installed', () => {
  const started = addOutcome(new Map(), { id: 'a', outcome: null });
  assert.equal(canInstall(sample('a'), started), false);
  const failed = addOutcome(started, { id: 'a', outcome: failure });
  assert.equal(stateOfProgram(sample('a'), failed), 'failed');
  /* The report that comes afterwards can know better. */
  assert.equal(stateOfProgram(sample('a', true), new Map()), 'alreadyThere');
});
