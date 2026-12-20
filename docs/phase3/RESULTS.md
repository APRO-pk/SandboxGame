# Phase 3: core flight game

Phase 3 turns the foundations into a game: build a rocket from a starter kit,
fly it, break it, see why, and reach orbit. Everything below runs in the app
on the `claude/lucid-galileo-m46p0e` branch and is tested in CI.

## The check

The plan's check: build from the starter kit and reach a stable 300 km orbit
at 30 fps or more.

| Check | Result | Where |
| --- | --- | --- |
| The kerosene orbiter template reaches orbit | 291 × 296 km on the autopilot; hash pinned on every CI system | `crates/parts/tests/flight.rs` |
| The hydrogen orbiter template reaches orbit | About 290–296 km; hash pinned | same |
| The same craft in the app's own code reaches a stable orbit | Low point above 250 km, under 350 km high; the map shows it | `apps/desktop/src-tauri/src/game.rs` tests |
| A burn plan is predicted and flown | Predicted 295.7 × 646.5 km, flown 295.7 × 646.4 km | `crates/sim/tests/session.rs` |
| The build animation ends on the loaded craft | Identical objects at the end of the build and with no build | `crates/render/src/flight.rs` tests |
| 30 fps or more | **Your laptop.** Here only offscreen frames were rendered | Run the app, watch the Frame rate gauge (Standard) |

![The flight scenes, rendered offscreen through the app's own code](flight_frames.png)

![The panels over those scenes, with real flight data: title, builder, climb, break-up and map](hud.png)

## What was built

### Parts and vehicles (`crates/parts`, `crates/core`)

- Twelve starter-kit parts, all 2.5 m across, with generic names: two booster
  engines, two vacuum engines, a small hypergolic engine, three tanks, a
  decoupler, fins, a nose cone and a probe core.
- Engines take their numbers from the chemistry tables: mass flow from chamber
  pressure, throat area and c*, thrust from Isp.
- Tank walls, buckling and pressurisation from the materials (aluminium,
  steel, titanium, composite), so a design's strength comes from its parts.
- Three templates: a sounding rocket, a kerosene orbiter and a hydrogen
  orbiter. The builder edits them as a stack, which rebuilds them exactly.

### Flight (`crates/core/src/flight.rs`)

- The 1976 standard atmosphere, drag with a transonic rise, a side force from
  the angle of attack, engine thrust that changes with outside pressure,
  steering by reaction wheel and engine gimbal, staging and debris.
- Loads on every part each step: compression, tension and bending, against
  that part's own limits. Over the limit the craft breaks up and the failure
  is recorded: which part, which load, how much against what limit.
- An autopilot that flies a gravity turn to 300 km and circularises.

### Sessions, warp and planning (`crates/sim`)

- Time warp: 1–4× runs the full physics; 10× to 100,000× follows the orbit
  on rails, only above 100 km with the engines off. It drops back to 1× at
  the floor, before a planned burn, or when the player fires.
- The burn planner at the next high or low point, with the new orbit
  predicted before the burn.
- The recorder: a sample every 0.1 s, the inputs, the stagings and the rails
  spans. Any moment can be replayed exactly from the start, which is how the
  scrubber and the break-up replay work.

### The app (`apps/desktop`)

- **Builder:** templates, the parts list, the stack (add above the selected
  row, move, remove), material with the mass, strength and cost change,
  tank propellant and fill, fins, and live figures: mass, height, Δv, lift-off
  thrust to weight, stability and cost. The craft assembles on the pad from
  its own parts in about 2 seconds whenever it changes.
- **Flight:** real part shapes (tanks, cones, nozzles, fins), plumes coloured
  by propellant that lengthen with throttle and spread as the air thins,
  staging with the spent stage falling away, force arrows, the chase camera.
  Throttle and tilt sliders and keys, staging, the autopilot, time warp.
- **Map:** the path flown, the orbit now, the planned orbit, the craft and
  its high and low points. Drawn in kilometres: at metre scale the far
  planet speckled from lost precision.
- **Failure as data:** graphs of altitude, speed, air pressure on the nose,
  g, part load, angle of attack and mass; a scrubber over the whole flight;
  the "What broke" card with the load against its limit, the broken part in
  the warning colour, and a replay of the break-up.
- **Title screen** with a pixel-art launch loop, and a pixel-art card for the
  mission. Both are drawn by code from the shared palette at a whole-number
  scale; reduced motion shows a still frame.
- **Discovery and Sandbox modes.** Discovery has the first mission (a stable
  orbit about 300 km up) and the coach: it reads the design and the flight
  and offers three hints for the problem it sees, from a question to the
  answer, only when asked. Sandbox has no mission.
- **Explorer and Standard:** Explorer shows the four readings that matter;
  Standard shows all of them.
- **Words:** a glossary of 20 terms in English and Urdu with a plain line
  each. The panels stay in English for now.

## Not done, and why

- **Vapour cone at max-q.** The renderer has no transparency yet; a solid
  cone looked wrong. It comes with the transparent pass.
- **Earth's rotation.** Flights start from a planet that does not turn, so
  reaching orbit costs about 400 m/s more than from a real equatorial pad.
- **Flight in a plane.** Craft fly in one plane (up and east); turning north
  or south comes with the 3D flight model.
- **Symmetry editing beyond fins,** and parts attached to the side, come with
  the full builder; phase 3's builder is a stack.
- **Map labels** for the high and low points: the markers are there, the
  words are not yet.
- **The panels in Urdu.** Only the glossary is in Urdu.

## On your laptop

Run each line on its own in PowerShell, from the project folder:

```
git pull
```

```
cd apps\desktop\ui
```

```
npm install
```

```
npx tauri dev
```

Then check:

1. The title screen shows the pixel launch loop. Pick Discovery.
2. The kerosene orbiter assembles on the pad. Press **Launch**.
3. Press **Autopilot to orbit**. The Status reads **Orbit**, the mission card
   says **Mission complete**, and the low point is above 140 km.
4. Switch to **Standard** and watch the **Frame rate** gauge: 30 fps or more.
5. Press **M** for the map: blue orbit, white craft. Try **Circularise**.
6. Back in **Build**, launch again and, at about 30 seconds, drag the tilt
   slider to about 60°: a part breaks, the card says which and why, and
   **Replay the break-up** goes back to just before it.
