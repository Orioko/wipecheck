const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];

export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1000 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = unit === 0 || value >= 10 ? 0 : 1;
  return `${value.toFixed(digits)} ${UNITS[unit]}`;
}

export function maskText(text: string): string {
  return text.replace(/[\p{L}\p{N}]/gu, '•');
}

export function countLabel(count: number, one: string): string {
  return `${count} ${count === 1 ? one : `${one}s`}`;
}

export const totalBytes = (items: { sizeBytes: number | null }[]) =>
  items.reduce((sum, item) => sum + (item.sizeBytes ?? 0), 0);
