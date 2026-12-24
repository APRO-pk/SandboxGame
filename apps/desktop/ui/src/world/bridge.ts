// The panels' link to the native app. Commands and events are typed from
// src/generated/ipc.ts, which is generated from the Rust side, so a wrong name
// or a wrong argument is a type error. Outside the app (a plain browser, the
// screenshot tests) every call returns null and no event arrives.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Commands, Events } from '../generated/ipc';

export type * from '../generated/ipc';

export const inApp = '__TAURI_INTERNALS__' in window;

type NoArgs = { [K in keyof Commands]: Commands[K]['args'] extends null ? K : never }[keyof Commands];
type WithArgs = Exclude<keyof Commands, NoArgs>;

export function call<K extends NoArgs>(cmd: K): Promise<Commands[K]['result'] | null>;
export function call<K extends WithArgs>(cmd: K, args: Commands[K]['args']): Promise<Commands[K]['result'] | null>;
export async function call(cmd: keyof Commands, args?: unknown): Promise<unknown> {
  if (!inApp) return null;
  return args === undefined ? invoke(cmd) : invoke(cmd, { args });
}

export function on<E extends keyof Events>(event: E, cb: (payload: Events[E]) => void): () => void {
  if (!inApp) return () => {};
  const stop = listen<Events[E]>(event, (e) => cb(e.payload));
  return () => void stop.then((f) => f());
}

let lastRects = '';

/** Sends every glass panel's and the frame's rectangles (CSS pixels) so the world blurs under them. Unchanged layouts are not resent. */
export function reportPanels(): void {
  const rects = [...document.querySelectorAll('.panel, .chrome')]
    .filter((el) => getComputedStyle(el).visibility !== 'hidden')
    .map((el) => {
    const r = el.getBoundingClientRect();
    return [r.x, r.y, r.width, r.height].map(Math.round) as [number, number, number, number];
  });
  const key = JSON.stringify(rects);
  if (key === lastRects) return;
  lastRects = key;
  void call('set_panels', { rects });
}
