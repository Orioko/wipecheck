export function maskText(text: string): string {
  return text.replace(/[\p{L}\p{N}]/gu, '•');
}
