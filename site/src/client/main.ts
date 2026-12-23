import { followDemo } from './demo.ts';
import { startDiskMap } from './diskMap.ts';
import { closeOutside, offerLanguage } from './languages.ts';
import { followSteps } from './story.ts';

const find = <Element extends HTMLElement>(selector: string) => document.querySelector<Element>(selector)!;

offerLanguage(find('[data-offer]'));
closeOutside(find<HTMLDetailsElement>('[data-languages]'));
startDiskMap(find('[data-map]'));
followDemo(find('[data-demo]'));
followSteps(find('[data-story]'));
