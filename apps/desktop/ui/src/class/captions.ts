// Captions for the sounds the game would make (access setting). Each one is
// worked out from two summaries in a row, so it never depends on timing.

export type Moment = {
  phase: string;
  throttle: number;
  stages_left: number;
  failed: boolean;
  goal_met: boolean;
  scrubbing: boolean;
};

/** What a listener would have heard between `before` and `now`, in words. */
export function captionsBetween(before: Moment | null, now: Moment): string[] {
  if (!before || now.scrubbing || before.scrubbing) return [];
  const out: string[] = [];
  if (now.stages_left < before.stages_left) out.push('[Clunk: a stage separates]');
  if (before.throttle === 0 && now.throttle > 0) out.push('[Roar: the engines light]');
  if (before.throttle > 0 && now.throttle === 0 && !now.failed) out.push('[The engines go quiet]');
  if (!before.failed && now.failed) out.push('[Crack: a part breaks]');
  if (before.phase !== 'orbit' && now.phase === 'orbit') out.push('[Chime: in orbit]');
  if (before.phase === 'flying' && now.phase === 'crashed') out.push('[Crash: the craft hits the ground]');
  if (!before.goal_met && now.goal_met) out.push('[Chime: mission goal reached]');
  return out;
}
