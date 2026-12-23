import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { PLACE_ICONS } from '../../lib/icons.ts';
import { explainPlace, SAFE_PLACES } from '../../lib/placeNotes.ts';
import type { ItemsByPlace } from '../../lib/places.ts';
import type { ScanReport } from '../../types.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { Section } from '../ui/Section.tsx';

interface SafeSectionProps {
  places: ItemsByPlace;
  report: ScanReport;
  rows: RowContext;
}

export function SafeSection({ places, report, rows }: SafeSectionProps) {
  const { t, formatList } = useTranslation();
  const filled = SAFE_PLACES.filter((place) => places[place].length > 0);
  if (filled.length === 0) return null;
  return (
    <Section title={t('safe.title')} note={t('safe.note')}>
      {filled.map((place) => {
        const { note, isRisky } = explainPlace(place, places, report);
        return (
          <Expander
            key={place}
            icon={PLACE_ICONS[place]}
            tone={isRisky ? 'caution' : 'safe'}
            title={t(`place.${place}`)}
            note={t(note, { drives: formatList(report.unknownDisks) })}
            aside={<CardTotals items={places[place]} />}
          >
            <ItemList items={places[place]} rows={rows} />
          </Expander>
        );
      })}
    </Section>
  );
}
