import { useCallback, useState } from 'react';
import { runScan } from '../lib/backend.ts';
import type { ScanProgress, ScanReport } from '../types.ts';

export type ScanState =
  | { status: 'idle' }
  | ({ status: 'scanning' } & ScanProgress)
  | { status: 'ready'; report: ScanReport }
  | { status: 'failed'; message: string };

export function useScan() {
  const [state, setState] = useState<ScanState>({ status: 'idle' });

  const start = useCallback(async () => {
    setState({ status: 'scanning', label: 'Reading system folders', done: 0, total: 1 });
    try {
      const report = await runScan((progress) => setState({ status: 'scanning', ...progress }));
      setState({ status: 'ready', report });
    } catch (error) {
      setState({ status: 'failed', message: String(error) });
    }
  }, []);

  return { state, start };
}
