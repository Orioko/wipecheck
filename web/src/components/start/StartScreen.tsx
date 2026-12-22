import { HardDrive, Laptop, RotateCcw, ShieldCheck } from 'lucide-react';
import { useMood } from '../../hooks/useMood.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Scenario } from '../../lib/places.ts';
import type { Message } from '../../types.ts';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { Ring } from '../ui/Ring.tsx';
import { PlanCard } from './PlanCard.tsx';

interface StartScreenProps {
  error: Message | null;
  onStart: (scenario: Scenario) => void;
}

export function StartScreen({ error, onStart }: StartScreenProps) {
  const { t, say } = useTranslation();
  useMood('calm');
  return (
    <div className="screen">
      <div className="corner">
        <SettingsButton />
      </div>
      <main className="intro">
        <Ring value={0} size="medium" isShared>
          <HardDrive className="intro__drive" aria-hidden="true" />
        </Ring>
        <h1>{t('start.title')}</h1>
        <p className="intro__about">{t('start.about')}</p>
        {error && (
          <p className="notice notice--risk" role="alert">
            {t('start.error', { error: say(error) })}
          </p>
        )}
        <h2 className="intro__question">{t('toolbar.plan')}</h2>
        <div className="plans">
          <PlanCard
            icon={RotateCcw}
            title={t('plan.reinstall')}
            note={t('plan.reinstallNote')}
            onChoose={() => onStart('reinstall')}
          />
          <PlanCard icon={Laptop} title={t('plan.newPc')} note={t('plan.newPcNote')} onChoose={() => onStart('newPc')} />
        </div>
        <p className="intro__promise">
          <ShieldCheck aria-hidden="true" />
          {t('start.note')}
        </p>
      </main>
    </div>
  );
}
