// Captions for the sounds the game would make (access setting). Each one is
// worked out from two summaries in a row, so it never depends on timing.

import { translate, type Lang } from '../i18n/core.ts';

export type Moment = {
  phase: string;
  throttle: number;
  stages_left: number;
  failed: boolean;
  goal_met: boolean;
  scrubbing: boolean;
};

/** What a listener would have heard between `before` and `now`, in words. */
export function captionsBetween(before: Moment | null, now: Moment, lang: Lang = 'en'): string[] {
  if (!before || now.scrubbing || before.scrubbing) return [];
  const out: string[] = [];
  if (now.stages_left < before.stages_left) out.push(translate(lang, 'caption.stage'));
  if (before.throttle === 0 && now.throttle > 0) out.push(translate(lang, 'caption.light'));
  if (before.throttle > 0 && now.throttle === 0 && !now.failed) out.push(translate(lang, 'caption.quiet'));
  if (!before.failed && now.failed) out.push(translate(lang, 'caption.break'));
  if (before.phase !== 'orbit' && now.phase === 'orbit') out.push(translate(lang, 'caption.orbit'));
  if (before.phase === 'flying' && now.phase === 'crashed') out.push(translate(lang, 'caption.crash'));
  if (!before.goal_met && now.goal_met) out.push(translate(lang, 'caption.goal'));
  return out;
}
