import { useState } from 'react';
import { driveOf, folderOn, isUnsafe, suggestDrive } from '../lib/destination.ts';
import type { Scenario } from '../lib/places.ts';
import { useSettings } from '../settings/SettingsProvider.tsx';
import type { DriveChoice } from '../types.ts';
import { useDrives } from './useDrives.ts';

export interface Destination {
  /** Empty until there is a suitable drive or the user picks a folder. */
  folder: string;
  drive: DriveChoice | undefined;
  drives: DriveChoice[];
  suggested: DriveChoice | undefined;
  isLoading: boolean;
  isUnsafe: boolean;
  isChoosing: boolean;
  setIsChoosing: (isChoosing: boolean) => void;
}

interface Need {
  scenario: Scenario;
  systemDrive: string;
  neededBytes: number;
  chosen: string | null;
}

export function useDestination({ scenario, systemDrive, neededBytes, chosen }: Need): Destination {
  const { settings } = useSettings();
  const [isChoosing, setIsChoosing] = useState(false);
  const fixed = chosen ?? settings.destination;
  const suggestFrom = (drives: DriveChoice[]) => suggestDrive(drives, scenario, neededBytes);
  const { drives, isLoading } = useDrives((known) => isChoosing || (fixed === null && !suggestFrom(known)));
  const suggested = suggestFrom(drives);
  const folder = fixed ?? (suggested ? folderOn(suggested) : '');
  return {
    folder,
    drive: driveOf(folder, drives),
    drives,
    suggested,
    isLoading,
    isUnsafe: isUnsafe(folder, systemDrive),
    isChoosing,
    setIsChoosing,
  };
}
