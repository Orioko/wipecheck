import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App.tsx';
import { SettingsProvider } from './settings/SettingsProvider.tsx';
import { behaveLikeProgram } from './lib/desktop.ts';
import './styles/index.css';

if (import.meta.env.PROD) behaveLikeProgram();

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SettingsProvider>
      <App />
    </SettingsProvider>
  </StrictMode>,
);
