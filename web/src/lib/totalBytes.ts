export const totalBytes = (items: { sizeBytes: number | null }[]) =>
  items.reduce((sum, item) => sum + (item.sizeBytes ?? 0), 0);
