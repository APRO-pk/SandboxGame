# Phase 6 results: version 2

Phase 6 builds every version 2 feature in the spec. Each section says what
was built, how it was checked and what is still rough.

## Text scripting and plug-ins

**Built** (`crates/script`):

- **A small Python-like language** for flight computers (`lang.rs`). Numbers,
  true/false, text, `if`/`elif`/`else`, `while`, `def`/`return`, `and`/`or`/`not`.
  The lines before `def tick():` run once at launch; `tick()` runs every frame.
- **Readings and controls only.** `altitude()`, `speed()`, `vertical_speed()`,
  `apoapsis()`, `periapsis()`, `thrust()`, `mass()`, `time()`, `throttle(%)`,
  `pitch(°)`, `stage()`, `print(…)`, plus `abs min max sqrt floor round clamp`
  and a seeded `random()`. There is no `import`, `open`, `eval` or any other
  name that could reach a file, the network or the clock.
- **Budgets:** 20 000 steps a tick, 256 variables, 32 nested calls, 20 KB of
  text. An endless loop stops with the line it was on.
- **WebAssembly plug-ins** (`plugin.rs`) run in the `wasmi` interpreter. A
  plug-in may import nothing at all, so a request for `wasi…fd_read`,
  `sock_open` or anything else is refused by name. Each call has a fuel
  budget and the module a 1 MB memory cap. A plug-in exports
  `read(t, altitude, speed, vertical, mass, thrust) -> f64`: one HUD reading.
- **In the app:** the Game screen's **Program** tab has **Blocks** and
  **Text**. A text program runs on the flight like a block program, shows what
  it printed, and shows the line it stopped on.

**Checked:** 14 crate tests (control flow, globals, the step budget,
recursion cap, no file or network names, errors with lines, seeded random,
the example; plug-ins: an instrument reading, three refused imports, an
endless loop running out of fuel, memory past the cap refused). The example
text program flies the kerosene orbiter template past 100 km and stages twice
(`play::tests`). Visual test `game-program-text`.
