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
