---
target: the glass HUD (App.svelte)
total_score: 30
max_score: 40
na_heuristics: 
p0_count: 0
p1_count: 1
target_identity: "file:C:\\Users\\laiba\\Downloads\\SandboxGame-claude-lucid-galileo-m46p0e\\SandboxGame-claude-lucid-galileo-m46p0e\\apps\\desktop\\ui\\src\\App.svelte"
target_fingerprint: "sha256:6a263f9b4ea3df7b885e42db0868cc7b5598db3ed46833ad5537801e5ef53dfc"
target_path: "C:\\Users\\laiba\\Downloads\\SandboxGame-claude-lucid-galileo-m46p0e\\SandboxGame-claude-lucid-galileo-m46p0e\\apps\\desktop\\ui\\src\\App.svelte"
timestamp: 2026-12-22T07-47-48Z
slug: apps-desktop-ui-src-app-svelte
closed: true
---
## Design Health Score

| # | Heuristic | Score | Key Issue |
|---|-----------|-------|-----------|
| 1 | Visibility of System Status | 3 | Gauges, status words, disabled-until-ready nav; no explicit async/loading affordance in the HUD markup |
| 2 | Match System / Real World | 4 | Fluent domain language (thrust, stage, skin temperature); "failure is data" framing |
| 3 | User Control and Freedom | 3 | Reversible toggles, closable panels, Esc on tooltips; no global undo for build edits |
| 4 | Consistency and Standards | 3 | Excellent interaction patterns; ~10 hardcoded strings bypass the 153-call t() table; raw colors bypass tokens |
| 5 | Error Prevention | 3 | Flight/map disabled until buildable, maxlength, constrained dropdowns; destructive ✕ deletes have no confirm |
| 6 | Recognition Rather Than Recall | 3 | Everything visible and text-labeled; tiny glyph row-tools; the "visible everything" is also the wall |
| 7 | Flexibility and Efficiency | 3 | Superb keyboard model; no screen-switch hotkeys or command palette |
| 8 | Aesthetic and Minimalist Design | 2 | Top toolbar is a 16–19-control wall mixing nav, view toggles, modes, and overlays at equal weight |
| 9 | Error Recovery | 3 | "Failure is data" graphs as recovery; limited form-error UX to assess statically |
| 10 | Help and Documentation | 3 | Tooltips, Coach, glossary, codex, lessons, captions; help is contextual but fragmented, no search |
| **Total** | | **30/40** | **Good** |

## Design Specificity Verdict — Highly specific (authored for this product)

**LLM assessment:** This could not be dropped into an unrelated product. Gauges that are literally `role="meter"` readings, a palette whose names are materials and propellants, status shown as word-plus-color, the depth dial, and "every effect is a measurement" are all expressions of this product's thesis. The composition is coherent and intentional. The one category-generic risk is the top toolbar itself — a flat strip of equal-weight buttons is a pattern any app could wear; here it's filled with product-specific content but not product-specific *structure*.

**Deterministic scan:** `impeccable detect` (regex mode, 88 files) — **0 anti-patterns**, 1 advisory (`codex-grid-background` in VehiclesScreen.svelte:163, justified by the grid-floor art direction). The detector missed the color-token and i18n drift (regex-only, no design-system contract loaded); the design review caught both.

**Visual overlays:** Not available — this is a Tauri desktop app with no URL to inject into, and it was not launched for a CDP attach. No user-visible overlay was produced.

## Overall Impression

A HUD with real craft and a clear point of view, carried by an unusually disciplined component layer. The single biggest opportunity isn't adding anything — it's **imposing hierarchy on the top toolbar**, which currently flattens navigation, view toggles, modes, and flight overlays into one 16-to-19-button strip. Fix that and the product's confidence shows through.

## What's Working

1. **The glass primitives are a genuine system.** `Gauge`, `List`, `Toolbar`, `Panel`, `Button` each encode accessibility and product meaning (meter semantics, listbox keyboarding, status-as-word). This is the strongest part of the build.
2. **Domain voice is fluent.** "Skin temperature, share of 500 K", stress as "share of strength in use", templates, the depth dial — it speaks a student's and a teacher's language without jargon walls.
3. **Error prevention by state.** Flight and Map are disabled until there's something to fly; the name field is length-capped; propellant and fin counts come from constrained pickers.

## Priority Issues

**[P1] The top toolbar is a wall of options**
- **Why it matters:** Nine screen-nav buttons + blur/low-detail/depth/words/class/teacher/settings + stress/heat/forces in flight = up to ~19 controls in one undifferentiated roving strip, all at equal visual weight, mixing *where you are* (navigation) with *what you see* (view toggles) and *what mode you're in* (class/teacher/settings). Working-memory limits are ~4; top-level nav should be ≤5. A Class-8 first-timer can't tell which button starts building from which recolors the rocket.
- **Fix:** Separate the axes. Primary screen nav as its own small group (≤6, the rest grouped). View toggles (blur, low-detail, words, overlays) into a "View" cluster or menu. Modes (class/teacher/settings) to an edge. Give the active screen clear dominance.
- **Suggested command:** `/impeccable layout`

**[P2] Two strong systems are honored inconsistently**
- **Why it matters:** The `t()` i18n table backs 153 strings but ~10 user-facing labels are hardcoded English (Vehicles, Explore, Worlds, Game, Lessons, Stress, Heat, Insert, two tooltips). The color tokens are mandated and Rust-enforced but ~30 components use raw `rgba`/hex — including the sky-blue token value retyped by hand. Both drifts cluster in secondary screens and flight overlays — the features added last. It reads as two products stitched at the edges.
- **Fix:** Route the stragglers through `t()` and through CSS token vars; add lint so new bypasses fail.
- **Suggested command:** `/impeccable clarify` (strings) + `/impeccable extract` (tokens)

**[P3] The depth dial — the product's signature — is a buried binary toggle**
- **Why it matters:** The whole positioning is "one world, Class 7 to Class 12, via a depth dial." In the HUD it's one of 19 buttons, labeled "Standard"/"Explorer" with meaning only in a tooltip. The differentiator doesn't read as one.
- **Fix:** Give depth more presence and a clearer label; consider more than two rungs to match the "dial" metaphor.
- **Suggested command:** `/impeccable clarify`

**[P3] No global undo for build edits**
- **Why it matters:** Removing a part or deleting a group (✕) is immediate and unrecoverable. In a build-and-iterate sandbox, an accidental delete costs work. "Failure is data" covers flight, not edits.
- **Fix:** Add undo/redo for stack and group edits, or a brief undo toast.
- **Suggested command:** `/impeccable harden`

## Persona Red Flags

**Alex (Power User):** Keyboard model is strong, but reaching "Game" means arrowing through a 19-button strip; no hotkeys for screen switching, no command palette, no bulk part operations. Fast once learned, slow to traverse.

**Sam (Accessibility-Dependent):** Among the best-served here — focus rings, roving tabindex, listbox, `role="meter"`, status-as-word, `lang="en"`. Red flags: text-size caps at 160% (< 200%); flat heading hierarchy (all `<h2>`, no `<h1>`); tooltip `visibility:hidden` may drop its `aria-describedby` target from the a11y tree while closed.

**Priya (Class 8 first-timer — project persona):** Meets ~19 controls at once with terse labels. Can't tell navigation from view toggles; "Explorer/Standard" means nothing without hovering; no obvious "start here." High risk of poking the wrong control before building anything.

## Minor Observations

- Row-tools (↑ ↓ ✕) are tiny glyph buttons; they carry `aria-label`s (good) but lean on arrow/x convention for sighted users.
- "Colour" (British) in hardcoded tooltips — pick one spelling convention for the string table.
- Legend uses `role="note"` — reasonable; confirm it's announced where you want it.

## Questions to Consider

- What if the top bar showed only screen navigation, and everything else (view toggles, overlays, modes) lived in grouped clusters that appear in context?
- Does the depth dial deserve to be the most prominent control on screen, not the 11th button?
- What would a confident "start here" look like for a student who has never opened the app?
