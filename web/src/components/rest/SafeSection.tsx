import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { PLACE_ICONS } from '../../lib/icons.ts';
import type { ItemsByPlace, Place } from '../../lib/places.ts';
import { ItemList } from '../losses/ItemList.tsx';
import type { RowContext } from '../losses/rows.ts';
import { CardTotals } from '../ui/CardTotals.tsx';
import { Expander } from '../ui/Expander.tsx';
import { Section } from '../ui/Section.tsx';

const SAFE_PLACES: Exclude<Place, 'lost' | 'unknown'>[] = ['stays', 'cloud', 'redownload'];

export function SafeSection({ places, rows }: { places: ItemsByPlace; rows: RowContext }) {
  const { t } = useTranslation();
  const filled = SAFE_PLACES.filter((place) => places[place].length > 0);
  if (filled.length === 0) return null;
  return (
    <Section title={t('safe.title')} note={t('safe.note')}>
      {filled.map((place) => (
        <Expander
          key={place}
          icon={PLACE_ICONS[place]}
          tone="safe"
          title={t(`place.${place}`)}
          note={t(`placeNote.${place}`)}
          aside={<CardTotals items={places[place]} />}
        >
          <ItemList items={places[place]} rows={rows} />
        </Expander>
      ))}
    </Section>
  );
}
