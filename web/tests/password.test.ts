import assert from 'node:assert/strict';
import { test } from 'node:test';
import { findProblem } from '../src/lib/password.ts';

test('a password needs eight letters of any alphabet', () => {
  assert.equal(findProblem('', ''), 'short');
  assert.equal(findProblem('пароль1', 'пароль1'), 'short');
  assert.equal(findProblem('🔑'.repeat(4), '🔑'.repeat(4)), 'short');
  assert.equal(findProblem('мой пароль', 'мой пароль'), null);
  /* Spaces count, because the core takes them as they are. */
  assert.equal(findProblem('password', 'password '), 'different');
});
