import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createTranslator } from '../src/i18n/translator.ts';
import { describeAmount } from '../src/lib/amount.ts';

test('a size stands next to the number of items only if there is one', () => {
  const translator = createTranslator('en');
  assert.equal(describeAmount(translator, [{ sizeBytes: 2048 }, { sizeBytes: null }]), '2 items, 2.0 KB');
  assert.equal(describeAmount(translator, [{ sizeBytes: 0 }]), '1 item');
});
