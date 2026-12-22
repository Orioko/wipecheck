import { useId, ViewTransition, type ReactNode } from 'react';

interface RingProps {
  /** From 0 to 1. */
  value: number;
  size: 'small' | 'medium' | 'large';
  /** `steps` shows what is done in green and what is left in red. */
  tone?: 'accent' | 'risk' | 'safe' | 'steps';
  /** Cuts the ring into equal parts, one for every step. */
  segments?: number;
  isSearching?: boolean;
  /** The only big ring of the screen. It travels to its place on the next screen. */
  isShared?: boolean;
  children?: ReactNode;
}

const CIRCLE = { cx: 60, cy: 60, pathLength: 100, fill: 'none' };
const GAP = 1.8;
/** Shorter parts look like noise. */
const MOST_SEGMENTS = 14;
const canCut = (segments: number) => segments !== 1 && segments <= MOST_SEGMENTS;

export function Ring({ value, size, tone = 'accent', segments = 1, isSearching, isShared, children }: RingProps) {
  const maskId = useId();
  const share = Math.min(Math.max(value, 0), 1) * 100;
  const isCut = canCut(segments);
  const ring = (
    <div className={`ring ring--${size} ring--${tone}`}>
      {isSearching && <div className="ring__beam" />}
      <svg className="ring__drawing" viewBox="0 0 120 120" aria-hidden="true">
        {isCut && (
          <mask id={maskId}>
            <circle {...CIRCLE} className="ring__cut" r="53" strokeDasharray={`${100 / segments - GAP} ${GAP}`} />
          </mask>
        )}
        <circle className="ring__face" cx="60" cy="60" r="53" />
        <circle {...CIRCLE} className="ring__groove" r="34" />
        <circle {...CIRCLE} className="ring__groove" r="20" />
        <g mask={isCut ? `url(#${maskId})` : undefined} strokeLinecap={isCut ? 'butt' : 'round'}>
          <circle {...CIRCLE} className="ring__track" r="53" />
          <circle {...CIRCLE} className="ring__value" r="53" strokeDasharray={`${share} 100`} opacity={share > 0 ? 1 : 0} />
        </g>
      </svg>
      <div className="ring__center">{children}</div>
    </div>
  );
  return isShared ? (
    <ViewTransition name="ring" share="travel" default="none">
      {ring}
    </ViewTransition>
  ) : (
    ring
  );
}
