import { Fragment, type ReactNode } from 'react';
import type { InterfaceKey } from './locales.ts';
import { useTranslation } from './TranslationProvider.tsx';

interface PhraseProps {
  name: InterfaceKey;
  values: Record<string, ReactNode>;
}

/** A translated text with elements inside, in the word order of each language. */
export function Phrase({ name, values }: PhraseProps) {
  const { split } = useTranslation();
  return split(name).map((part, index) => <Fragment key={index}>{index % 2 === 1 ? values[part] : part}</Fragment>);
}
