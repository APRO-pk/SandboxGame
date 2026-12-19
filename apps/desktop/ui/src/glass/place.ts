// Where a panel that follows a point in the world goes: beside the point on
// the reading-direction side, on the other side if there is no room, always
// on screen, and never over the top toolbar row.

export type Viewport = { width: number; height: number; rtl: boolean };

export const GAP = 24;
export const MARGIN = 8;
export const TOP = 80;

export function place(anchor: [number, number], w: number, h: number, v: Viewport): { x: number; y: number } {
  const after = v.rtl ? anchor[0] - GAP - w : anchor[0] + GAP;
  const before = v.rtl ? anchor[0] + GAP : anchor[0] - GAP - w;
  const fits = (x: number) => x >= MARGIN && x + w <= v.width - MARGIN;
  const x = fits(after) ? after : fits(before) ? before : Math.min(Math.max(after, MARGIN), v.width - w - MARGIN);
  const y = Math.min(Math.max(anchor[1] - 40, TOP), v.height - h - MARGIN);
  return { x, y };
}
