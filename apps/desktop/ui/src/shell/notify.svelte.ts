// Messages for the player: a short-lived toast for each, and a log of the
// last few so nothing said in passing is lost. Errors stay longer and can
// carry one action ("Turn on low detail").

export type Kind = 'error' | 'info' | 'good';
export type Toast = {
  id: number;
  text: string;
  kind: Kind;
  at: Date;
  sticky: boolean;
  action?: { label: string; run: () => void };
};

export const toasts = $state<Toast[]>([]);
export const log = $state<Toast[]>([]);
let next = 1;

/** Says something to the player. Repeats of the same words refresh the toast instead of stacking. */
export function notify(
  text: string,
  kind: Kind = 'info',
  opts: { sticky?: boolean; action?: Toast['action'] } = {},
): number {
  const words = text.replace(/^Error:\s*/, '').trim();
  if (!words) return 0;
  const same = toasts.find((x) => x.text === words && x.kind === kind);
  if (same) dismiss(same.id);
  const toast: Toast = { id: next++, text: words, kind, at: new Date(), sticky: !!opts.sticky, action: opts.action };
  toasts.push(toast);
  while (toasts.length > 4) toasts.shift();
  log.unshift(toast);
  while (log.length > 40) log.pop();
  if (!toast.sticky) setTimeout(() => dismiss(toast.id), kind === 'error' ? 9000 : 4000);
  return toast.id;
}

export function dismiss(id: number): void {
  const i = toasts.findIndex((x) => x.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

/** An error from the app, in the words the app gave. */
export const failed = (e: unknown) => void notify(String(e), 'error');
