import project from '../../../package.json' with { type: 'json' };
import { SOURCE } from './addresses.ts';

const { version } = project;

const programFile = (kind: string) =>
  `${SOURCE}/releases/download/v${version}/Wipecheck_${version}_x64-${kind}.exe`;

export const INSTALLER = programFile('setup');
export const PORTABLE = programFile('portable');
