import { HardDrive, ShieldCheck } from 'lucide-react';
import { useFoundCopies } from '../../hooks/useFoundCopies.ts';
import { useMood } from '../../hooks/useMood.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import type { Scenario } from '../../lib/places.ts';
import type { Message } from '../../types.ts';
import { SettingsButton } from '../settings/SettingsButton.tsx';
import { Ring } from '../ui/Ring.tsx';
import { PlanCard } from './PlanCard.tsx';
import { PlanPicture } from './PlanPicture.tsx';

interface StartScreenProps {
  error: Message | null;
  onStart: (scenario: Scenario) => void;
  onRestore: () => void;
}

export function StartScreen({ error, onStart, onRestore }: StartScreenProps) {
  const { t, say, formatDate } = useTranslation();
  const [newest] = useFoundCopies() ?? [];
  const isExpected = newest?.isFromOtherWindows === true;
  useMood('calm');
  return (
    <div className="screen">
      <div className="corner">
        <SettingsButton />
      </div>
      <main className="intro intro--start">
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
            image={<PlanPicture id="reinstall" />}
            title={t('plan.reinstall')}
            note={t('plan.reinstallNote')}
            onChoose={() => onStart('reinstall')}
          />
          <PlanCard
            image={<PlanPicture id="newPc" />}
            title={t('plan.newPc')}
            note={t('plan.newPcNote')}
            onChoose={() => onStart('newPc')}
          />
        </div>
        <h2 className="intro__question">{t(isExpected ? 'plan.foundCopy' : 'plan.haveCopy')}</h2>
        <div className="plans">
          <PlanCard
            image={<PlanPicture id="restore" />}
            isExpected={isExpected}
            title={t('plan.restore')}
            note={
              newest
                ? t('restore.copyOf', { date: formatDate(new Date(newest.createdAt)) })
                : t('plan.restoreNote')
            }
            onChoose={onRestore}
          />
        </div>
        <p className="intro__promise">
          <ShieldCheck aria-hidden="true" />
          {t('start.note')}
        </p>
      </main>
    </div>
  );
}
