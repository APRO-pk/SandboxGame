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

## Planet editor and material planets

**Built:**

- `crates/orbits/src/planet.rs`: a planet from up to eight layers of iron,
  rock, water, ice or hydrogen and helium, with a day length and an air
  (pressure and kind). It works out radius, mass, density, surface gravity,
  escape speed, low orbit speed, the height of an orbit that keeps pace with
  the spin, air density at the ground, and whether the planet keeps its air
  (escape speed against six times the molecules' speed in 1000 K upper air).
- Six starting points, four of them material planets: Earth, Mars, an iron
  world, a water world, an ice moon and a gas dwarf.
- **Worlds → Planet editor:** presets, layer editor, a cut-away drawing with
  each layer's share of the mass, the readings, notes, and **Fly from here**,
  which sets the launch gravity and air.

**Honest limits:** layer densities are typical values inside a planet, so
Earth comes out within 1 % of its real mass but Mars about a quarter too
heavy (its rock is less squeezed). Flying there keeps Earth's size and spin;
only gravity and air change, and the panel says so.

**Checked:** Earth's gravity, escape speed, geostationary height and air
within a few per cent; Mars lighter with thin air it keeps; a small moon
losing its air; Earth losing hydrogen; bad designs named. Visual test
`worlds-planets`.

## Scenario roller with seed codes

**Built** (`crates/game/src/roller.rs`): a 40-bit seed rolls a whole
mission (goal, judge, budget, and the world: Earth as is, Earth with other
gravity and air, or a material planet). The seed is shown as an eight-letter
Crockford code (no I, L, O or U); typing it back is forgiving about case,
dashes and O/I/L. **Today's** code depends only on the date. The roller sits
at the top of **Game → Challenges** and opens the rolled mission in the goal
editor.

**Checked:** codes round-trip; the same code gives the same mission; 300
seeds give over 40 different missions across five or more worlds; the daily
seed depends only on the date; a rolled form is a valid mission. Visual test
`game-roller`.

## Crew multiplayer and mission control

**Built:**

- `crates/class/src/crew.rs`: deterministic lockstep. A turn is six ticks
  (a tenth of a second). The **pilot** seals each turn with throttle and
  pointing; the **engineer** (and the pilot) can fire the next stage or cut
  the engines, landing on the next turn; **mission control**'s commands land
  after a signal delay of up to 60 s; **observers** watch. Commands are
  merged in any order to the same turn. Every computer replays the turns on
  its own copy from the same seed and reports its world hash; the agreement
  names any computer that has drifted.
- **Server:** crews, members, turns, queued commands and hashes in SQLite;
  routes under `/api/crew` and `/api/me/crews`.
- **App:** **Game → Crew**. Start a crew flight with the builder's craft and
  your gravity and air (you are the pilot), or join a classmate's in any
  role. It shows the crew, the flight readings, turns sealed and replayed,
  whether every computer is in step, and this computer's world hash.

**Checked (the phase 6 check):** three computers over real HTTP fly 600
turns with an engineer's stage and mission control's delayed cut; all three
hashes match, the stage lands on the next turn and the cut 20 turns later; a
computer reporting a wrong hash is named (`crates/server/tests/crew.rs`).
Three copies of the app's own crew code against a real server agree turn
for turn (`crew::tests`). Visual tests `game-crew-flight`, `game-crew-lobby`.

**Not yet:** the crew flight shows readings, not the 3D view.

## Roles and the classroom space agency

**Built** (`crates/class/src/agency.rs`, server `/api/me/agency`,
`/api/me/reviews`, `/api/reviews/{id}/sign`, teacher
`/api/classes/{id}/agency`; app **Game → Agency**):

- Four departments with role cards: Propulsion, Structures, Guidance and
  Mission control. A student joins one.
- **Design review:** send the builder's craft; everyone sees its fingerprint
  so all sign the same design. Each department sees its own numbers worked
  out from the craft (thrust over weight and speed change; mass, length over
  width and parts; stability margin, nose cone and fins; cost and budget).
- A design is **cleared to launch** only when every department with members
  has signed; any refusal stops it and must give a reason someone can act
  on. Signing again after a fix replaces the refusal.

**Checked:** status logic (waiting, refused, cleared, re-signing), refusal
reasons, evidence for the orbiter, and the full flow over HTTP. Visual test
`game-agency`.

## Survival bases

**Built** (`crates/vehicles/src/base.rs`; app **Vehicles → Base**):

- A crew on the Moon (354 hours of sun, then 354 of night) or Mars (a 24.6
  hour sol, a third of Earth's sunlight). Each person uses 0.84 kg oxygen,
  3.5 kg water and 1.8 kg food a day and 1 kW for heat and air.
- Solar panels, a battery, a reactor, splitting water for oxygen (5.5 kWh a
  kilogram), water recycling, a Sabatier reactor that turns breathed-out CO2
  back into water, a greenhouse and ice mining.
- The base runs hour by hour; the panel draws each store over the days and
  names the first one to run out, and on which day.

**Checked:** oxygen from stores alone runs out on day 59–60; the Moon
outpost lasts 120 days; with no battery the base fails in the first lunar
night (day 15–16); Sabatier adds water; bad designs are named. Visual test
`vehicles-base`.

## Data packs and plug-ins

**Built** (`crates/formats/src/datapack.rs`, `apps/desktop/src-tauri/src/packs.rs`;
app **Game → Packs**; example `assets/packs/starter.datapack.json`):

- One JSON file (`sandbox-datapack`, schema 1) holding challenges, planets,
  text scripts and WebAssembly plug-ins, up to 64 things and 4 MB.
- On install every item is checked the way it will be used: challenges as
  missions, planets by the planet editor, scripts by the parser, plug-ins by
  the loader, which refuses any import by name. A signed pack whose
  signature no longer matches is refused. Packs signed by a school this
  computer has joined show **From your school**; others show **Signed** or
  **Unsigned**.
- Challenges copy into your own challenges (practice, never marked);
  scripts load into the Program tab; planets fly the next launch; a plug-in
  gives its reading for the speed, mass and height you type.

**Checked:** the example pack installs and its kinetic energy plug-in reads
1 MJ for 2 t at 1 km/s; a plug-in importing `wasi.fd_write` is refused; a
broken script or challenge is named; a changed signed pack is refused and a
school key is recognised; pack challenges land in your challenges. Visual
test `game-packs`.

## The public library and teacher collections

**Built** (server `crates/server/src/api/library.rs`; app **Game → Library**):

- Anyone in the school shares a pack made from their own challenges and
  text program. It waits for the teacher; the teacher approves it or sends
  it back with a reason the author sees. The teacher's own shares go
  straight on the shelf.
- The server checks scripts and plug-ins on the way in and **signs** every
  approved pack it hands out, so the app shows it as from the school.
- Ratings of 1 to 5 stars, one per person. **Remix** shares a new version
  that credits the whole chain ("Orbit kit by Ayesha").
- **Report** with a reason; three reports take an item off the shelf until
  the teacher looks again, with the reasons in the queue.
- Teachers make **collections** of approved items for the class.

**Checked:** over real HTTP (`crates/server/tests/library.rs`): pending
items are hidden from others; a plug-in that imports is refused; send-back
needs a reason; approved packs are signed and a changed one fails the
signature; ratings average; a remix credits the original; collections take
approved items only and only from the teacher; three reports hide an item
and show in the queue. Visual test `game-library`.

**Not yet:** the library lives on the school server, so it is shared within
one school. There is no internet-wide library.
