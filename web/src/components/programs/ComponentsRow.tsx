import type { IdSet } from '../../hooks/useIdSet.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { canInstall, countIn, type InstallOutcomes } from '../../lib/programs.ts';
import type { ProgramChoice } from '../../types.ts';
import { DrawnCheck } from '../ui/DrawnCheck.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';

interface ComponentsRowProps {
  components: ProgramChoice[];
  outcomes: InstallOutcomes;
  ticked: IdSet;
  isBusy: boolean;
}

/** Parts of Windows under one checkbox, because their names say nothing to most people. */
export function ComponentsRow({ components, outcomes, ticked, isBusy }: ComponentsRowProps) {
  const { t } = useTranslation();
  const open = components.filter((component) => canInstall(component, outcomes)).map((component) => component.id);
  const failed = countIn(components, outcomes, 'failed');
  const title = t('programs.components');
  return (
    <div className="item" data-saved={open.length > 0 ? 'no' : 'yes'}>
      <label className="item__label">
        <span className="item__mark">
          {open.length === 0 ? (
            <DrawnCheck />
          ) : (
            <GroupCheckbox
              label={title}
              checkedCount={open.filter((id) => ticked.ids.has(id)).length}
              count={open.length}
              isDisabled={isBusy}
              onChange={(isTicked) => ticked.toggle(open, isTicked)}
            />
          )}
        </span>
        <span className="item__text">
          <span className="item__title">{title}</span>
          <span className="item__detail">{t('programs.componentsNote')}</span>
          {failed > 0 && <span className="item__caution">{t('programs.someFailed', { count: failed })}</span>}
        </span>
      </label>
      <span className="item__size">{t('programs.progress', { done: components.length - open.length, total: components.length })}</span>
    </div>
  );
}
