// The panels' link to the native world: commands out, one `frame` event in.
// Outside the app (a plain browser, the screenshot tests) every call is a no-op.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export type Frame = {
  anchor: [number, number] | null;
  selected: string | null;
  phase: 'building' | 'ready' | 'flying';
  altitude_m: number;
  speed_m_s: number;
  tick: number;
  frame_ms: number;
  adapter: string;
};

export const inApp = '__TAURI_INTERNALS__' in window;

export async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  return inApp ? invoke<T>(cmd, args) : null;
}

export function onFrame(cb: (f: Frame) => void): () => void {
  if (!inApp) return () => {};
  const stop = listen<Frame>('frame', (e) => cb(e.payload));
  return () => void stop.then((f) => f());
}

let lastRects = '';

/** Sends every glass panel's rectangle (CSS pixels) so the world blurs under them. Unchanged layouts are not resent. */
export function reportPanels(): void {
  const rects = [...document.querySelectorAll('.panel')].map((el) => {
    const r = el.getBoundingClientRect();
    return [r.x, r.y, r.width, r.height].map(Math.round);
  });
  const key = JSON.stringify(rects);
  if (key === lastRects) return;
  lastRects = key;
  void call('set_panels', { rects });
}
