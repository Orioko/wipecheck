import { useSamples } from '../../hooks/useSamples.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { describeMinutes, estimateMinutes } from '../../lib/timeLeft.ts';

export function TimeLeft({ copiedBytes, totalBytes }: { copiedBytes: number; totalBytes: number }) {
  const { t } = useTranslation();
  const minutes = estimateMinutes(useSamples(copiedBytes), totalBytes);
  if (minutes === null) return null;
  const { key, count } = describeMinutes(minutes);
  return <span className="dock__time">{t(key, { count })}</span>;
}
