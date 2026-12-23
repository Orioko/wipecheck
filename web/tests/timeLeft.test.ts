import assert from 'node:assert/strict';
import { test } from 'node:test';
import { addSample, describeMinutes, estimateMinutes, type Sample } from '../src/lib/timeLeft.ts';

const MINUTE = 60_000;
const steady = (seconds: number, bytesPerSecond: number): Sample[] =>
  Array.from({ length: seconds + 1 }, (_, at) => ({ at: at * 1000, bytes: at * bytesPerSecond }));

test('says nothing before the speed is known', () => {
  assert.equal(estimateMinutes([], 100), null);
  assert.equal(estimateMinutes(steady(4, 10), 100), null);
});

test('says nothing while nothing moves', () => {
  const stuck = Array.from({ length: 20 }, (_, at) => ({ at: at * 1000, bytes: 50 }));
  assert.equal(estimateMinutes(stuck, 100), null);
});

test('a steady copy needs as long as the rest divided by the speed', () => {
  assert.equal(estimateMinutes(steady(10, 100), 7000), 1);
  assert.equal(estimateMinutes(steady(10, 100), 900), 0);
});

test('only the last half a minute counts, so a slow start is forgotten', () => {
  let samples: Sample[] = [];
  for (let at = 0; at <= 2 * MINUTE; at += 1000) {
    samples = addSample(samples, { at, bytes: at < MINUTE ? at : MINUTE + (at - MINUTE) * 10 });
  }
  assert.equal(samples[0]?.at, 2 * MINUTE - 30_000);
  assert.equal(estimateMinutes(samples, 11 * MINUTE + 10 * MINUTE), 1);
});

test('a long wait is told roughly and never as zero', () => {
  assert.deepEqual(describeMinutes(0.4), { key: 'backup.lastMinute', count: 1 });
  assert.deepEqual(describeMinutes(1), { key: 'backup.minutesLeft', count: 1 });
  assert.deepEqual(describeMinutes(3.2), { key: 'backup.minutesLeft', count: 4 });
  assert.deepEqual(describeMinutes(21), { key: 'backup.minutesLeft', count: 25 });
  assert.deepEqual(describeMinutes(89), { key: 'backup.minutesLeft', count: 90 });
  assert.deepEqual(describeMinutes(90), { key: 'backup.hoursLeft', count: 2 });
});
