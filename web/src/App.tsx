import { Report } from './components/Report.tsx';
import { ScanProgress } from './components/ScanProgress.tsx';
import { StartScreen } from './components/StartScreen.tsx';
import { useScan } from './hooks/useScan.ts';

export function App() {
  const { state, start } = useScan();
  if (state.status === 'ready') return <Report key={state.report.createdAt} report={state.report} onRescan={start} />;
  if (state.status === 'scanning') return <ScanProgress label={state.label} done={state.done} total={state.total} />;
  return <StartScreen error={state.status === 'failed' ? state.message : null} onStart={start} />;
}
