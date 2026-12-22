import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { PLACE_ICONS } from '../../lib/icons.ts';
import { findDiskRisk, type ItemsByPlace, type Place } from '../../lib/places.ts';
import type { ScanReport } from '../../types.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { Section } from '../ui/Section.tsx';

const SAFE_PLACES: Exclude<Place, 'lost' | 'unknown'>[] = ['stays', 'cloud', 'redownload'];

interface SafeSectionProps {
  places: ItemsByPlace;
  report: ScanReport;
  rows: RowContext;
}

export function SafeSection({ places, report, rows }: SafeSectionProps) {
  const { t, formatList } = useTranslation();
  const filled = SAFE_PLACES.filter((place) => places[place].length > 0);
  if (filled.length === 0) return null;
  const risk = findDiskRisk(places.stays, report);
  const riskOf = (place: Place) => (place === 'stays' ? risk : null);
  return (
    <Section title={t('safe.title')} note={t('safe.note')}>
      {filled.map((place) => (
        <Expander
          key={place}
          icon={PLACE_ICONS[place]}
          tone={riskOf(place) ? 'caution' : 'safe'}
          title={t(`place.${place}`)}
          note={t(riskOf(place) ?? `placeNote.${place}`, { drives: formatList(report.unknownDisks) })}
          aside={<CardTotals items={places[place]} />}
        >
          <ItemList items={places[place]} rows={rows} />
        </Expander>
      ))}
    </Section>
  );
}
