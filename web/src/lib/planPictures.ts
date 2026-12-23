import type { Scenario } from './places.ts';

export type PictureId = Scenario | 'restore';

/** Column and row on a drive. */
type Cell = [column: number, row: number];

interface Block {
  tone: 'risk' | 'safe' | 'plain';
  from: Cell;
  /** Its place on the other drive. A block without one stays behind. */
  to?: Cell;
}

export interface Drive {
  /** How many columns of blocks fit on it. */
  columns: number;
  isPc: boolean;
}

export interface Picture {
  drives: [from: Drive, to: Drive];
  blocks: Block[];
}

const PC: Drive = { columns: 4, isPc: true };
const STICK: Drive = { columns: 2, isPc: false };

const plain = (...cells: Cell[]): Block[] => cells.map((from) => ({ tone: 'plain', from }));

const ON_PC: Block[] = [
  ...plain([0, 0], [2, 0], [3, 0], [0, 1], [1, 1], [3, 1], [1, 2], [2, 2]),
  { tone: 'risk', from: [1, 0], to: [0, 0] },
  { tone: 'risk', from: [2, 1], to: [1, 0] },
  { tone: 'risk', from: [0, 2], to: [0, 1] },
];

export const PICTURES: Record<PictureId, Picture> = {
  reinstall: { drives: [PC, STICK], blocks: ON_PC },
  newPc: { drives: [PC, PC], blocks: ON_PC },
  restore: {
    drives: [STICK, PC],
    blocks: [
      { tone: 'safe', from: [0, 0], to: [1, 0] },
      { tone: 'safe', from: [1, 0], to: [2, 1] },
      { tone: 'safe', from: [0, 1], to: [0, 2] },
    ],
  },
};
