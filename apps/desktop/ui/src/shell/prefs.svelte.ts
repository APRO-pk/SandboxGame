// The player's layout and display choices, kept on this computer between
// sessions. One JSON object in localStorage; anything missing or broken
// falls back to the defaults, and the older single keys (mode, depth,
// labMode) are read once so nobody loses their choice.
import { defaults, parse, KEY, type Prefs } from './prefs-core';

export { defaults, LIMITS, type LabMode, type Prefs } from './prefs-core';

export const prefs = $state<Prefs>(parse(localStorage.getItem(KEY)));

export function savePrefs(): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(prefs));
  } catch {
    // A full or blocked store only costs the saved layout.
  }
}

/** Puts the layout (not the display choices) back as it was. */
export function resetLayout(): void {
  const d = defaults();
  prefs.navCollapsed = d.navCollapsed;
  prefs.sideWidth = d.sideWidth;
  prefs.sideOpen = d.sideOpen;
  prefs.leftWidth = d.leftWidth;
  prefs.leftOpen = d.leftOpen;
  prefs.dockHeight = d.dockHeight;
  prefs.dockOpen = d.dockOpen;
  prefs.folded = {};
}
