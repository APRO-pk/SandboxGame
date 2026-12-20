# Phase 5: version 1

Phase 5 has five tracks. This page records each one as it lands.

## Chemistry (done)

- **Lab screen:** seven experiments on a 320 × 180 pixel-art bench, with run, pause,
  1×, 4× and 16×, instruments (balance, gas volume, thermometers, pH) and every
  reaction listed with its equation, moles and heat.
- **Lab room:** the bench sits in a pixel-art lab room (wall panels, ceiling lamps, a
  wall screen, a shelf and a rack), lit by the lamps and by the flames.
- **Spirit burner:** stays lit on the wick until the fuel is nearly gone. Gas now
  mixes faster, warm gas spreads under a ceiling, and a flame burns dirty only once
  the air round it has gone stale: the jar in the methane experiment makes far more
  carbon monoxide than the open burner.
- **Propellant workshop:** pick a fuel and an oxidiser, set the mix, see the flame
  temperature, efficiency and exhaust; keep it and burn it in a rocket. Add your own
  substance from its formula, heat of formation and density.
- **Work it out:** amounts (limiting reagent, yield, heat), equilibrium (which way it
  shifts) and cells (voltage from two half-cells), each with its working.
- **Replays:** CI runs every experiment for ten seconds on Windows, both Macs and
  Linux and checks the four sets of state hashes match.

To try it: start the app, press **Lab** on the title screen, pick **A fuel heats
water**.

## Vehicles (done)

- **Vehicles screen** (toolbar → Vehicles), drawn in the HUD line style from the reference board:
  - **Satellite:** panels, battery, loads, radiator and surface finish, flown for 1–20 orbits at any height
    and beta angle. A chart shows battery charge and temperature with the Earth's shadow shaded, the
    −20 °C and 50 °C limits, what went wrong first, and the radiator that would hold it near 20 °C.
  - **Docking:** three starts. Thrusters on keys or buttons, or the V-bar autopilot. Side view of the
    approach corridor and the chaser's path; closing speed and drift against the soft-capture limits.
  - **Aircraft:** light trainer or airliner, from the runway or cruising. Attitude with pitch ladder,
    speed and height tapes, angle of attack against the stall, and the four forces. Autopilot holds a
    height and speed.
  - **Rover:** Earth, Moon or Mars; rock, regolith or sand; any hill; motor torque and centre-of-mass
    height to change. The hill in profile, the slope against where it tips and where grip goes.
- **Subassemblies:** in the builder, pick a row and save it and every row below as a named group;
  insert a group into any craft. Stored as `subassemblies/<name>.json` in the craft folder.
- **Stress and heat overlay:** in flight, *Stress* colours each part by the share of its strength in
  use (the break check's sum) and *Heat* by the skin temperature the air flow drives it to (Sutton–Graves
  at the nose, falling down the body), against 500 K. Derived from the flight, so replays don't change.
- Tests: hangar tests (docking autopilot docks softly, aircraft holds cruise, rover climbs a Moon hill,
  a tall rover tips on 40°), overlay test on the orbiter's ascent, group save/list/delete, and four
  new screenshot tests.

## Worlds and laws (done)

- **Worlds screen** (toolbar → Worlds):
  - **Solar System:** the eight planets on any date from 1800 to 2050, seen from above, from JPL's
    mean orbital elements (Standish, table 1). Spread-out or true distances, *Run time* to watch them
    move. Each planet's distance from the Sun and from Earth (with light time), year, day, gravity,
    escape speed, size, temperature, moons, and a Hohmann transfer from Earth (days and km/s).
    Checked against the Earth's perihelion and aphelion in 2024 and Mars's closest approach in 2003.
  - **Rules workbench:** gravity (0.1–3×), air (0–5×) and wind (±40 m/s). *Compare with real Earth*
    flies the craft in the builder with the to-orbit autopilot under both, up to 10 minutes each, and
    draws your path over the real-Earth ghost, with height, max-q and time for each.
    *Use for my launches* makes them the free-play laws (a mission still brings its own).
  - **Sky:** time of day and season at Sonmiani (25.2° N): the Sun's height, sunrise and sunset, and
    its path across the day. Every launch is lit by it, and the horizon dips as the rocket climbs, so a
    dawn launch climbs into sunlight.
- **Wind** is part of the flight physics: steady wind from the west or east, growing to 2.5× near 11 km
  and fading above 30 km, added to the gusts. With no wind the arithmetic is unchanged, so every
  existing replay still matches.
- **Night** in the renderer: below the horizon the dusk sky fades to the night sky by −12°, and the
  light becomes dim, blue moonlight.
- Not done: wind and the time of day are free-play settings, not saved in mission or run files yet.

## Goals and game

New crate `crates/game` (deterministic, no floats in judging) and the **Game** screen (toolbar → Game).

- **Idea bank:** 18 ready challenges across forces, design, orbits, worlds and energy, from a 10 km hop to escape speed. Filter by topic; pick one to load it into the editor.
- **Goal editor:** every slot of a mission (title, brief, goal and its numbers, how it's judged, gravity, air, mass limit, budget, autopilot). Play it straight away, or keep it under a name in "My challenges" (saved in the library's `challenges` folder).
- **Career:** start an agency with 600 000 credits. Each launch costs what the rocket's parts cost; a contract pays its reward and reputation when the goal is met (judged by the same tracker as class missions). Reputation opens Stretch then Expert contracts; three are on offer at a time. Below 50 000 credits a career can't launch. Saved in `game/career.json`.
- **Codex and badges:** 19 pages and 17 badges, opened by doing things: launches, max-q, space, orbit, staging, break-ups, night launches, lab reactions and propellants, satellites, docking, aircraft, rovers, the Solar System, rule comparisons, contracts, programs and your own challenges. A note appears in the app when something opens. Saved in `game/profile.json`.
- **Block programs:** a list of blocks (throttle, point, turn while climbing, fire next stage, wait, wait until a reading is above or below a value, end). Launch, then run it: it flies the rocket in place of the player with warp held at 1×. The example program is a two-stage gravity turn.

Checks: `cargo test -p sandbox-game` (career money and levels, codex unlocks, block runner), `play` tests in the desktop crate (editor round trip, every idea makes a valid mission, unlock notes, career view), and four visual tests (`game-*.png`).

Not yet: block programs aren't saved to files (the editor keeps one program per session), and career contracts all use the compact Earth.
