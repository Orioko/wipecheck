import { TriangleAlert } from 'lucide-react';
import { useTranslation } from '../i18n/TranslationProvider.tsx';

export function CrashScreen() {
  const { t } = useTranslation();
  return (
    <main className="screen intro">
      <TriangleAlert className="intro__drive intro__drive--caution" aria-hidden="true" />
      <h1>{t('crash.title')}</h1>
      <p className="intro__about">{t('crash.text')}</p>
      <button className="button intro__stop" type="button" onClick={() => window.location.reload()}>
        {t('crash.restart')}
      </button>
    </main>
  );
}
