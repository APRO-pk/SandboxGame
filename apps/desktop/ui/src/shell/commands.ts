// One list of everything the player can do from the menus, the command
// palette and the keyboard, so the three always agree.
export type Command = {
  id: string;
  label: string;
  /** The menu it sits in, also shown in the palette. */
  group: string;
  /** The shortcut, in words ("Ctrl+S"). */
  keys?: string;
  run: () => void;
  disabled?: boolean;
  /** A toggle's state, shown as a tick. */
  checked?: boolean;
  /** Why it is disabled, or what it does. */
  hint?: string;
};

export type Menu = { id: string; label: string; items: (Command | 'sep')[] };

/** Ranks a command against what was typed: every word must appear in the label, group or hint. */
export function matches(c: Command, query: string): number {
  const q = query.trim().toLowerCase();
  if (!q) return 1;
  const label = c.label.toLowerCase();
  const all = `${label} ${c.group.toLowerCase()} ${(c.hint ?? '').toLowerCase()}`;
  const words = q.split(/\s+/);
  if (!words.every((w) => all.includes(w))) return 0;
  if (label.startsWith(q)) return 3;
  if (words.every((w) => label.includes(w))) return 2;
  return 1;
}
