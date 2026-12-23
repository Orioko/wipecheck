import { mockIPC } from '@tauri-apps/api/mocks';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from '../../../web/src/App.tsx';
import { SettingsProvider } from '../../../web/src/settings/SettingsProvider.tsx';
import '../../../web/src/styles/index.css';
import { createAnswers } from './answers.ts';
import { DemoFrame } from './DemoFrame.tsx';
import './demo.css';
import { createNewPc, createOldPc } from './disk/pcs.ts';
import { readOptions } from './options.ts';
import { Outside } from './outside/Outside.ts';
import './outside/outside.css';
import { createThemeSwitch } from './theme.ts';

const options = readOptions(location.search);
const outside = new Outside();
const disk = options.act === 'after' ? createNewPc() : createOldPc();
const onTheme = createThemeSwitch();
onTheme(options.theme);
const answers = createAnswers({ ...options, onTheme, disk, outside });

mockIPC((command, args) => {
  const answer = answers[command];
  if (!answer) throw new Error(`The demo has no answer to ${command}`);
  return answer(args);
});

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SettingsProvider>
      <App />
      <DemoFrame outside={outside} disk={disk} />
    </SettingsProvider>
  </StrictMode>,
);
