import { globSync, readFileSync } from 'node:fs';
import path from 'node:path';

const PROGRAM_NAME = 'Wipecheck';

/** An arrow of a function type is not the end of a tag. */
const TEXT_BETWEEN_TAGS = /(?<!=)>([^<>{}=;()]*\p{L}{2}[^<>{}=;()]*)</gu;
const TEXT_IN_ATTRIBUTE = /\b(?:title|alt|aria-label|placeholder)="([^"]*\p{L}{2}[^"]*)"/gu;

export function findTexts(code: string): string[] {
  const found = [TEXT_BETWEEN_TAGS, TEXT_IN_ATTRIBUTE].flatMap((pattern) => [...code.matchAll(pattern)]);
  return found.map((match) => match[1]!.trim());
}

const isPath = (text: string) => /^[A-Z]:\\/.test(text);

/** Texts that are written right into the components of a folder, by file. */
export function findHardcodedTexts(folder: string): { fileCount: number; found: Record<string, string[]> } {
  const files = globSync('**/*.tsx', { cwd: folder });
  const found: Record<string, string[]> = {};
  for (const file of files) {
    const texts = findTexts(readFileSync(path.join(folder, file), 'utf8'));
    const untranslated = texts.filter((text) => text !== PROGRAM_NAME && !isPath(text));
    if (untranslated.length > 0) found[file] = untranslated;
  }
  return { fileCount: files.length, found };
}
