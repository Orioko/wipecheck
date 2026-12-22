import { LayoutGrid } from 'lucide-react';
import type { Install } from '../../hooks/useInstall.ts';
import { useIdSet } from '../../hooks/useIdSet.ts';
import type { Restore } from '../../hooks/useRestore.ts';
import { useTranslation } from '../../i18n/TranslationProvider.tsx';
import { canInstall, countIn, sortPrograms } from '../../lib/programs.ts';
import type { ProgramsReport } from '../../types.ts';
import { Expander } from '../ui/Expander.tsx';
import { GroupCheckbox } from '../ui/GroupCheckbox.tsx';
import { LongList } from '../ui/LongList.tsx';
import { ByHandList } from './ByHandList.tsx';
import { ComponentsRow } from './ComponentsRow.tsx';
import { InstallBar } from './InstallBar.tsx';
import { NoWinget } from './NoWinget.tsx';
import { ProgramRow } from './ProgramRow.tsx';

interface ProgramsCardProps {
  report: ProgramsReport;
  install: Install;
  restore: Restore;
}

/** Programs that the PC had before, to be installed again with one button. */
export function ProgramsCard({ report, install, restore }: ProgramsCardProps) {
  const { t } = useTranslation();
  const { outcomes } = install;
  const apps = report.programs.filter((program) => !program.isComponent);
  const components = report.programs.filter((program) => program.isComponent);
  const ticked = useIdSet(() => apps.map((program) => program.id));
  const isBusy = restore.isBusy || !report.hasWinget;
  const open = apps.filter((program) => canInstall(program, outcomes)).map((program) => program.id);
  const chosen = report.programs.filter((program) => ticked.ids.has(program.id) && canInstall(program, outcomes));
  const failed = countIn(report.programs, outcomes, 'failed');

  function describe(): string {
    if (failed > 0) return t('programs.someFailed', { count: failed });
    return open.length > 0 ? t('programs.about') : t('programs.allThere');
  }

  return (
    <Expander
      needsUser={failed > 0}
      icon={LayoutGrid}
      tone={failed > 0 ? 'caution' : 'accent'}
      title={t('restore.programsTitle')}
      note={describe()}
      isDone={open.length === 0 && chosen.length === 0}
      aside={<b>{apps.length}</b>}
      lead={
        open.length > 0 && (
          <GroupCheckbox
            label={t('programs.tickAll')}
            checkedCount={open.filter((id) => ticked.ids.has(id)).length}
            count={open.length}
            isDisabled={isBusy}
            onChange={(isTicked) => ticked.toggle(open, isTicked)}
          />
        )
      }
      bar={
        report.hasWinget ? (
          <InstallBar programs={report.programs} chosen={chosen} install={install} restore={restore} />
        ) : (
          <NoWinget restore={restore} />
        )
      }
    >
      <div className="items">
        <LongList items={sortPrograms(apps, outcomes)}>
          {(program) => (
            <ProgramRow
              key={program.id}
              program={program}
              outcomes={outcomes}
              isTicked={ticked.ids.has(program.id)}
              isBusy={isBusy}
              onTick={(isTicked) => ticked.toggle([program.id], isTicked)}
            />
          )}
        </LongList>
        {components.length > 0 && (
          <ComponentsRow components={components} outcomes={outcomes} ticked={ticked} isBusy={isBusy} />
        )}
      </div>
      {report.byHand.length > 0 && <ByHandList names={report.byHand} />}
    </Expander>
  );
}
