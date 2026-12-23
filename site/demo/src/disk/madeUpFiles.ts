import type { ReportItem } from '../../../../web/src/types.ts';
import type { Folder } from './Disk.ts';
import { baseName } from './paths.ts';

const KB = 1024;
const MB = 1024 * KB;
const GB = 1024 * MB;

const twoDigits = (value: number) => String(value).padStart(2, '0');
const lectures = Array.from({ length: 12 }, (_, index) => [`Lecture ${twoDigits(index + 1)}.mp4`, (0.9 + index * 0.015) * GB]);

const walk = Object.fromEntries(
  Array.from({ length: 14 }, (_, index) => [`IMG_${3110 + index}.jpg`, 3.7 * MB]),
);

/** Some of the files of every item. A number is the size of an item that is a file itself. */
const FILES: Record<string, Folder | number> = {
  ssh: { config: 310, github_work: 464, 'github_work.pub': 102, id_ed25519: 464, 'id_ed25519.pub': 102, known_hosts: 1.6 * KB },
  env: { '.env': KB },
  keepass: 48 * KB,
  shop: {
    data: { 'orders.sqlite': 213 * MB },
    src: { 'orders.ts': 9 * KB, 'server.ts': 14 * KB },
    'package.json': 1.2 * KB,
    'README.md': 3 * KB,
  },
  'notes-app': {
    assets: { 'intro.mp4': 60 * MB },
    src: { 'App.tsx': 11 * KB, 'editor.tsx': 24 * KB, 'search.ts': 6 * KB },
    'package.json': 1.4 * KB,
  },
  'tiny-game': {
    Assets: { 'level-1.unity': 340 * MB, 'level-2.unity': 410 * MB, 'music.wav': 96 * MB },
    Builds: { 'tiny-game.exe': 1.1 * GB },
    'ideas.txt': 4 * KB,
  },
  'landing-page': { images: { 'hero.jpg': 5.2 * MB, 'video.mp4': 82 * MB }, 'index.html': 12 * KB, 'style.css': 8 * KB },
  vault: {
    Attachments: { 'whiteboard.png': 3.1 * MB, 'interview.m4a': 381 * MB },
    Daily: { '2026-12-20.md': 2 * KB, '2026-12-21.md': 3 * KB, '2026-12-22.md': KB },
    'Book list.md': 5 * KB,
    'Recipes.md': 18 * KB,
  },
  skyrim: {
    Saves: { 'Save 41 - Whiterun.ess': 13 * MB, 'Save 42 - Riften.ess': 13 * MB, 'Save 43 - Solitude.ess': 14 * MB },
    'Skyrim.ini': 3 * KB,
    'SkyrimPrefs.ini': 4 * KB,
  },
  screenshots: {
    remote: { '20260314213355_1.jpg': 2.4 * MB, '20260704231240_1.jpg': 2.1 * MB, '20261108190512_1.jpg': 2.6 * MB },
    'screenshots.vdf': 61 * KB,
  },
  chrome: { Bookmarks: 84 * KB },
  edge: { Bookmarks: 12 * KB },
  wifi: {
    'Airport Free.xml': KB,
    'Cafe Luna.xml': KB,
    'Grandma.xml': KB,
    'Home.xml': KB,
    'Home 5G.xml': KB,
    'Office.xml': KB,
  },
  'git-config': KB,
  vscode: 4 * KB,
  variables: { 'Variables.reg': 2 * KB },
  models: { blobs: { 'sha256-6a0746a1ec1a': 4.7 * GB, 'sha256-c5396e06af29': 18 * GB }, manifests: { 'library.json': KB } },
  programs: { 'installed-programs.txt': KB, 'programs.json': 3 * KB, 'winget.json': 4 * KB },
  desktop: {
    'For the bank': { 'Statement October.pdf': 220 * KB, 'Statement November.pdf': 240 * KB },
    'Birthday video.mp4': 1.3 * GB,
    'Flat plan.pdf': 4 * MB,
    'New logo.psd': 88 * MB,
    'Phone numbers.xlsx': 21 * KB,
  },
  documents: {
    Contracts: { 'Flat.pdf': 1.8 * MB, 'Work.pdf': 940 * KB },
    Taxes: { 'Taxes 2024.pdf': 2.2 * MB, 'Taxes 2025.pdf': 2.4 * MB },
    Thesis: { 'Interviews.zip': 5.9 * GB, 'Thesis final.docx': 7 * MB, 'Thesis final 2.docx': 7.1 * MB },
    'CV.docx': 64 * KB,
  },
  recordings: Object.fromEntries(lectures),
  pictures: { 'Summer 2025': { 'IMG_2041.jpg': 4.1 * MB, 'IMG_2042.jpg': 3.8 * MB }, 'Passport.jpg': 2.9 * MB },
  photos: {
    2023: { 'DSC_0114.nef': 26 * MB, 'DSC_0115.nef': 27 * MB },
    2024: { 'DSC_1890.nef': 26 * MB, 'DSC_1891.nef': 28 * MB },
    2025: { 'DSC_3302.nef': 27 * MB, 'DSC_3303.nef': 25 * MB },
  },
  blender: { '4.3': { config: { 'startup.blend': 1.2 * MB, 'userpref.blend': 14 * KB }, scripts: { 'addons.zip': 94 * MB } } },
  telegram: { tdata: { 'key_datas': 388, 'user_data.zip': 738 * MB }, 'Telegram.exe': 160 * KB },
  onedrive: { Family: { 'Recipes.docx': 340 * KB, 'Shopping list.xlsx': 18 * KB }, 'Getting started.pdf': 1.1 * MB },
  waiting: { 'Winter walk': walk },
  Audacity: { 'audacity.cfg': 24 * KB, 'Plug-ins': { 'noise-gate.ny': 186 * KB } },
  HandBrake: { 'presets.json': 96 * KB, logs: { 'activity.txt': 1.3 * MB } },
  Notion: { Partitions: { 'notion.db': 6.6 * MB }, 'config.json': 3 * KB },
  'draw.io': { 'config.json': 2 * KB, 'recent.json': 36 * KB },
};

export const contentOf = ({ id }: ReportItem): Folder | number | undefined => FILES[id];

/** The same files as they lie in a folder of their own. */
export function filesOf(item: ReportItem): Folder {
  const content = contentOf(item) ?? {};
  return typeof content === 'number' ? { [baseName(item.path)]: content } : content;
}
