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

## Classroom

The **Lessons** screen (toolbar → Lessons) and the teacher's class controls.

- **Lesson library:** 26 lessons in four groups: Classes 6–8, 9–10, 11–12 and Made in Pakistan (`crates/class/src/library.rs`). Each opens something the sandbox really simulates: a judged rocket mission, a lab experiment, a Vehicles or Worlds screen. Each has a task, what to hand in, three hints shown one at a time, a printable worksheet (saved as a page in the library's `worksheets` folder), and teacher notes and answers shown only when a teacher is connected.
- **Made in Pakistan:** Rehbar-I (two-stage to 130 km, flown by hand, launched from Sonmiani), Badr-1, PakSat-MM1, PRSS-1, ICUBE-Q, a mountain pressure lab, flood watch and solar for a clinic. Each mission card lists its sources and says it is a teaching story based on reported facts. The calendar features a lesson for a week from 12 April, 7 June, 16 July, 20 July and 4 October.
- **Project bank:** 14 term-long projects, each with a notebook (ask, predict, test, chart, defend, review) saved on the computer and exportable as a page to print.
- **Lab report export:** from the last flight: graphs of height and speed, a table every 10 s (height, speed, thrust, mass, air push) and the student's conclusion, on one page.
- **Class gallery:** students share the design in the builder with their own class through the school server and can open a classmate's in the builder. The teacher can hide anything; up to 500 designs a class.
- **Classroom controls:** per class on the school server, set in the teacher panel (Classes → Controls): lock the laws to Earth's in free play, switch break-ups off in free play (missions always keep them), hide the Lab, Vehicles, Worlds or Game screens, switch the gallery off, and limit the parts free play may use. Students get them when they refresh their missions.

Checks: library tests (every flight lesson is a valid mission, unique ids, calendar weeks), server test `controls_and_the_class_gallery` (only the teacher sets controls, unknown screens refused, share, hide, gallery off), app tests (worksheet, flight report, answers hidden from students, calendar dates) and four visual tests (`lessons-*.png`).

Not in the sandbox yet, so not in the library: balloon rockets, nose cones, parachutes, fins, water rockets and spring legs from the 6–10 investigation tables (they need parts the kit doesn't have), and a capture burn at the Moon (ICUBE-Q uses the Solar System screen instead). Chat doesn't exist, so there is nothing to lock.
