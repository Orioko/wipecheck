import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { BackupSummary, FoundCopy, RestoreReport, RestoreSummary } from '../../web/src/types.ts';
import { ITEMS } from '../demo/src/madeUpItems.ts';
import { folderOfLink } from '../demo/src/outside/guideLinks.ts';
import type { OpenedWindow } from '../demo/src/outside/Outside.ts';
import { startDemo } from './startDemo.ts';

const NO_COPY = { key: 'noCopyHere' };
const folderIn = (window: OpenedWindow | undefined) => (window?.kind === 'folder' ? window.folder : null);
const placesOf = ({ items }: RestoreReport) => new Map(items.map(({ id, path, obstacle }) => [id, { path, obstacle }]));

test('the visitor finds the copy in both parts of the demo', async () => {
  for (const [act, around] of [['before', 'D:\\Backups'], ['after', 'E:\\']] as const) {
    const { ask, askAndChoose, disk } = startDemo(act);
    const [copy] = await askAndChoose<FoundCopy[]>(around, 'browse_copies');
    assert.ok(disk.has(copy!.folder));
    const [inside] = disk.list(copy!.folder);
    assert.deepEqual(await askAndChoose(inside!.path, 'browse_copies'), [copy]);
    assert.ok((await ask<RestoreReport>('open_copy', { id: copy!.id })).items.length > 0);
  }
});

test('a wrong folder gets the answer of the program, and a closed window none', async () => {
  const { askAndChoose } = startDemo();
  for (const folder of ['D:\\', 'D:\\Photos', 'C:\\Users\\sam\\Documents', 'E:\\']) {
    await assert.rejects(askAndChoose(folder, 'browse_copies'), NO_COPY);
  }
  assert.equal(await askAndChoose(null, 'browse_copies'), null);
  assert.equal(await askAndChoose(null, 'pick_folder'), null);
  assert.equal(await askAndChoose('D:\\Movies', 'pick_folder'), 'D:\\Movies');
});

test('an item goes to the chosen folder, but not back to the drive with the copy', async () => {
  const { ask, askAndChoose, disk } = startDemo('after');
  const choose = (folder: string | null) => askAndChoose<RestoreReport>(folder, 'pick_item_folder', { id: 'screenshots' });
  await assert.rejects(choose('E:\\wipecheck-backup'), { key: 'insideCopy' });
  await assert.rejects(choose('E:\\For Anna'), { key: 'onCopyDrive', args: { drive: 'E:' } });
  assert.equal(await choose(null), null);

  const { path, obstacle } = placesOf(await choose('D:\\Movies')).get('screenshots')!;
  assert.match(path, /^D:\\Movies\\\w/);
  assert.equal(obstacle, null);
  await ask('restore', { ids: ['screenshots'], replaces: false });
  assert.ok(disk.has(path));
});

test('a drive that is gone gets a folder instead', async () => {
  const { askAndChoose } = startDemo('after');
  const { drives } = await askAndChoose<RestoreReport>('D:\\Movies', 'pick_drive_folder', { drive: 'F:' });
  assert.deepEqual(drives, [{ drive: 'F:', folder: 'D:\\Movies' }]);
});

test('a made copy lies on the drive with its files, its guide and the program', async () => {
  const { ask, disk, outside } = startDemo();
  const { folder, places } = await ask<BackupSummary>('backup', { ids: ['ssh', 'git-config'], destination: 'E:\\' });
  await ask('save_guide', { folder, title: 'Guide', page: '<p>How</p>' });
  assert.ok(disk.has('E:\\Wipecheck.exe') && disk.has(`${folder}\\Guide.html`));
  assert.ok(disk.has(`${folder}\\${places['ssh']}\\id_ed25519`));
  assert.ok(disk.has(`${folder}\\${places['git-config']}\\.gitconfig`));

  await ask('open_backup', { folder });
  assert.equal(folderIn(outside.getWindows().at(-1)), folder);
  await ask('open_guide', { folder });
  const guide = outside.getWindows().at(-1);
  assert.deepEqual(guide?.kind === 'guide' && [guide.name, guide.page], ['Guide.html', '<p>How</p>']);
});

test('every file of a copy with a password has another ending', async () => {
  const { ask, disk } = startDemo();
  await ask('set_password', { password: 'secret' });
  const { folder, places } = await ask<BackupSummary>('backup', { ids: ['ssh'], destination: 'E:\\' });
  const names = disk.list(`${folder}\\${places['ssh']}`).map(({ name }) => name);
  assert.ok(names.length > 0 && names.every((name) => name.endsWith('.age')));
});

test('"Show in folder" leads to the files of every item', async () => {
  const { ask, disk, outside } = startDemo();
  for (const { id, path } of ITEMS) {
    if (!path) continue;
    await ask('show_item', { id });
    const window = outside.getWindows().at(-1);
    assert.ok(window?.kind === 'folder' && path.startsWith(window.folder), id);
    if (window.chosen) assert.equal(`${window.folder}\\${window.chosen}`, path);
    assert.ok(disk.list(window.folder).length > 0, id);
  }
});

test('what is back can be shown in the copy, on the PC and in the folder with replaced files', async () => {
  const { ask, disk, outside } = startDemo('after');
  const shownBy = async (command: string, args: object) => {
    await ask(command, args);
    return folderIn(outside.getWindows().at(-1))!;
  };
  for (const { id } of (await ask<RestoreReport>('open_copy')).items) {
    assert.ok(disk.list(await shownBy('show_saved', { id })).length > 0, id);
  }
  const { replaced } = await ask<RestoreSummary>('restore', { ids: ['git-config'], replaces: true });
  assert.equal(await shownBy('show_restored', { id: 'git-config' }), 'C:\\Users\\sam');
  assert.deepEqual(disk.list(await shownBy('open_replaced', { folder: replaced[0] })).map(({ name }) => name), ['C']);
  assert.ok(disk.has(await shownBy('open_copy_folder', {})));
});

test('other programs are only named', async () => {
  const { ask, outside } = startDemo();
  const nameAfter = async (command: string, args: object = {}) => {
    assert.ok(!(await ask(command, args)));
    const window = outside.getWindows().at(-1);
    return window?.kind === 'program' ? window.name : null;
  };
  assert.equal(await nameAfter('open_browser', { id: 'chrome' }), 'Chrome');
  assert.deepEqual(await nameAfter('open_page', { page: 'installedPrograms' }), { key: 'demo.installedApps' });
  assert.equal(await nameAfter('open_docker'), 'Docker Desktop');
  assert.deepEqual(await nameAfter('find_recovery_key'), { key: 'demo.recoveryKeys' });
});

test('a closed window leaves the others open', async () => {
  const { ask, outside } = startDemo('after');
  await ask('open_program_list');
  await ask('open_copy_folder');
  outside.getWindows().at(-1)!.leave(null);
  assert.deepEqual(outside.getWindows().map(({ kind }) => kind), ['list']);
});

test('a link of the guide leads to a folder of the copy', () => {
  assert.equal(folderOfLink('./secrets/2%20SSH%20keys/', 'E:\\copy'), 'E:\\copy\\secrets\\2 SSH keys');
});
