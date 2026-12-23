import { useEffect, useEffectEvent, useState } from 'react';
import { addSample, type Sample } from '../lib/timeLeft.ts';

const EVERY_MS = 1000;

/** The bytes of the last seconds, measured in equal steps, because progress comes in bursts. */
export function useSamples(bytes: number): Sample[] {
  const [samples, setSamples] = useState<Sample[]>([]);
  const measure = useEffectEvent(() => setSamples((known) => addSample(known, { at: performance.now(), bytes })));

  useEffect(() => {
    measure();
    const timer = setInterval(() => measure(), EVERY_MS);
    return () => clearInterval(timer);
  }, []);

  return samples;
}
