import { useEffect, useRef, useState } from 'react';
import { wantsStillness } from '../lib/motion.ts';

const DURATION_MS = 450;
const easeOut = (share: number) => 1 - (1 - share) ** 3;

/** Counts up to the new value instead of jumping to it. */
export function useSmoothNumber(target: number): number {
  const [shown, setShown] = useState(target);
  const latest = useRef(target);

  useEffect(() => {
    const from = latest.current;
    const startedAt = performance.now();
    let frame = 0;

    function show(now: number): void {
      /* The first frame can be older than its request. */
      const passed = Math.max(now - startedAt, 0);
      const share = wantsStillness() ? 1 : Math.min(passed / DURATION_MS, 1);
      latest.current = from + (target - from) * easeOut(share);
      setShown(latest.current);
      if (share < 1) frame = requestAnimationFrame(show);
    }

    frame = requestAnimationFrame(show);
    return () => cancelAnimationFrame(frame);
  }, [target]);

  return shown;
}
