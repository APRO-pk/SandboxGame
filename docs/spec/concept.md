# Sandbox concept: a physics and chemistry creation game

Dec 19, 2026 · @laiba

## The idea

Build a creation game where students make anything the laws of physics and chemistry allow, then set their own goals or take a teacher’s. It combines Minecraft’s freedom to build and share, Kerbal Space Program’s honest physics, and Noita’s materials that react, with a classroom layer on top.

Seven pillars hold the design together.

| Pillar | What it means in play |
| --- | --- |
| 1. Real parts, real materials | Every object has mass, material, temperature and strength. A steel tank and a composite tank behave differently. |
| 2. Honest laws | The simulation follows real equations. A depth dial shows forces to a Class 7 student and the maths to a Class 12 student. |
| 3. Few systems, endless combinations | A small set of systems that all talk to each other beats a long list of separate features. |
| 4. Any goal | The player, the teacher, the world or the community can set a goal, and any working solution counts. |
| 5. Failure is data | Every run is recorded, graphed and replayable, so a crash is a result to read. |
| 6. Make, share, remix | Designs, missions and materials can be shared, copied and improved. |
| 7. It looks like a game | Strong visuals, sound and humour, not a worksheet. |

The closest products each cover part of this. [Juno: New Origins](https://store.steampowered.com/app/870200/Juno_New_Origins/) lets players build rockets, planes, cars and planets, with a tech tree, contracts and a visual programming language. [KerbalEdu](https://shacknews.com/article/87549/kerbal-space-program-gets-educational-with-kerbaledu) gave teachers a mission editor and flight recorder. Minecraft Education’s [chemistry update](https://ukstories.microsoft.com/?p=59634) builds the 118 elements from protons, neutrons and electrons.

As far as this research found, none joins real propellant and reaction chemistry to vehicle performance, a classroom layer, and the Pakistani and Cambridge syllabuses. That joined whole is the opening, and Juno shows that rockets, planes and cars in one sandbox is already proven, so it cannot be the differentiator alone.

## The possibility map: how the sandbox never runs out

A sandbox does not become endless by writing endless content, because a small team can only write so many missions. It becomes endless the way chess and Minecraft do: a few rules that combine. Every scenario in this game is built from six slots, and each slot can be filled in many ways without touching the others. A teacher who swaps one slot gets a new lesson. A student who swaps three gets a new game.

*Diagram: Swap one slot and the same mission becomes a new one (six slots · one starting mission with three swaps in each)*

The picture shows one starting mission with three swaps offered in each slot. The table says what each slot holds.

| Slot | What goes in it | Some of the choices |
| --- | --- | --- |
| 1. Build | What the player makes | Rocket, spaceplane, lander, rover, glider, satellite, boat, lab rig |
| 2. Place | Where it happens | Any world in the world catalog, a launch site, a lab bench, or a planet the student made |
| 3. Laws | Which rules apply | Real physics for that world, or the dials in the rules workbench: gravity, air, friction |
| 4. Goal | What counts as success | Reach, return, carry, survive, discover, build, race, rescue, combine, or a goal the student writes |
| 5. Judge | How success is checked | Pass or fail, a score, a budget or time limit, a peer vote, a teacher rubric |
| 6. Share | What leaves the game | A replay, a mission card, a lab notebook, a mission pack for another class, a contest entry |

**Counting the combinations.** Take a modest first release: 12 kinds of vehicle, 15 places, 6 law presets, 9 goal templates with 5 settings each, 5 ways of judging and 4 ways of sharing. That is 12 x 15 x 6 x 45 x 5 x 4, which is 972,000 combinations on paper. Most will be dull and some will be impossible, and that does not matter, because players choose. What matters is the second number: adding one new world adds 64,800 combinations (12 x 6 x 45 x 5 x 4) without anyone writing a mission. These counts are illustrative. They show how fast choices multiply, not a promise of nearly a million good lessons.

**Four rules that keep it endless.**

1. **Every slot is data.** A mission is a small file that names one choice per slot, so a teacher or student can edit it without code. The mission pack format in the technical specs works this way.
2. **Slots do not know about each other.** The goal “reach a stable orbit” is written in terms of each world’s own numbers, such as its radius and the height of its air, so it already works on a world nobody has built yet.
3. **Anything players make can become a choice in a slot.** A custom planet becomes a Place. A student’s rocket becomes a Build for someone else’s rescue mission. A student-written goal becomes a Goal. The library grows with its players.
4. **Combinations that cannot work are explained, not hidden.** If a glider is placed on a world with no air, the game says that wings need air and offers the nearest choice that works.

**What a swap teaches.** Each swap below changes one slot of the starting mission and raises a new question.

| Swap | The new question | What the student finds out |
| --- | --- | --- |
| Place: the Moon to Mars | Can air help with the landing? | Thin air slows a lander a little but not enough to skip the engine, and gravity differs, so the fuel needed changes |
| Place: a planet the student made | What kind of world is easiest to leave? | Planet size and mass set gravity and escape speed together |
| Laws: half gravity | How much lighter can the rocket be? | Thrust compared with weight decides whether a rocket leaves the ground |
| Laws: thick air | Can a rocket still get out, and can a wing carry more? | Drag and lift both grow with air density |
| Goal: land and return | What must the second half carry? | Whatever lands must also lift off again, so the design needs a fuel budget for both halves |
| Goal: land within 50 m | How exact can a burn be? | Small errors in speed and angle become large errors on the ground |
| Judge: fewest parts | What can be left out? | Engineers trade performance against weight and cost |
| Judge: a peer vote | Can I explain it to someone else? | A good design also needs a clear explanation |
| Share: a class contest | Whose design wins, and why? | Designs compared under the same rules |

**Roller and daily seed.** A roll button picks one choice per slot for the student’s class band and difficulty, so there is always another scenario. The roll is a short code, and because the simulation is deterministic, two students who type the same code get the same scenario. A daily seed gives a whole school one shared scenario each day, with a small leaderboard that compares scores inside the school unless the school chooses to open it up. Both are version 2 proposals.

**Endless does not mean all at once.** The first playable ships a short list in each slot: perhaps three vehicles, two worlds, one set of laws, four goal templates, two ways of judging and one way of sharing. The six-slot structure is what lets the list grow cheaply, because each release can widen the slot that adds the most new combinations for the least work. A new world is cheap. A new engine family is expensive. New players see three choices per slot with the rest behind an advanced drawer, so freedom does not turn into a wall of options.

## Core loop

The player imagines something, builds it, tests it, reads what happened, and improves it. The same loop runs at four speeds, so a 30-second tweak, a 40-minute lesson and a term-long project all feel like one game.

| Loop | Length | What the player does |
| --- | --- | --- |
| Tweak | 30 seconds | Change one part, material or number, press play, watch the result |
| Build and fly | 10 minutes | Design a craft or experiment, run it, read the graphs, fix the failure |
| Mission | One lesson | Take a goal, reach it any way they like, then explain the choices |
| Project | A term | Grow a portfolio: a rocket family, a satellite, a fuel they invented, a world |

The player always has the same eight verbs, in every module:

- **Build:** place parts, shape them, set their material.
- **Mix:** combine substances and watch the reaction, heat and products.
- **Run:** start, pause, slow down and speed up time, step frame by frame.
- **Measure:** attach sensors and open graphs for any quantity.
- **Edit the world:** change gravity, air, temperature or a planet’s makeup.
- **Automate:** program a flight computer or a lab with blocks.
- **Set goals:** write a mission, a challenge or a scoring rule.
- **Share:** publish a design, a replay or a mission for others to copy.

The first minute decides whether a student stays. Players say that [KSP’s Sandbox mode overwhelms new players with parts](https://steamcommunity.com/app/220200/discussions/0/1489987634021484473), so the sandbox should open on a working rocket that launches in under 60 seconds, then let the student open any part and change it. Failure should be cheap and informative, never a dead end.

## Scenarios: how the sandbox is used

A sandbox is judged by the situations it survives. Each scenario below is a test the design has to pass. They cover the students, the teacher, the school and the home, and they are all proposals to try in the Bahria pilot.

| # | Scenario | Who | What happens | What the game must do |
| --- | --- | --- | --- | --- |
| 1 | First lesson | Class 9 student, 40 minutes | The teacher assigns “reach a stable orbit”. The student starts from a template rocket, fails on the first launch and reads the force arrows | Launch within two minutes of opening. Show why a failure happened, in plain words and in graphs |
| 2 | The student who ignores the mission | Class 9 student | After reaching orbit, the student decides to land a rover on the Moon and sets that as a new goal in the goal editor | Accept any measurable goal, track it, and let the student share it with the class |
| 3 | A tight mission from the teacher | Teacher and a class of 35 | The teacher sets a payload, a propellant budget and a target orbit. Each student solves it in a different way | Mark every run by replay, with no hand checking. Show the teacher a table of results and the range of designs |
| 4 | From the chemistry bench to the engine | Class 10 student | The student reacts baking soda with vinegar, then tests methane burning in oxygen, and sees the exhaust gases and the energy released. The result feeds a methane engine in the rocket builder | One substance database serves both the lab and the engine. Results carry over without retyping |
| 5 | Propellant trade study | Class 11 student | The student compares kerosene, methane and hydrogen with oxygen across one, two and three stages, and exports graphs for a report | Show specific impulse, density, tank size and mass side by side. Export graphs and tables as images and CSV |
| 6 | The club for younger students | Class 5 to 8 students after school | Students build a parachute and a water rocket, drop and launch them, and compare in a class gallery | A mode with no equations on screen, large controls and one clear goal per session |
| 7 | The school contest | One school, 200 students | Everyone flies the same mission. A leaderboard ranks efficiency, and the best designs are replayed on the projector | Verified replays so scores cannot be faked. A moderator view. A fair-play check on shared designs |
| 8 | Mission control | Three students on one crew | One builds, one flies and one reads telemetry and plans the burns, with a signal delay on a far target | Roles with different screens. A shared simulation that every machine agrees on |
| 9 | A rescue scenario invented by a student | Class 10 student | The student builds a scenario with a stranded satellite and a time limit, saves it and shares it. Classmates try it | Scenario editor, a simple trigger and goal system, and one-click sharing inside the class |
| 10 | Home with a weak computer | Student at home, patchy internet | The student downloads a mission pack at school onto a USB stick, plays offline and submits by file or QR code the next day | Full offline play, small files, signed packs and submissions that need no live connection |

**Three more situations to design for.**

- A teacher with five minutes of preparation picks a ready lesson from the library, and the class starts after two clicks.
- A power cut or a crashed machine in the lab. The game saves every few seconds and the student returns to the exact moment.
- A Class 12 student revising for an exam rebuilds a worked example from the curriculum, such as a staging calculation, and checks the answer against the simulation.

**A 40-minute lesson, minute by minute.** This is the shape the first playable should make easy.

1. Minutes 0 to 5. The teacher shows the goal on the projector: reach a 300 km circular orbit with a given payload. Students log in from a class link.
2. Minutes 5 to 15. Each student opens the template rocket and changes it. The game shows mass, thrust and a live estimate of the velocity change next to the build.
3. Minutes 15 to 30. Students launch, fail, read the graphs, change one thing and launch again. The replay keeps every attempt.
4. Minutes 30 to 38. Students who reached orbit answer two questions in the game: how much velocity change did the rocket need, and which choice mattered most.
5. Minutes 38 to 40. The student submits the best run. The teacher sees results as they arrive.

## Creation tools

Players should be able to build any machine, structure or lab from parametric parts, and every part should be editable down to its material and its internals. The builder is the heart of the product, so it gets the most design time.

| Domain | What students can make | Notes |
| --- | --- | --- |
| Rockets and spacecraft | Staged launchers, capsules, landers, probes, space planes, stations | Hero module; fuel tanks, nozzles and fairings are resizable |
| Satellites | Payloads, solar panels, antennas, radiators, reaction wheels, thrusters | Power, heat and pointing become design constraints |
| Engines | Rocket, jet, propeller, electric, ion; design combustion pressure, nozzle shape, cycle | Propellant chemistry sets the result, so changing the fuel changes the engine |
| Aircraft | Wings, control surfaces, helicopters, gliders, drones | Lift and drag update as the craft changes |
| Ground and water vehicles | Cars, rovers, boats, submarines | Friction, motors, batteries, buoyancy |
| Structures | Bridges, towers, launch pads, habitats | Load, stress and failure points shown on the part |
| Labs and plants | Reactors, pipes, pumps, heat exchangers, electrolysers, distillation columns, test stands | A student can make their own fuel, then fly it |
| Circuits and logic | Batteries, motors, sensors, flight computers | Block-based programming, text scripting as the next step |
| Worlds | Planets, moons, terrain, atmospheres, whole star systems | Tools in the worlds section |

Builder features that make building feel good rather than tedious:

- **Snap, symmetry and mirroring** that work on the first try, so building never feels like fighting the controls.
- **Subassemblies:** save a working stage or engine and drop it into any design.
- **Parametric parts:** resize a tank or a wing and mass, cost and strength update at once.
- **Material picker:** aluminium, steel, titanium, carbon composite, ceramic tile, each with real density, strength and melting point.
- **Test bench:** fire an engine, load a beam or heat a tile in isolation before it goes on a vehicle.
- **Blueprint view:** see mass, centre of mass, centre of lift and thrust-to-weight before launch.
- **Undo, versions and branching:** every design keeps its history, so a student can return to the version that worked.
- **Remix:** open any shared design, see how it works and change it.

## Parts and modules: the catalog

Every part is a bundle of numbers the student can read and change. The list follows the rocket parts in the three curriculum files, then extends to satellites, aircraft and ground vehicles so that one builder serves the whole sandbox. Part counts here are the plan for version 1, and the first playable ships a smaller set.

**What every part carries.**

- Mass, volume and the material it is made of
- Strength limits: maximum load, maximum temperature and fatigue after repeated stress
- Drag shape, which matters in air only
- Connection points, with a limit on the load each one carries
- Optional cost, switched on for career and budget missions
- A short description, the real-world part it stands for, and a link to its codex page

**Materials the picker offers.** Densities are approximate: aluminium alloy about 2,700 kg/m³, steel about 7,850, titanium about 4,500 and carbon composite about 1,600. The set also includes ceramic tile and an ablative layer for heat shields. A student who swaps aluminium for composite sees mass fall, strength change and cost rise, which is a trade-off with numbers.

**Rocket and spacecraft parts**

| Category | Parts | What the student sets | What it teaches |
| --- | --- | --- | --- |
| Aerodynamic | Nose cones (cone, ogive, blunt), fairings, fins, grid fins | Shape, length, area, sweep | Drag, stability, centre of mass against centre of pressure |
| Structure | Body tubes, adapters, interstage rings, trusses | Diameter, length, wall thickness, material | Stress, strain, mass fraction |
| Tanks | Single-fluid tanks, two-fluid tanks, pressure vessels, cryogenic tanks with insulation | Volume, pressure, insulation, fluid | Density of propellants, boil-off, pressure |
| Engines | Cold gas, solid, liquid, monopropellant, ion (see next table) | Chamber pressure, mixture ratio, nozzle shape, throttle range | Thrust, specific impulse, combustion |
| Staging | Decouplers, separation motors, fairing separators | Separation force, timing | Momentum conservation, mass ratio |
| Control | Thrust vector control, reaction wheels, RCS thrusters, gyroscopes | Torque, response time, gas supply | Torque, angular momentum |
| Recovery | Parachutes, drogue chutes, airbrakes, landing legs, crushable structures | Canopy area, deployment height, spring stiffness | Terminal velocity, Hooke’s law |
| Thermal | Heat shields, radiators, insulation, heaters | Material, thickness, area | Heat transfer, kinetic energy turned to heat |
| Power | Batteries, solar panels, fuel cells, radioisotope generators | Capacity, area, efficiency | Circuits, electrochemistry, radioactive decay |
| Communications | Antennas, transmitters, relays | Gain, power, frequency | Signal delay, Doppler shift |
| Payload and science | Camera, spectrometer, magnetometer, thermometer, sample container, small satellites | Mass, power draw, data rate | Measurement, uncertainty, mission design |
| Crew | Capsule, life support, seats | Crew size, supplies | Mass budget and safety margin, shown in a classroom-friendly form |

**Engine families and their typical performance.** The specific impulse ranges below are approximate values taken from the curriculum files, and the game should compute the real figure from the chosen propellant and conditions.

| Engine type | Approximate I\_sp (s) | Typical role in the game | Teaching point |
| --- | --- | --- | --- |
| Cold gas thruster | 60 to 80 | Small attitude control, Class 8 to 10 first experiments | Gas pressure, momentum, why low I\_sp limits range |
| Solid motor | 200 to 270 | Boosters, model rockets | High thrust, no throttle, burn time and impulse |
| Monopropellant | 200 to 230 | Satellite manoeuvring | Catalyst decomposition |
| Kerosene and oxygen | 280 to 350 | First stages | Dense propellant, compact tanks |
| Methane and oxygen | 330 to 380 | First and second stages | Cleaner burning, easier cooling |
| Hydrogen and oxygen | 360 to 450 | Upper stages | Highest chemical I\_sp, very large tanks |
| Ion thruster | 1,500 to 5,000 and above | Long missions with a tiny thrust | High I\_sp against very low thrust, long burn times |

**Aircraft and ground vehicle modules**

| Category | Parts | What it teaches |
| --- | --- | --- |
| Wings and control surfaces | Wings with an adjustable aerofoil, flaps, ailerons, elevators, rudders | Lift, angle of attack, stall |
| Aircraft propulsion | Propeller with a motor, jet engine, ramjet, electric motor with battery | Thrust against speed, energy per kilometre |
| Landing gear | Wheels, skids, floats | Friction, load, Hooke’s law |
| Ground vehicles | Wheels, tracks, electric motors, engines, suspension springs and dampers, gearboxes | Torque, gear ratio, friction, oscillation |
| Boats and floats (later) | Hulls, propellers, buoyancy tanks | Density, buoyancy |

**Rules for building.**

1. A part is placed with snapping, and every placement shows its effect on mass, centre of mass and the load on its neighbours.
2. A build is always valid to launch. The game warns about problems, for example “this joint will break at 4 g”, and never blocks the launch.
3. Symmetry tools copy a part around an axis in one click.
4. A student can save any group of parts as a subassembly and reuse or share it.
5. A curated starter kit of about a dozen parts is shown first, and the full catalog opens as the student unlocks or chooses it.

## Physics and chemistry systems

Simulate each system with an honest model at the right fidelity, let the systems feed each other, and say plainly where the model is an approximation. Chemistry that sets rocket performance is the feature no competitor joins up.

| System | What is simulated | Curriculum it serves |
| --- | --- | --- |
| Structures | Mass, joints, stress, buckling, failure and debris | Forces, materials |
| Aerodynamics | Lift, drag, stability, supersonic drag rise, re-entry heating | Fluids, forces |
| Propulsion | Thrust, mass flow, specific impulse, nozzle expansion, staging | Momentum, F = ma, rocket equation |
| Orbits | Gravity, orbital speed, transfers, rendezvous, time warp | Gravitation, circular motion, energy |
| Thermal | Conduction, radiation, heat shields, cooling, phase change | Heat, thermochemistry |
| Chemistry | Balanced reactions, combustion products, equilibrium, reaction rates, mixtures | Equations, thermochemistry, rates |
| Fluids and materials | Liquids, gases and powders in a 2D grid bench; pressure, flow, diffusion | States of matter, gas laws |
| Electricity | Circuits, batteries, solar power, motors | Electricity, energy |

How the hard parts could work:

- **Orbits.** Kerbal Space Program uses the [patched conic approximation](https://en.wikipedia.org/wiki/Patched_conic_approximation), which treats each body in turn as the only source of gravity inside its sphere of influence. It is cheap and stable, and it does not model Lagrange points. A free-body mode could run a full n-body simulation, as [Universe Sandbox](https://store.epicgames.com/en-us/p/universe-sandbox) does, so students can see where the shortcut breaks.
- **Rocket chemistry.** NASA’s [CEA program](https://www.nasa.gov/glenn/research/chemical-equilibrium-with-applications) predicts propellant performance from chemical equilibrium, and the open-source [Cantera library](https://kyleniemeyer.github.io/rocket-propulsion/thermochemistry/cea_cantera.html) has been [compared favourably against it](https://nmt.edu/academics/mecheng/faculty/mhargather/docs/Youngblood2015.pdf). A practical plan is to precompute performance tables for each propellant pair, mixture ratio and chamber pressure offline, then look them up in play. Licences need checking, since the Combustion Toolbox is [GPLv3](https://arxiv.org/html/2409.15086v1).
- **Materials that react.** [Noita](https://www.noitagame.com) makes every pixel a simulated material with its own physics and simplified chemistry, and players of Oxygen Not Included work out for themselves [how gases rise and sink](https://forums.kleientertainment.com/forums/topic/74114-gases-and-behavior/) by watching them. A grid bench in the same spirit would let a student mix, heat and burn substances on a lab table and watch the products form.
- **Depth dial.** The engine stays the same and the interface changes. Explorer shows arrows and plain words, Standard shows numbers and units, and Advanced shows equations, constants and data export.

Two rules keep it honest and useful in a classroom:

1. **Reality check button.** Any model with a known shortcut shows a flag, and a toggle compares it with a better model.
2. **Instruments everywhere.** [KerbalEdu](https://shacknews.com/article/87549/kerbal-space-program-gets-educational-with-kerbaledu) added force arrows, a flight recorder with graphs and a real-time function display. Every system here should expose its numbers the same way, with CSV export for lab reports.

## Chemistry lab: substances, reactions, instruments and rules

The lab is a bench inside the sandbox, and it shares one substance database with the engine builder. A student who defines a fuel at the bench can burn it in an engine on the pad the same afternoon.

**Three levels of reaction engine.** The same lab shows more depth as the class band rises.

| Level | Classes | What it simulates | Examples |
| --- | --- | --- | --- |
| 1. Observe | 6 to 8 | Known reactions with visible results: gas, heat, colour change, precipitate, state change | Vinegar and baking soda, burning, mixing, dissolving |
| 2. Calculate | 9 to 10 | Balanced equations, moles, limiting reagent, yield, heat released, gas volume | Combustion of methane, ethanol and kerosene, electrolysis of water, aluminium burning |
| 3. Model | 11 to 12 | Equilibrium, reaction rate, temperature and pressure effects, thermochemistry, electrochemical cells | Propellant reactions at chamber pressure, Le Chatelier shifts, cell voltage |

**The substance database.**

- Every element, with real atomic data, from the first release
- A few hundred common compounds in version 1, each with formula, molar mass, state, density, melting and boiling points and enthalpy of formation
- A propellant shelf with the fuels and oxidisers from the curriculum files: methane, hydrogen, kerosene, ethanol, aluminium, hydrazine, xenon and oxygen
- A substance editor for senior students, who enter a formula and an enthalpy of formation and see the performance of their own propellant
- Data labelled by source and by level of simplification, so a student can tell a measured value from a classroom approximation

**Instruments on the bench.**

| Instrument | What it measures or does | Used for |
| --- | --- | --- |
| Balance | Mass to a chosen precision | Mole calculations, yield |
| Thermometer and calorimeter | Temperature and heat released | Energy per gram of fuel, using Q = mcΔT |
| Gas syringe and inverted cylinder | Gas volume | Baking soda and vinegar, electrolysis |
| Burette and indicator | Volume added until a colour change | Acid and base titration |
| pH meter | Acidity | Acids, bases and salts |
| Voltmeter and electrodes | Cell voltage and current | Electrolysis and cells |
| Heater, burner and ice bath | Temperature control | Rates of reaction, state changes |
| Spectrometer | Light absorbed or emitted | Atomic spectra, Class 12 |
| Stopwatch and data logger | Time series | Reaction rates and graphs |

**Experiments taken from the curriculum files.**

1. Baking soda and vinegar: change the mass of soda and measure the gas volume
2. Electrolysis of water: change the current or time and check the two-to-one ratio of hydrogen to oxygen
3. Combustion of different fuels: heat a known mass of water and compare the temperature rise
4. Complete and incomplete burning of methane, shown by the products
5. Rate of reaction against temperature and concentration
6. Chemical equilibrium shifting with pressure and temperature
7. Propellant selection: compare the performance and tank volume of three propellant pairs

**From the bench to the engine.** The engine builder reads the same reaction data. For a chosen fuel, oxidiser and mixture ratio, the game looks up a precomputed table of exhaust speed and temperature, built offline with a chemical equilibrium program such as NASA CEA or Cantera (see the Physics and chemistry section). The table is what runs in the classroom, so the lab and the engine can never disagree.

**Rules for the lab.**

- Everything is virtual, and no step needs real chemicals.
- The lab stays at school level. It does not show routes for making dangerous real substances, and a reaction that is hazardous in real life appears as a simplified game effect with a hazard note.
- Every result shows its balanced equation and the working, so the student can check the game against paper.
- A wrong equation is accepted and run, and the lab shows what really happens. Mistakes teach more when the student sees the result.
- Results export to a lab report page with the data table, graph and a space for the student’s conclusion.

## Domain packs: more than rockets

A domain pack is a bundle of parts, worlds, instruments, missions and a short curriculum map that points the sandbox at one subject. The simulation core stays the same. A school can switch packs on for a term, a club can run one all year, and a modder can publish a new one (see Modding and scripting). The test for any pack is the same: its ideas must come from physics or chemistry that a student can test inside the game.

| Pack | What it adds | An example goal | Release |
| --- | --- | --- | --- |
| Rockets and orbits | Engines, stages, tanks, orbits, transfers | Reach a stable orbit with the fewest parts | First playable |
| Aircraft and flight | Wings, propellers, jets, control surfaces, runways | Fly across a valley on one battery | Version 1 |
| Ground and water vehicles | Wheels, tracks, hulls, propellers, submarines, ballast | Float the most cargo with a fixed amount of material | Version 1 |
| Energy and power | Solar panels, batteries, fuel cells, simple turbines, heat engines | Keep a base running through the two week lunar night | Version 1 |
| Chemistry lab | The bench, substances, reactions and instruments (see the lab section) | Make a propellant and measure how it burns | Version 1 |
| Robotics and control | Sensors, flight computers, autopilots, simple scripts and blocks | Land a craft with a script and no human input | Version 1 |
| Structures and materials | Beams, trusses, bridges, domes, pressure tanks, a stress view | Build the lightest bridge that carries a set load | Version 2 |
| Observatory and astronomy | Telescopes, cameras, star charts, light curves | Find a hidden planet from the dip in a star’s light | Version 2 |
| Weather and atmosphere | Pressure, temperature, humidity, wind, balloons, kites | Send a weather balloon up and read where it bursts | Version 2 |
| Life support and habitats | Oxygen, carbon dioxide, water and heat loops, pressure shells | Keep a crew alive for 30 days on a Mars base | Version 2 |
| Mining and materials | Ore, refining, smelting, splitting water into fuel | Make fuel from ice on the Moon | Version 2 |
| Radio and signals | Antennas, link planning, signal delay, relay satellites | Keep contact with a rover that drives behind a hill | Version 2 |
| Everyday physics and sport | Spin, swing, bounce and projectiles: cricket, football, kites | Find out why a cricket ball can curve sideways in the air | Version 2 |
| Light and radiation lab | Spectra, optics, the half-life of simple decay | Name the gas in a star from its colour pattern | Dream list |

**Pack rules.**

1. **Each pack lists the curriculum topics it covers,** so a teacher can switch on only what the class is studying.
2. **Packs share parts.** A battery from the Energy pack works in a rover from the Ground pack. Mixing packs is normal play, not a special mode.
3. **A pack never needs its own simulation core.** If an idea needs one, it waits for a later release or becomes a mod. This keeps the project small enough to build.
4. **Packs work offline.** A school downloads a pack once and keeps it, like a textbook.
5. **Every pack states its download size,** so schools with weak connections can choose.

**Pack combinations worth showing off.**

- Energy and Ground: a solar rover race where the angle of the sun matters.
- Aircraft and Weather: how a balloon and a kite use the same air in different ways.
- Life support and Mining: a Moon base that has to make its own air and fuel.
- Observatory and Robotics: a telescope that points itself.
- Everyday physics and Aircraft: a swing lab that shows why a spinning ball curves.
- Chemistry and Rockets: the bench-to-engine path described in the lab section.

## Change the laws: the rules workbench

The deepest freedom in a sandbox is changing the rules, not only the parts. A student who asks what happens if gravity doubles is already thinking like a physicist, because the question is about cause and effect. The rules workbench is a panel of dials for the physical settings of a world. The one firm rule is that nothing is hidden: every change is recorded and shown, so a changed world is never mistaken for a real one.

| Dial | What it changes | Proposed range | A question it opens |
| --- | --- | --- | --- |
| Surface gravity | The pull on everything, and the speed needed to leave | 0 to 5 times the world’s real value | Why does the same rocket leap off the Moon and barely lift on a heavy world? |
| Air density | Drag, lift, parachutes, engine performance | 0 to 5 times real | Can a wing fly in air a tenth as thick? |
| Air makeup | The share of oxygen and the weight of the gas | A few presets | Will a flame burn in this air? |
| Friction | Wheels, brakes, sliding parts | 0 to 3 times real | What would driving on a frictionless world feel like? |
| Temperature | Ambient heat, tank boil-off, battery performance | Presets from cold to hot | Why do some propellants boil away on a hot launch pad? |
| Planet size and density | Gravity and escape speed together | Sliders with live numbers | How large can a world get before a rocket cannot leave it? |
| Star brightness | Solar power and surface temperature | 0.1 to 10 times real | How far from a star can a solar probe still work? |
| Signal speed | The delay of radio signals | Real, or slowed so delays become visible | What does a delay of minutes do to someone driving a rover? |
| Material strength and weight | How strong and heavy parts are | Real, or imaginary materials such as a feather-light steel | What would you build if steel weighed as little as foam? |
| Reaction energy | How much heat a reaction gives | Locked to real values, with an imaginary chemistry lab for play | Why do real fuels differ so much from one another? |

**Rules for changing the laws.**

1. **Real by default.** A new game starts with real values for the chosen world. A changed dial puts a visible laws-changed badge on the screen.
2. **Every change is saved with the replay,** so a replay always runs under the same laws and a result can always be checked.
3. **The teacher decides.** A mission can lock the laws (the usual case for marked work), allow chosen dials, or allow all of them. Locked dials appear greyed out with the real values showing.
4. **Compare with one click.** A compare button runs the same craft under real laws and changed laws and shows the two flights side by side as ghosts. This is the main teaching tool, because the student sees the effect of one change and nothing else.
5. **Dials are numbers with units,** never hidden multipliers. A student can read exactly what changed, for example gravity 3.7 m/s² instead of 9.8 m/s².
6. **Imaginary things are labelled imaginary.** Parts made of invented materials carry a different colour and a tag, so nobody mistakes them for real ones. Chemistry stays real everywhere except in the imaginary chemistry lab, so a student never learns a false reaction by accident.

**Alternate worlds as presets.** A preset sets several dials at once so a student can start playing at once.

- Heavy world: gravity several times Earth’s, so every design is harder.
- Feather world: low gravity and thin air, where a rocket needs little thrust.
- Thick soup: dense air where wings work well and rockets struggle.
- Slippery world: no friction, so nothing stops once it moves.
- Dim star: little sunlight, so solar power is scarce.

**Predict first.** When a student changes a dial, the notebook asks what they expect to happen, then runs the test and shows the result beside the guess. The habit of predicting and then checking is the lesson. The dial is only the excuse.

**Release plan.** First playable: gravity and air density only. Version 1: the full workbench with the compare button. Version 2: signal speed and star brightness. Dream list: the imaginary chemistry lab.

## Worlds and universe

The world is a sandbox too. Students should be able to fly in a ready-made solar system, then open the planet editor and change what it is made of, how heavy it is and what air it has.

| World layer | What the player can do |
| --- | --- |
| Ready-made systems | The real Solar System at true scale, plus a small friendly system for beginners where a first orbit takes minutes, not hours |
| Planet editor | Set radius, mass, rotation, atmosphere mix and pressure, surface material, temperature and moons |
| Material planets | Build a planet from layers such as iron, rock, water and gas, as [Universe Sandbox](https://store.epicgames.com/en-us/p/universe-sandbox) lets players do with hydrogen, iron, rock and water |
| What-if switches | Halve gravity, remove the atmosphere, move Earth to Mars’s orbit and watch the consequences |
| Terrain and bases | Landing sites, ground you can dig, launch pads you design, resources you can mine |
| Random systems | Seeded procedural star systems for endless exploration and fair challenges |
| Real places | Pakistan-linked sites, such as a coastal launch range, as a local hook and clearly labelled as fiction where invented |

Two design decisions are worth making early.

1. **Scale.** KSP uses a compact fictional system so orbits are quick to reach, and the community later built [exact-size real-world Solar System mods](<https://en.wikipedia.com/wiki/Squad_(company)>). The sandbox should ship both a compact system for learning and a true-scale system for realism, with the same rules in each.
2. **Rails and physics.** Distant objects follow orbit equations cheaply, and nearby objects get full physics. KSP’s own bug tracker records an [issue with how orbits are recalculated at sphere-of-influence changes](https://bugs.kerbalspaceprogram.com/issues/1043), so every handover, between bodies and between rails and full physics, needs tests from day one.

The planet editor is also a strong teaching tool. A student who moves a planet and sees the climate, tides and orbit change has run an experiment no school lab could.

## World catalog: bodies, environments and real data

Every world in the sandbox is a short list of real numbers, so a student can compare it with a textbook. The values below come from [NASA’s planetary fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/index.html), which gives mean surface gravity and escape speed for each body.

| Body | Surface gravity (m/s²) | Escape speed (km/s) | Air | Good for |
| --- | --- | --- | --- | --- |
| Earth | 9.8 | 11.2 | Nitrogen and oxygen | Launch, ascent, re-entry, ordinary orbits |
| Moon | 1.6 | 2.4 | None | First landing, low-gravity building, rovers |
| Mars | 3.7 | 5.0 | Thin carbon dioxide | Parachute and rocket landing, long missions |
| Venus | 8.9 | 10.4 | Very dense carbon dioxide | Descent probes, heat and pressure limits |
| Mercury | 3.7 | 4.3 | Almost none | Heat, close-to-the-Sun missions |
| Jupiter | 23.1 | 59.5 | Hydrogen and helium, no surface | Gravity assists, probes, radiation (later) |
| Saturn | 9.0 | 35.5 | Hydrogen and helium, no surface | Ring and moon missions (later) |

Uranus and Neptune follow in the full Solar System release. Moons such as Titan and Europa, and dwarf planets such as Ceres, arrive as part of the true-scale system, and each needs its own data checked against the same fact sheet before release.

**Reference orbits every student should be able to find.** These are standard values and the game should show each one with its working.

| Orbit | Altitude | Speed | Period |
| --- | --- | --- | --- |
| Low Earth orbit | 300 km | about 7.7 km/s | about 90 minutes |
| Geostationary orbit | 35,786 km | about 3.1 km/s | one sidereal day, 23 h 56 min |
| Moon | about 384,000 km away on average | about 1 km/s | about 27.3 days |

**Environments inside a body.**

- **Atmosphere layers.** Density, pressure and temperature fall with height, so drag and engine performance change as the rocket climbs. The Earth model is the first and the most detailed.
- **Weather.** Wind and air density vary by day, and a teacher can fix them for a fair test.
- **Terrain.** Plains, hills, craters and slopes, so landing legs and wheels matter.
- **Day and night.** Power from solar panels and heating follow the Sun, and a student sees why a lander freezes in the night.
- **Launch sites.** A choice of sites on a map. Latitude changes the free speed from the Earth’s rotation, and the game shows the number.

**The planet editor.** A student who wants a different world sets these values and sees the derived ones:

| Set by the player | Worked out by the game |
| --- | --- |
| Radius and mass | Surface gravity, escape speed, circular orbit speed at any height |
| Atmosphere composition, surface pressure and scale height | Air density with height, drag, parachute behaviour, whether a rocket can breathe |
| Temperature and tilt | Seasons, day length, heating and freezing |
| Rotation period | Day length, geostationary height |
| Water and ice content | Oceans, ice caps, and whether a boat or a rover can use them |

**Other objects.** Asteroids and comets for sample missions, space stations that can dock, relay satellites, and ground stations whose position sets signal delay and coverage. A free-body mode with several attracting bodies, where Lagrange points appear, belongs to the dream list because the main orbit model uses rails.

## Scale ladder: from a molecule to a solar system

Endless feels like endless zoom. The design treats scale as a ladder with eight rungs, and each rung has its own simulation tier, so the game never tries to simulate everything at once. The player climbs by zooming, and some goals need two or three rungs together, such as shaping a nozzle (small) for a rocket (medium) that reaches the Moon (large).

| Rung | Size | What the player does | How it is simulated | Release |
| --- | --- | --- | --- | --- |
| 1. Molecules and reactions | Billionths of a metre, drawn as simple particles and bars | Mix substances, watch energy bars rise and fall, see products form | Chemistry tables | Version 1 |
| 2. Flame and material | Millimetres to centimetres | Burn a propellant sample, watch a flame front cross a grid, see how a wall heats up | Material grid | Version 1 |
| 3. Parts and engines | Centimetres to metres | Shape a nozzle, fill a tank, test a motor on a stand | Full physics | First playable |
| 4. Vessels | Metres to tens of metres | Build, fly, dock, land | Full physics | First playable |
| 5. Sites and airspace | Kilometres | Launch pads, runways, terrain, weather | Full physics with terrain | Version 1 |
| 6. Planets and moons | Thousands of kilometres (Earth’s mean radius is 6,371 km) | Orbit, land, climb through air | Rails far away, full physics near the player | First playable |
| 7. Star systems | Millions to billions of kilometres (Earth to the Sun is about 149.6 million km) | Plan transfers, time launch windows, visit moons and asteroids | Rails | Version 1, editable systems in Version 2 |
| 8. Galaxies | Light years | Fly a sky map, watch stars move over time | Visual only, no flight physics | Dream list |

The Earth radius and the Earth to Sun distance come from NASA’s [Earth fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html) and [Sun fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html). Dividing that distance by the speed of light, about 299,792 km per second, shows that sunlight takes about 8.3 minutes to reach Earth, a number worth putting on the rung 7 screen.

**How the zoom works.** The camera zooms smoothly, but the simulation tier changes at the rung boundaries, and a small label in the corner names the tier in use: rails, full physics or material grid. Students learn why a flame can be watched up close while a planet is moved on rails.

**Goals that cross rungs.**

- Burn a propellant sample on the bench, then fly it in a rocket and compare the predicted and the flown specific impulse.
- Design one nozzle for two heights: the same engine at sea level and in a vacuum.
- Drop the same lander through three different atmospheres and compare how much the air helps.
- Square-cube lab: scale a vessel to twice its length and watch its area grow four times and its volume and mass grow eight times, which is why a small model does not behave like the full-size craft.
- Powers of ten tour: a ruler that rides with the camera and shows the size on every rung, from a spark to a star system.

**Rules for the ladder.**

1. **Say what is real and what is drawn bigger.** A planet shown at true size makes the screen look empty, so a toggle switches between true scale and readable scale, and the label always says which is on.
2. **Time warp has limits on each rung.** Fast warp is allowed only where the simulation tier supports it, as set in the technical specs.
3. **A teacher can switch rungs off.** A class studying forces can hide the chemistry rungs so the lesson stays focused.
4. **Small things become parts of big things.** A nozzle, a fuel mix or a heat shield made on a lower rung is a part on the next rung up.

## Goals without limits

The answer to endless goals is a goal editor that anyone can use, with the game itself as the judge. A goal is a rule about measured quantities in the simulation, so any quantity the sandbox can measure can become a target, and any solution that meets it counts.

Game designers call this the [player defined goals pattern](https://www.math.vu.nl/~eliens/demo/@slide-playerdefinedgoals-pattern.html): players set requirements and rewards through explicit rules that the game then monitors like any other goal. In a sandbox the goals are up to the player, and even [early Minecraft](https://gamedeveloper.com/design/letting-the-player-craft-their-own-experience) pushed players to invent routines and short-term objectives of their own.

**Who can set a goal**

| Source | Example | How it works |
| --- | --- | --- |
| The player | “Put a 20 kg satellite in a polar orbit using the cheapest fuel I can mix” | Goal editor, saved in the player’s profile |
| The teacher | “Reach 100 km with a payload of 5 kg and explain your thrust-to-weight ratio” | Mission builder with curriculum tags, a time window and a rubric |
| The world | A reactor overheats, a probe loses power, a storm closes the launch window | Events that a player can switch on or write |
| The community | A weekly challenge, a design contest, a speedrun | Shared goals with leaderboards that can be filtered by class |
| The game | Procedural contracts of rising difficulty, as in [Juno’s contracts](https://store.steampowered.com/app/870200/Juno_New_Origins/) | Generator that picks a target, a budget and a twist |

**The goal editor.** A goal is built from small blocks, with no code needed:

- **Measure:** altitude, speed, orbit shape, temperature, pressure, mass, cost, power, g-force, yield, purity, pH.
- **Compare:** above, below, between, equal within a tolerance, held for a set time.
- **Combine:** all of these, any of these, in this order, before this time.
- **Constrain:** a part list, a budget, a mass limit, a banned material, a time limit.
- **Reward and judge:** points, badges, unlocks, and a rubric that mixes the result with efficiency, safety and a written or spoken explanation.

**Judging.** Because the simulation is deterministic, a replay can be re-run on a server and checked, which gives fair auto-marking and stops cheating. The score should reward outcomes and not methods. The Factorio team’s own [campaign review](https://forums.factorio.com/viewtopic.php?p=473291) notes that a scenario approach constrains player style, so missions should say what to achieve and what limits apply, never which parts to use.

**Goal ladders for different players**

1. **Free play:** no goal at all, with an optional “what can I try next” prompt that suggests one.
2. **Challenge cards:** short, self-contained goals that anyone can pick up.
3. **Missions:** teacher-set goals with a rubric and a deadline.
4. **Campaigns:** chains of linked missions, where one result unlocks the next.
5. **Projects:** open goals that run for weeks, such as designing a fuel, building a rocket and launching it.
6. **Meta goals:** collect all the elements, reach every planet, break a record, teach a classmate a design.

## Goal idea bank

This bank is where a student or a teacher starts when the blank page feels too big. Each goal is something the game can measure, so each can be built in the goal editor and checked by replay. The list is a starting set of more than fifty, and the community adds the rest.

**Reach somewhere**

- Cross 100 km altitude with the smallest rocket you can build
- Reach a stable orbit and hold it for ten orbits
- Put a satellite in a circular orbit within one percent of a target height
- Place a relay satellite in a geostationary slot
- Orbit the Moon and send back a photograph
- Land on the Moon and return a sample to Earth
- Fly past Venus and measure its atmosphere
- Land on Mars using its thin air, a parachute and engines together

**Do it with less**

- Reach orbit at the lowest cost
- Build the lightest rocket that reaches a 300 km orbit
- Carry the most payload for a fixed budget
- Use the fewest parts that still reach orbit
- Get the highest payload fraction
- Recover the first stage and fly it again
- Plan the Moon trip with the least fuel burned
- Reach orbit using only cold gas thrusters (a very small orbit, in a low-gravity world)

**Hard engineering**

- Survive re-entry without a parachute
- Land within 100 m of a marked target
- Land on a slope without tipping over
- Carry a fragile payload and keep the acceleration under a set limit
- Fly through a storm with strong wind
- Build the tallest tower that stays standing
- Fly a plane through a course of rings
- Build the fastest car on a flat 1 km track
- Lift a heavy payload with a spaceplane

**Find things out**

- Measure how air density changes with height and plot it
- Map the surface temperature of the Moon across a day and a night
- Find the mass of an unknown planet from the orbit of a probe
- Collect samples from three different terrains
- Identify an unknown gas from its spectrum
- Detect whether a planet has a magnetic field

**Chemistry goals**

- Find the mixture with the highest specific impulse from a given shelf of propellants
- Burn a fuel completely so that no carbon monoxide forms
- Find which of ten fuels releases the most energy per gram
- Produce a set volume of hydrogen by electrolysis within a time limit
- Neutralise an acidic lake before the timer ends, using the least reagent
- Design a propellant that beats a given density and specific impulse together

**Make and tell**

- Build a vehicle in the shape of a favourite animal that still flies
- Design a rocket with your school’s name and launch it
- Build a moon base with power, water and a greenhouse
- Record a launch from a camera drone and cut it into a short clip
- Create a museum of your own designs for the class to visit

**Do it together**

- Dock two vessels built by two different students
- Build a relay network that covers the whole far side of the Moon
- Rescue a stranded crew within 24 simulated hours
- Assemble a space station in teams of four
- Hand a payload from one rocket to another in orbit

**Change the rules**

- No staging allowed
- Only the parts in the starter kit
- One engine, no more
- Fly with no map and no navigation aids
- Beat your own best run by five percent
- Recreate a historic style of mission using only simple early-era parts

**Goal templates for the editor.** To start a new goal, a player picks a template and fills in the numbers. The templates are reach, return, carry, survive, discover, build, race, rescue and combine, where combine joins two goals with “and” or “then”. Each template already knows how to measure itself, so a player’s invented goal works the first time it is tried.

## Game layer

The game sits on top of the sandbox and never blocks it. Every game feature is a way to find something to do, and any student can drop back to free play at any moment.

**Four ways to play the same world**

KSP offers [Sandbox](https://wiki.kerbalspaceprogram.com/wiki/Sandbox), [Science](https://wiki.kerbalspaceprogram.com/wiki/Science_mode) and Career modes, and the ladder is worth copying with a classroom mode added.

| Mode | Parts and cost | What drives play | Best for |
| --- | --- | --- | --- |
| Sandbox | Everything unlocked, no cost | The player’s own goals | Experts, demos, free play |
| Discovery | Parts unlock by running experiments and recording data | Finding out how things work | New players, Classes 6 to 8 |
| Career | A budget, contracts and a reputation to protect | Running an aerospace company or agency | Longer projects, Classes 9 to 12 |
| Classroom | The teacher chooses parts, worlds and rules | Teacher missions with a rubric | Lessons and assessment |

Players on Steam forums note that Sandbox [overwhelms newcomers with parts](https://steamcommunity.com/app/220200/discussions/0/1489987634021484473), so Discovery should be the default for a first-time student, with Sandbox one tap away.

**Systems that give the game its pull**

- **Discovery tree.** The tech tree is a knowledge tree. A student unlocks a better nozzle by test-firing three engines and plotting the data, not by reading a text box.
- **Contracts.** Hand-made and generated jobs with a payload, an orbit, a budget and a twist, as in [Juno’s career mode](https://store.steampowered.com/app/870200/Juno_New_Origins/), which pairs contracts and milestones with a tech tree.
- **Codex.** A personal book of every element, compound, engine, planet and failure the student has met, filled in by play, and a natural place for curriculum badges.
- **Survival bases.** An optional mode with a crew, air, water, power and food. Electrolysis, combustion and fuel production become real needs, so chemistry has a purpose.
- **Economy.** Money is a design tool that makes players choose between options. It is earned only in play and resets per class. There are no ads, no loot boxes and no real-money purchases anywhere in a school product.
- **Failure museum.** Every crash is saved as a ghost replay with its graphs, and students can annotate the cause. It turns an explosion into evidence.
- **Competition.** Weekly challenges, design duels and class leaderboards, with names hidden by default and ranks for efficiency and elegance as well as speed.
- **Collaboration.** Crews of three or four with roles such as designer, propulsion lead and flight director, which also makes group work easy to mark.

**A design rule worth holding.** Hints should be nudges and never walls. A student who works out for themselves that hydrogen rises has learned more than one who read it in a pop-up, so the game should show the evidence and let the student draw the conclusion.

## Learning layer

The sandbox is the lab, and the learning layer is what turns play into marks, evidence and confidence for a teacher. It has to work for a teacher who has 40 minutes and 35 students on mixed hardware.

**What the research supports**

- A meta-analysis of 86 studies found a [medium to large effect of digital game-based STEM learning](https://link.springer.com/doi/10.1186/s40594-023-00424-9) over conventional teaching (g = 0.624), and a small to medium extra gain when game design elements were added to a base game (g = 0.301).
- A newer review of 44 studies found [inquiry-based models among the best performers](https://link.springer.com/article/10.1007/s44217-025-00756-4) and shorter interventions giving smaller effects, which argues for a term-long project and not a one-off demo.
- Researchers who studied students in Algodoo, a 2D physics sandbox, report that [self-directed exploration in a less constrained tool has unique benefits](https://iopscience.iop.org/article/10.1088/1361-6552/ab83e7/meta) for physics learning. Algodoo’s maker says [more than 700 papers](https://www.algoryx.se/?p=354) have been published about it.

These are averages across many different games, so none of them proves this product will work. The pilot at Bahria should measure it directly.

**Teacher tools**

| Tool | What it does |
| --- | --- |
| Mission builder | Turns the goal editor into assignments with a deadline, attempts, rubric and curriculum tags |
| Class dashboard | Live view of who is building, running, stuck or finished, with a one-click jump into any student’s design |
| Analyzer and replay | Step through any run with graphs and force arrows. KerbalEdu’s analyzer was built so teachers could [give exact tips to individual students](https://pcgamer.com/kerbal-space-programs-school-friendly-version-officially-launches-december-18) |
| Classroom controls | Lock parts, worlds and chat, or switch hazards on and off, as [Minecraft Education’s Classroom Mode](https://new.minecraft.net/en-us/blog/code-builder--command-blocks--and-more-come-to-education-edition) does with chat, weather and mobs |
| Lesson library | Ready missions grouped by class band and chapter, with teacher notes, answer keys and printable worksheets |
| Gradebook export | CSV of scores, rubric marks and time on task for the school’s own records |

**Student tools**

- **Predict, run, compare.** Before each run the student writes or selects a prediction, and the result is shown beside it.
- **Lab notebook.** Screenshots, graphs and a short note saved into a portfolio, as Minecraft Education’s [camera and Book and Quill](https://apps.microsoft.com/detail/9nblggh4r2r6) let students document builds.
- **Explain it.** After a mission the student answers one reasoning prompt in text or by voice, which the teacher can mark.
- **Unit checks.** The game flags a mass entered in grams where kilograms are expected, which is a common exam mistake.
- **Glossary and read-aloud** in English and Urdu, in the spirit of the [Immersive Reader](https://apps.microsoft.com/detail/9nblggh4r2r6) in Minecraft Education.

**Assessment.** Replay-verified results give fair auto-marking for the outcome, and a rubric covers reasoning, method and safety. A portfolio of three or four projects per term gives a better record of understanding than one test score.

**Curriculum map.** Every mission, part and codex entry carries tags for class band and chapter, drawn from the three curriculum files already supplied for Classes 6 to 8, 9 to 10 and 11 to 12 (FBISE, PCTB and Cambridge). Teachers should be able to filter by tag, and exam boards should never be named as endorsing the product without approval.

**Access and safety.** Urdu and English interface with right-to-left support, colour-blind safe palettes, keyboard control, and offline play on a school lab with no internet. No open chat between students, a roster with the least personal data possible, and teacher moderation of anything shared outside the class.

## Mission library by class band

The first library has one mission for each investigation in the three curriculum files, so a teacher can assign the investigation the syllabus already asks for and mark it by replay. The names below follow those investigation tables. Each mission is an editable file, so a teacher can change its numbers or copy it into a new one.

**What a mission card holds.**

1. A title, a one-line goal and the class band
2. The world and the starting site
3. The parts and propellants allowed, and any budget or mass limit
4. The measure that decides success, with a tolerance
5. Hints, shown in three steps from a nudge to a worked example
6. What the student hands in: the best run, a graph, and a short written answer
7. The curriculum link, shown to the teacher only

**Classes 6 to 8: see it and test it**

| Mission | In the game | Marked by |
| --- | --- | --- |
| Balloon rocket on a string | Launch a balloon along a line and change the balloon size | Distance travelled, and a fair test with repeats |
| Nose-cone shapes | Drop a body with three nose shapes in air | Fall time for each shape |
| Parachute drop | Change the canopy area of a falling payload | Fall time, and a line graph |
| Fins and stability | Change the number and size of fins on a rocket | Straightness of the flight path |
| Vinegar and baking soda gas | Change the amount of baking soda in the lab | Gas volume or balloon size |
| Water-bottle rocket | Change the water volume in a pressure rocket | Height or distance, and a graph |
| Weight on different planets | Weigh the same object on several worlds | Weight in newtons, using the ratios |
| What makes a rocket move? | Free play with a small rocket and no goal | A short note on what the student noticed |

**Classes 9 to 10: predict it and explain it**

| Mission | In the game | Marked by |
| --- | --- | --- |
| Water-bottle rocket | Change water volume, record height | Graph with a best-fit line and an error estimate |
| Parachute | Change canopy area, find terminal speed | Gradient and repeat readings |
| Thrust and acceleration | Change the net force on a rocket | A graph of acceleration against force that fits F = ma |
| Energy of a falling mass | Change the drop height of a mass | Impact speed against height, and efficiency |
| Spring landing leg | Change the load on a spring leg | Load and extension graph, and the spring constant |
| Stability | Move a mass along the rocket | Whether the flight stays stable, and why |
| Gas volume | Change the mass of baking soda | Volume of carbon dioxide and the yield |
| Electrolysis of water | Change the current or the time | Volumes of hydrogen and oxygen in a two to one ratio |
| Combustion | Change the fuel and heat a known mass of water | Temperature rise and energy per gram |

**Classes 11 to 12: design it and justify it**

| Mission | In the game | Marked by |
| --- | --- | --- |
| Staging study | Change the number of stages and the mass ratio | Total velocity change from the rocket equation, compared with the sim |
| Propellant selection | Pick fuel, specific impulse and density | A trade-off table with working |
| Ascent losses | Change the ascent profile | Gravity and drag losses read from a graph |
| Orbit design | Change the altitude of a satellite | Orbit speed and period, and a plot of T² against r³ |
| Geostationary slot | Place a satellite so that it stays over one point | Orbital period and coverage |
| Escape mission | Choose a body and a launch energy | Escape speed and potential energy |
| Electric against chemical propulsion | Compare an ion thruster with a chemical engine | Velocity change, thrust and time of flight |
| Heat shield | Change entry speed and material | Peak temperature and thermal margin |
| Mission design report | A whole mission from the pad to the target | A report with calculations, uncertainty and a justification of every choice |

**A possible order for Class 9.** The list is a suggestion for teachers to change, and it loosely follows the order of topics in the Class 9 plan of the curriculum file.

- Term 1: parachute, water-bottle rocket, thrust and acceleration, stability. These use forces and motion.
- Term 2: energy of a falling mass, spring landing leg, gas volume, combustion. These use work, energy, pressure and the first chemistry.
- Term 3: orbit speed and period, a first full mission from the pad to a stable orbit, and a class contest.

**A student’s year in the game.** A student who starts in Class 6 meets the same sandbox four times with more tools each time. Class 6 to 8 is a playful first look. Class 9 and 10 add numbers and the lab. Class 11 and 12 add design reports and the substance editor. Saved designs and the codex follow the student from one year to the next, so earlier work becomes something to improve.

## Project bank: term-long challenges

The missions in the mission library take a lesson or two. A project is longer: a term, a club season or a science fair entry. Each one below can be done in the sandbox and written up in the notebook. They are listed once for all classes, because a strong Class 7 student and a Class 11 student can pick the same question and answer it at different depth. The last column says where the depth is usually right.

| Project | The question | What the student hands in | Usual band |
| --- | --- | --- | --- |
| Parachute lab | How does canopy size change landing speed? | A graph of speed against canopy area | Classes 6 to 8 |
| Bottle rocket, virtual first | How much water, and which angle, gives the highest flight? | The best settings, then a real launch in the schoolyard to compare | Classes 6 to 8 |
| Myth buster | Do heavy things fall faster, in air and in a vacuum? | A notebook entry with two replays | Classes 6 to 8 |
| The boat that carries most | Which hull shape carries the most cargo from a fixed amount of material? | A table of hulls and the winning design | Classes 6 to 8 |
| Design a planet | Which world is easiest to leave, and which is hardest? | A planet card with numbers and a launch comparison | Classes 6 to 12 |
| The cricket ball lab | How do speed and spin change how far a ball curves? | Graphs and a one page explanation | Classes 6 to 12 |
| Mission control report | What went right and wrong in the class launch? | The flight director’s one page report | Classes 6 to 12 |
| Fix a failed flight | Why did this saved craft fail? | A diagnosis built from the replay data | Classes 6 to 12 |
| Burn rate bench | Does the shape of a solid grain change the thrust curve? | Thrust curves for three shapes | Classes 9 to 10 |
| Reaction speed lab | How do temperature and powder size change how fast a reaction runs? | Two graphs and a short explanation | Classes 9 to 10 |
| Metals and acids | Which metals react with an acid, and how fast? | A reactivity table built from bench runs | Classes 9 to 10 |
| The lightest bridge | What is the lightest bridge that carries a set load? | The design, a failure replay and a mass table | Classes 9 to 10 |
| The cheapest way to orbit | Which engines and stages reach orbit with the fewest parts? | A table of designs tried and the best flight replay | Classes 9 to 12 |
| Escape speed explorer | How does escape speed change with a planet’s size and density? | A graph made from planets the student builds | Classes 9 to 12 |
| Moon base power | How much solar power and battery keeps a base alive through the lunar night? | A power budget sheet and a survival replay | Classes 9 to 12 |
| Wings in thin air | How big must a wing be as the air gets thinner? | A plot of wing area against air density | Classes 9 to 12 |
| Satellite for Pakistan | Which orbit suits a camera satellite, and which suits a communications satellite? | A one page memo comparing a low orbit with a geostationary one | Classes 9 to 12 |
| Rebuild Rehbar-I | Can a two-stage solid rocket reach about 130 km? | A replay and a comparison with the 1962 flight | Classes 9 to 12 |
| Which propellant, and why | Which of three propellant pairs is best for a given engine job? | A trade study of specific impulse, density and handling | Classes 11 to 12 |
| Water from ice | How much energy does it take to turn lunar ice into fuel? | An energy budget for a small fuel plant | Classes 11 to 12 |
| Pick the launch window | When should a probe leave for another planet? | A transfer plan with the launch windows marked | Classes 11 to 12 |
| A lunar orbiter | Can a small satellite enter orbit around the Moon and image the surface? | A mission report with the burn plan | Classes 11 to 12 |
| Relay network | How many relay satellites keep a rover in contact? | A coverage diagram and a replay | Classes 11 to 12 |
| Write a mission for another class | Can a stranger solve the mission you wrote? | A mission pack with three missions and teacher notes | Classes 11 to 12 |

**How a project runs.**

1. **Ask.** Pick a question from the bank or write one. A teacher can approve it in one tap.
2. **Predict.** Write down what you expect to find before running anything.
3. **Test.** Run the experiment in the sandbox. The game keeps every run, so nothing is lost and no result can be quietly dropped.
4. **Chart.** The notebook builds tables and graphs from the replay data, and the student explains them in words.
5. **Defend.** A three minute talk to the class with a replay on screen.
6. **Review.** Two classmates each leave one question and one suggestion.

**Marking a project.** A short rubric covers the question, the method, the evidence and the explanation. The replay supplies checked numbers, so the teacher’s time goes to reading the explanation instead of rechecking arithmetic.

## Made in Pakistan: missions from real events

Local stories give the sandbox a reason to matter in Pakistan, and they cost little to add because the physics is the same as anywhere. Each mission below starts from a real event or a real kind of place, and each links to its source so a teacher can check it. They are teaching stories, not a history course. Every mission has Urdu and English text.

| Mission | The real event or place | What the player does | What it teaches |
| --- | --- | --- | --- |
| Rehbar-I | On 7 June 1962 SUPARCO launched Rehbar-I, a two-stage solid-fuel rocket, from Sonmiani Beach west of Karachi. It reached about 130 km. See [Dawn’s report](https://www.dawn.com/2012/06/08/pakistans-first-rocket-soars-80-miles-high/) and the [Rehbar rocket page](https://en.wikipedia.org/wiki/Rehbar_%28rocket_family%29). | Build a two-stage solid rocket and launch it from a beach range | Staging, solid motors, altitude |
| Badr-1 | Pakistan’s first satellite, built by SUPARCO and launched by China in 1990. See the [Wikipedia article on SUPARCO](https://en.wikipedia.org/wiki/SUPARCO). | Design a small satellite, choose a low orbit and see how orbit height changes how long it stays up | Orbits, air drag at height |
| PakSat-1R and PakSat-MM1 | Communications satellites in geostationary orbit, launched in 2011 and on 30 May 2024. See [Dawn on PakSat-MM1](https://www.dawn.com/news/1834950/suparco-to-launch-paksat-satellite-on-30th) and the [Planning Commission note](https://pc.gov.pk/web/press/get_press/1608). | Place a satellite in geostationary orbit and keep it over one spot | An orbit that takes one day, orbit height |
| Remote sensing satellites | PRSS-1, launched on 9 July 2018, and PRSC-EO1, launched on 17 January 2025, watch Earth from low orbit. See the satellite table on the [Wikipedia article on SUPARCO](https://en.wikipedia.org/wiki/SUPARCO). | Choose a low orbit and work out how often a camera passes over Pakistan | Orbit height, tilt, coverage |
| ICUBE-Q | A lunar CubeSat built by the Institute of Space Technology with SUPARCO and Shanghai Jiao Tong University. It launched on 3 May 2024 with China’s Chang’e 6 and carries two optical cameras. See [Dawn](https://www.dawn.com/news/1830608/pakistans-historic-lunar-mission-to-be-launched-on-friday-aboard-china-lunar-probe) and [nanosats.eu](https://www.nanosats.eu/sat/icube-q), which gives 8 May 2024 as the date it was deployed. | Fly a transfer to the Moon, burn to enter lunar orbit and image the surface | Transfers, capture burns, orbits around the Moon |
| Mountain pressure lab | The northern mountains | Climb from a beach to a high peak and watch air pressure fall and the boiling point of water drop | Pressure, boiling point |
| Flood watch | River floods | Plan a satellite orbit that images a river valley often enough to track rising water | Remote sensing, coverage |
| Solar for a clinic | Rooftop and village solar power | Size panels and batteries to run a clinic through a cloudy week | Power budgets |

**A calendar that fits the school year.** Each date has a challenge that opens in the game for a week.

- 12 April, [International Day of Human Space Flight](https://www.un.org/en/node/52659): bring a capsule down safely.
- 7 June, the Rehbar-I anniversary: the Rebuild Rehbar-I project.
- 16 July, the Badr-1 anniversary: a small satellite that stays up the longest.
- 20 July, International Moon Day (listed on the same [UN page](https://www.un.org/en/node/52659)): a Moon landing.
- 4 to 10 October, [World Space Week](https://www.unoosa.org/oosa/wsw/index.html): a whole school week of launches, with a class contest.

**Review before release.** Before these missions ship, ask SUPARCO and the Institute of Space Technology to check the facts and the wording. A review or endorsement from either would also be a strong signal to schools. Until then, every mission card links to its sources and says that it is a teaching story based on reported facts.

## Multiplayer and community

A classroom is a natural multiplayer setting, and a school network is a poor one. The design should make shared play work on weak connections and make sharing safe for children.

**Ways to play together**

| Mode | What happens | Why it works in school |
| --- | --- | --- |
| Crew build | Three or four students edit one craft, each owning a system such as structure, propulsion or power | Group projects with visible roles |
| Mission control | One student flies, another reads telemetry and plans the burn, with a realistic signal delay at long range | Teaches communication and procedure |
| Launch day | A whole class launches into one shared sky, and satellites from earlier launches stay in orbit | Makes a class feel like one space programme |
| Design duel | Two teams get the same brief and constraints, and a judge compares replays | Easy to run as a lesson plenary |
| Follow me | The teacher flies or builds and students watch from their own camera, then take over the same craft | Replaces a projector demo |

For co-op, the cheapest design is deterministic lockstep. As Glenn Fiedler explains, [bandwidth depends on the size of the inputs and not the number of objects](https://gafferongames.com/post/deterministic_lockstep/), which suits slow school Wi-Fi. The catch is that floating-point differences between machines can break it, which the technology section covers.

**Sharing and remixing**

- **Three circles of sharing:** private, this class or school, and a moderated public library. A design starts private.
- **Remix with credit.** Copying a shared design keeps a visible chain of who built what, so students learn to credit and improve.
- **Small files.** A design, a mission or a replay is a few kilobytes of data, so it can be shared by link, QR code, or USB stick in a lab with no internet.
- **Teacher collections.** Teachers curate sets of designs and missions for a chapter or a term.
- **Jams and challenges.** Time-boxed prompts with showcases. Media Molecule’s Dreams ran [a new creation prompt every two weeks](https://www.gamesradar.com/dreams-creator-early-access), which kept its creators coming back.

**Why community matters.** Content that players make and share keeps a sandbox alive for years. [Steam Workshop](https://steamcommunity.com/app/5582040/workshop/) now serves over 3,000 games and over 50 million items, and [Space Engineers 2 added Workshop support](https://www.pcgamesn.com/space-engineers-2/update-steam-workshop-support) soon after launch because sharing helped the first game thrive. A school product has the same pull, with a smaller and safer circle.

**Safety, which needs more care than any feature above.** Roblox shows both sides of young creators. Researchers describe [playful experimentation and peer connection](https://arxiv.org/pdf/2502.18120v1) among teen developers, and interviews with 20 Roblox creators also found [risks from exploitation, threats and harassment](https://www.usenix.org/system/files/conference/usenixsecurity26/sec26_prepub_song-qiurong.pdf). The school product should therefore ship with:

1. No direct messages between students and no open chat by default.
2. School-managed identities, and no personal data beyond a name and a class.
3. Review of anything before it enters the public library.
4. A report button on every shared item, and a teacher or school administrator who sees the reports.
5. No ads, no real-money trading and no selling of user-made content.

## Roles and crews: who the player can be

In a class of thirty, not everyone wants to build the rocket. Roles let each student matter in a different way, and they open a co-op mode where a whole class runs one mission as a team. A role changes which tools a student sees first, not what they are allowed to do. In free play anyone can open any tool.

| Role | What they do | Tools they see first | A real-world cousin |
| --- | --- | --- | --- |
| Vehicle designer | Builds and tunes the craft | Build tools, the parts catalog | Aerospace design engineer |
| Propulsion engineer | Picks and tests engines and propellants | Engine test stand, chemistry bench | Propulsion engineer |
| Structures engineer | Checks loads and finds what breaks | Stress view, material table | Structures engineer |
| Mission planner | Plans orbits, burns and launch windows | Maneuver planner, orbit map | Flight dynamics engineer |
| Flight director | Runs the countdown and calls go or no go | Launch checklist, mission clock | Flight director |
| Safety officer | Checks where a failure could land and flags unsafe plans | Safety zones on the map, risk list | Range safety officer |
| Chemist | Runs the bench and signs off a propellant | Lab bench, instruments | Chemical engineer |
| Data analyst | Reads telemetry and finds why a flight went wrong | Graphs, replay scrubber | Test engineer or data analyst |
| Science lead | Chooses what to measure and writes the findings | Instrument kit, notebook | Planetary scientist |
| Communications | Keeps contact and plans link times | Antenna and link planner | Communications engineer |
| Reporter | Records the mission, writes the news and cuts the replay video | Camera, notebook, replay editor | Science journalist |
| Mission designer | Writes goals and rules for others | Goal editor, mission pack tools | Game designer or curriculum designer |

**The classroom space agency.** A co-op scenario for a whole class, built on the multiplayer section.

1. **Brief.** The teacher posts a mission with a budget in parts and a deadline of a few lessons, for example to put a probe into orbit around the Moon.
2. **Departments.** Students form departments, usually design, propulsion, mission planning, flight control, science and media.
3. **Deliverables.** Each department owns one piece: the craft file, the engine data sheet, the burn plan, the launch checklist, the instrument plan and the report.
4. **Design review.** A craft file is cleared for launch only when every department has signed it in the game. A department can refuse and must say why.
5. **Launch day.** All roles join one shared session, with a mission control screen on the classroom display.
6. **Debrief.** The class scrubs the replay together, and each department says what it would change.

**Rotating roles.** Roles rotate with each mission, so no student is stuck as the reporter all year and every student meets building, planning and analysis at least once. The rotation is suggested by default and the teacher can override it.

**Fair group marks.** Because every action is logged in the replay, the teacher can see who changed what, which helps with group grading. This view is for the teacher only, in line with the privacy rules in the technical specs.

**Career cards.** Each role has a card with a short, honest description of the job and the kinds of places where it exists: universities with aerospace departments, space agencies such as SUPARCO, institutes such as the Institute of Space Technology, airlines and airports, energy companies, and software and game studios. The cards describe jobs. They do not promise them.

## Modding and scripting

If the game’s own content is data, then endless possibilities come cheaply. A student, a teacher or a studio should be able to add a new part, a new substance, a new planet or a new mission without touching the engine, and a student who wants more should be able to program behaviour.

The pattern is proven. KSP supports [user-made mods](<https://en.wikipedia.com/wiki/Squad_(company)>), including whole alternative planetary systems. Factorio’s [ground-up modding support](https://wiki.factorio.com/About_Factorio) lets people build everything from small tweaks to complete overhauls. A university thesis on the game Blastronaut notes that prior research shows that [letting players contribute content helps a game’s longevity](https://dspace.ut.ee/bitstreams/ff579923-d0bb-482d-9b1a-df868fb88919/download).

**Five layers, from easy to deep**

| Layer | Who it is for | What it can do |
| --- | --- | --- |
| 1. In-game editors | Every student | Edit a part, material, planet or mission through menus, with no files and no code |
| 2. Data packs | Curious students and teachers | Human-readable files that add parts, materials, reactions, fuels, planets and missions, shared as one installable pack |
| 3. Block programming | Classes 6 to 10 | Automate a craft or lab with visual blocks, as [Vizzy](https://store.steampowered.com/sub/274780) does in Juno, or as Minecraft’s Code Builder does with [blocks, JavaScript and Python](https://apps.microsoft.com/detail/9nblggh4r2r6) |
| 4. Text scripting | Classes 9 to 12 | A small Python-like or Lua-like language for flight computers, lab controllers and mission events. Algodoo already offers [a built-in scripting language](https://r5.ieee.org/pikespeak/?p=7149) and Roblox Studio uses [Lua](https://arxiv.org/html/2502.18120v1) |
| 5. Plug-in interface | Teachers’ developers and studios | Signed packages that add whole modules, such as a new engine type or a lab instrument |

**A substance editor deserves special mention.** A student who defines a new propellant by its formula and enthalpy of formation should see the game compute its performance and show how it compares with the fuels in the codex. That one tool connects chemistry, engine design and mission goals, and it is a feature that, as far as this research found, no competitor offers.

**Rules that keep it safe and fair**

- Scripts run in a sandbox with a step and memory budget per tick, no network and no file access.
- Scripts must be deterministic, so replays and marking still work. Random numbers come from a seeded generator provided by the engine.
- Packs carry a version and a list of the parts they need, so a broken pack can be removed without damaging a saved design.
- Packs shared outside a class are reviewed first. Marked and graded missions can use only approved packs, so no one can change the physics to pass.
- A **verified** badge marks packs and missions that have been checked against the curriculum, and a **sandbox only** badge marks everything else.

## Look and feel

The look should make a Class 8 student say “that is cool” in the first ten seconds, and make a Class 12 student trust the numbers. A good rule is that every physical effect on screen is also a measurement. Media Molecule’s Dreams team held that the [tools of creation had to be fun to use](https://gamedeveloper.com/design/how-media-molecule-designed-a-fun-and-robust-toolset-for-i-dreams-i-), and the builder deserves the same care as the flight view.

**Art direction: a playful lab.** Stylised, clean and bright, with strong lighting and bold silhouettes, closer to a polished toy than to photo-realism. It runs on modest hardware and ages well. [Algodoo](https://www.algodoo.com/?p=7) took a similar playful and cartoony approach to physics. All characters, mascots and ship designs should be original, with no copying of existing games.

**Moments that should look and sound great**

| Moment | What the player sees and hears | What it also teaches |
| --- | --- | --- |
| Ignition and liftoff | Plume that changes colour and shape with propellant and pressure, with a deep rumble that rises with thrust | Chemistry sets the flame, and nozzle shape sets the plume |
| Max-Q and staging | Vapour cones, vibration, and a clean separation with sparks and tumble | Dynamic pressure and the stages of the rocket equation |
| Re-entry | A glowing plasma sheath and heat-shield ablation that follow the real heating rate | Energy, speed and thermal protection |
| Orbit insertion | A glowing trajectory line, a calm shift in music, and the planet turning below | Orbital speed and what the burn did |
| Planet reveal | Atmosphere scattering, clouds, oceans, ice, and city lights on the night side | Planet properties and climate |
| Lab reaction | Bubbles, colour change, heat shimmer and a readout of temperature and products | Rates, energy and equations |
| Failure | A short, funny and clear break-up, followed at once by the graph that shows why | Failure as data |

**Interface**

- **Two views, one design:** a blueprint view with clean lines and numbers for building, and a cinematic view for flying.
- **Diegetic instruments:** gauges, a navball and a flight computer screen that the student reads like a pilot, with a plain data panel for the teacher.
- **Depth dial in the interface:** Explorer, Standard and Advanced, switchable at any time.
- **Touch and mouse parity,** since many school devices are tablets or low-spec laptops.

**Sound and music.** Adaptive music that follows the mood of the flight. Sound is off by default in classes, so every important cue also has a visual form.

**Culture and humour.** Original crew and mascot characters with a sense of humour, optional Urdu names and calligraphy themes, and mission backdrops from Pakistan’s mountains, coast and deserts. A joke should never need a cultural reference that excludes anyone.

**Performance and accessibility.** Three graphics tiers from a school-lab laptop to a gaming PC, a reduced-motion switch, colour-blind safe palettes, high-contrast mode, and readable type in English and Urdu.

## Technology

The simulation core decides almost everything: which hardware the game runs on, whether replays can be trusted, and whether chemistry, orbits and structures can share one world. The recommendation is to build that core first as a separate, deterministic library, and to treat the renderer as a replaceable skin.

*Diagram: One deterministic simulation core sits under every other layer (layered architecture · 5 layers on one simulation core)*

A sensible starting point is a core written in Rust and compiled both to native code and to WebAssembly, which fits the Rust skills APRO already uses. The same binary can then run in a browser, in a desktop app and on a server that checks replays. This follows the hybrid design in the market plan: the simulation runs on the student’s device, and the server handles sign-in, assignments and submissions.

**Why determinism comes first.** Replay marking, fair leaderboards, cheap co-op and small shared files all depend on one property: the same inputs always give the same result. Floating-point maths is the risk. Glenn Fiedler [found it possible with care](https://gafferongames.com/post/floating_point_determinism), on the same compiler and the same machine architecture, and a lockstep paper found [basic operations reliable in practice](https://arxiv.org/pdf/1705.09704) apart from inconsistent transcendental functions. A [GDC talk on Warhammer Age of Sigmar: Realms of Ruin](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf) covers shipping cross-platform determinism, and the makers of Osmos describe [how relying on it painted them into a corner](https://www.gamedeveloper.com/programming/osmos-updates-and-floating-point-determinism). A practical plan:

1. One WebAssembly build is the reference everywhere, so every device runs the same instructions.
2. The core carries its own sine, cosine and exponential functions and never calls the platform’s.
3. A fixed time step, [decoupled from the render loop](https://gamedeveloper.com/programming/minimizing-the-pain-of-lockstep-multiplayer), and a seeded random generator kept apart from the rest of the game.
4. A state hash every few seconds of simulated time, as in [this determinism testing guide](https://raw.githubusercontent.com/Suvitruf/box3d-unity/dev/Documentation~/determinism-testing.md), tested across x64, ARM and WebAssembly to catch drift early.
5. Fixed-point maths wherever a value decides a mark.

**Renderer options.** The core is the same under each.

| Option | Strengths | Watch-outs |
| --- | --- | --- |
| Web renderer on WebGPU, such as PlayCanvas, Babylon.js or three.js | Opens from a link on a Chromebook or lab PC. WebGPU [became Baseline across the major browsers in November 2025](https://news.viverse.com/?p=10361), and PlayCanvas has the [most mature WebGPU renderer](https://app.cinevva.com/guides/unity-godot-playcanvas-web) with an empty build of about 1 to 2 MB | A WebGL2 fallback is wise for older school machines |
| Godot | Free and open, 2D and 3D, desktop and mobile from one codebase | Web export [uses WebGL2 only, and C# projects cannot export to the web](https://app.cinevva.com/guides/godot-vs-unity-web-games), so scripts must be GDScript. Empty web build about 9 MB gzipped |
| Unity | Large ecosystem and tooling | Web builds are the largest, about 8 MB or more empty, and WebGPU is still experimental |
| Bevy, in Rust | Same language as the core, and [compiles to WebAssembly with a WebGPU path](https://abratabia.com/webgpu/webgpu-engines.php) | Smaller ecosystem and fewer ready-made UI tools |

The choice should come from a two-week spike on the weakest classroom machine, scoring frame time with a 200-part rocket, download size, load time on school Wi-Fi, right-to-left Urdu text, and touch input.

**Performance on school hardware.** The assumed floor is a lab laptop with 4 GB of RAM and integrated graphics, to be confirmed by measuring the machines at Bahria. Distant objects run on rails and only nearby ones get full physics. The material grid should be split into chunks with activity rectangles so that still regions cost almost nothing, a technique [described for Noita-style engines](https://itch.io/post/4269003), and it needs its own tightly coupled engine because [a per-pixel sand simulation does not suit an entity system](https://benlau6.github.io/notes/noita).

**Platforms and servers.** Browser first, because there is nothing to install and updates are instant. A desktop app, which APRO can build with the Tauri tools it already uses, covers labs with no internet and school servers. Tablets come later. A school can run its own server on the local network or use a cloud server hosted by APRO, and signed mission packs can travel on a USB stick or by QR code, as in the deployment options in the market plan.

## Technical specs

Every number in this section is a proposed target, set so the team has something to test against. Each one is to be confirmed in the two-week spike on the weakest classroom machine and then in the Bahria pilot.

**Performance targets**

| Area | Target | Why |
| --- | --- | --- |
| Frame rate | At least 30 frames per second on the weakest lab machine, 60 on a mid-range laptop | A choppy game feels broken to a student in the first minute |
| First launch | Under two minutes from opening the game to the first lift-off | Students decide in the first minutes whether to stay |
| Load time | Under 15 seconds to the build screen on the weakest machine | Lessons are 40 minutes long |
| Download | Core game under about 30 MB compressed on first visit, with larger content loaded on demand | School networks are slow and shared |
| Parts per vessel | Up to 500, with a warning above 300 on weak machines | Physics cost grows with parts |
| Vessels in full physics | Up to 8 near the player, others on rails | Keeps co-op and stations affordable |
| Time warp | Up to 100,000 times on rails, and limited to 4 times with full physics | Orbits need long jumps and landings need care |
| Memory | Under 1.5 GB in the browser on a 4 GB machine | Leaves room for the operating system and other tabs |
| Autosave | Every 5 seconds, with no visible pause | A crash must never cost more than a few seconds |

**Simulation tiers**

| Tier | What runs here | Method |
| --- | --- | --- |
| Rails | Distant vessels and bodies | Orbit equations, cheap and stable at any time warp |
| Full physics | Vessels near the player, in atmosphere or on the ground | Fixed time step of 1/60 s with a rigid-body solver |
| Chemistry tables | Engines and the lab | Precomputed performance tables, looked up in play |
| Material grid (lab bench, version 1) | Lab bench and small scenes | Grid of cells in chunks, active only where something is changing |

**Files and formats.** All formats are open and versioned, so a teacher or a modder can read them.

| File | Holds | Size goal |
| --- | --- | --- |
| Craft | One vessel as a list of parts, settings and connections, in a text format with a schema version | Under 200 KB for a typical vessel |
| Mission | The goal, the rules, the world, the allowed parts and the marking method | Under 100 KB |
| Replay | Inputs, random seed, game version and content hash, and a state check every few seconds | Under 2 MB for a ten-minute flight |
| Mission pack | A signed bundle of missions, crafts and lesson text for offline use | Under 5 MB for a normal pack |
| Export | Graphs as images, data as CSV, reports as PDF | As needed |

**Hardware and platforms**

| Item | Plan |
| --- | --- |
| Student machine | Assumed floor: a 4 GB laptop with integrated graphics, to be confirmed at Bahria |
| Browser | A recent browser with WebGPU where available, and a fallback path where it is not |
| Desktop app | A Tauri app for labs that prefer an install, with the same game and files |
| Tablet | Later, with a touch-first interface |
| School server | One machine on the school network, with a 4 GB minimum and a simple installer, serving about 60 students at once as a first target |
| APRO cloud | For schools with no server. Traffic is small because the simulation runs on the student’s machine, and a lesson should use well under a megabyte per student |

**Language and access**

- English and Urdu, with right-to-left layout and an Urdu font that suits the script, and an Urdu glossary of every science term
- SI units everywhere, with a switch to show other units for context
- Keyboard-only play for the builder and the flight screen, and remappable keys
- Text that scales, a colour-blind safe palette, captions for every sound, and a reduced-motion setting
- A low-detail mode with simple lighting for weak machines

**Privacy, safety and security**

1. Minimal student data: a name or a school ID, a class and results. Nothing else is collected.
2. In school-server mode the data stays on the school’s machine.
3. No advertising and no third-party trackers.
4. Chat and public sharing are off by default and a teacher turns them on.
5. Mission packs and updates are signed, and the game refuses an unsigned pack.
6. The server re-runs each submitted replay before it counts, so a faked score is caught.
7. A student’s data can be exported or deleted on request. The rules that apply to schools and children are to be checked with a lawyer before launch.

**How the build is tested.**

- Every build runs the replay check across Windows, Mac, Linux and the browsers, and fails if any two disagree.
- Every build runs a speed test on the weakest machine and fails below the frame rate target.
- Content passes a physics review by a teacher before it ships.
- The pilot tracks time to first launch, share of students who reach orbit, and teacher time to set up a mission.

## What other games teach us

Every part of this concept has been tried somewhere. The table lists what each reference does well and what to take from it.

| Game | What it does well | Lesson for this product |
| --- | --- | --- |
| [Kerbal Space Program](https://wiki.kerbalspaceprogram.com/wiki/Category:Game_Modes) | Honest orbital physics, three game modes, a large mod scene | Copy the mode ladder and open modding. KerbalEdu was [almost identical to the standard game, with a few tweaks and special editors for teachers](https://pcgamer.com/kerbaledu-launches-to-bring-kerbal-space-program-to-more-classrooms), so a classroom layer designed in from the start can go further |
| [Kerbal Space Program 2](https://www.pcgamer.com/uk/games/sim/kerbal-space-program-2-developer-intercept-games-may-be-closing-as-part-of-take-twos-big-layoff-plan/) | A bigger vision for the same idea | It reached early access in February 2023 after delays from a planned 2020 release, with bugs, performance problems and missing features. Its studio was closed in 2024, and it later [went two years without an update](https://www.windowscentral.com/gaming/pc-gaming/kerbal-space-program-2-is-the-scam-that-wont-die). Ship a small, fast, polished core, and secure the team before promising breadth |
| [Juno: New Origins](https://store.steampowered.com/app/870200/Juno_New_Origins/) | Rockets, planes, cars and planets in one sandbox, with contracts, a tech tree, visual programming and sharing | Breadth in one sandbox is proven and well liked, so breadth alone is not the edge. Joined chemistry and a classroom layer are |
| [Universe Sandbox](https://store.steampowered.com/app/230290/Universe_Sandbox/) | N-body gravity, planets built from materials, climate and collisions, with sharing through the Workshop | What-if tools are a great teaching hook. Its makers say a universe simulator is never finished, so ship in layers |
| [Noita](https://www.noitagame.com) | Every pixel is a material that reacts | A material grid is a real engine commitment. Scope it as a lab bench first, and not as the whole world |
| [Minecraft Education](https://apps.microsoft.com/detail/9nblggh4r2r6) | In-game coding, tools to document and export creations, and teacher controls, with lessons built with partners such as NASA | Teachers adopt tools that fit a lesson. In [one community feedback post](https://feedback.minecraft.net/hc/en-us/community/posts/10253494006797-Let-s-talk-about-Education-Edition), a user says its chemistry compound list is not enough, which leaves room for deeper chemistry |
| [Oxygen Not Included](https://forums.kleientertainment.com/forums/topic/74114-gases-and-behavior/) | Gases and liquids whose behaviour players work out by watching | Let evidence teach, and keep hints light |
| [Algodoo](https://www.algoryx.se/?p=354) | A playful 2D physics sandbox with a scripting language, and a research literature around it | Simple, playful tools can support self-directed exploration. Plan for research from the pilot onward |
| [Besiege](https://pcgamer.com/uk/besiege-review) and [Trailmakers](https://store.steampowered.com/app/585420/Trailmakers/) | An intuitive, Lego-like block building system, and sandbox maps beside a campaign, with community builds | An approachable build system matters more than part count. Pair free play with a structured mode |
| [Space Engineers](https://www.pcgamesn.com/space-engineers-2/update-steam-workshop-support) | A space engineering sandbox whose first game has the fourth-largest Steam Workshop community | Sharing sustains a sandbox. The sequel added Workshop support in its first big post-launch update |
| [Factorio](https://direct.factorio.com/blog/post/fff-329) | Deep factory systems, and a campaign that its team publicly reassessed | Its team found that forcing players to discover mechanics by blocking them lessened the experience. Missions should set outcomes and never methods |
| [Dreams](https://gamedeveloper.com/design/how-media-molecule-designed-a-fun-and-robust-toolset-for-i-dreams-i-) and [Roblox](https://arxiv.org/html/2502.18120v1) | A creation toolset designed to be fun to use, and teenage creators who make and share games | Make the tools fun, and design safety in from the first day. A study of teen Roblox creators weighs both the value and the risks of their communities |

Three patterns repeat across the table. The games that last all let players share what they make. The games that teach well let students find things out for themselves. And the games that fail tend to promise more than a small team can ship.

## Feature list by release

The concept above is large, and the KSP2 story is a warning about promising all of it at once. The plan is to ship a small, excellent first playable, grow it in layers, and keep the dream list as a direction and never a promise. The contents of each release are proposals to be tested in the Bahria pilot, and none is a commitment yet.

| Release | Goal | Features |
| --- | --- | --- |
| First playable (pilot) | A student builds, launches and reaches orbit in one lesson, and a teacher assigns and marks one mission | Rocket builder with a modest set of parametric parts and a material picker. Atmosphere and drag. Orbits in a compact system with one moon, on rails. Several propellant pairs whose performance comes from precomputed chemistry tables. Graphs, force arrows and replay. Sandbox and Discovery modes. Mission builder with replay-checked marking. Teacher dashboard with a CSV export. English interface with an Urdu glossary. Browser and desktop |
| Version 1 (school release) | A full term of lessons for the core classes | Satellites with power and thermal limits. Aircraft and ground vehicle modules. Chemistry bench on a material grid, with a substance editor. Full goal editor, contracts and career mode. Codex and badges. Block programming. Classroom controls and lesson library tagged to the curriculum files. True-scale Solar System. Class-level sharing. Offline mission packs. Full Urdu interface |
| Version 2 (community and reach) | A product that grows by itself and reaches other class bands | Text scripting. Full planet editor and material planets. Crew multiplayer and mission control. Moderated public library and teacher collections. Survival bases. Club mode for younger students and an exam-linked premium tier for older ones. Tablet. Data-pack and plug-in tools |
| Dream list | Direction, to be earned by evidence | Free n-body mode with Lagrange points. Simplified fluid simulation. Reactors, electrochemistry and industrial plants. Importing real test-stand data to compare with the simulation. A design coach that explains and never just answers. VR. Competitions between schools |

**Tests for the first playable.** These are proposed pilot targets:

1. A Class 9 student with no experience reaches a stable orbit within one lesson.
2. A teacher creates, assigns and reads the results of a mission without help.
3. The game runs smoothly on the weakest machine in the lab.
4. At least a few students invent a goal of their own without being asked.
5. A replay recorded on one machine gives the same result on another.

The last test matters most, because the classroom promises of fair marking, sharing and co-op all rest on it.

## Full feature catalog

This catalog lists the features of the sandbox in four groups, with the release each belongs to. It extends the release table above, which stays the authority. Where a feature below is not named in that table, its release is a proposal for the team to confirm.

**Build and fly**

| Feature | What it does | Release |
| --- | --- | --- |
| Starter kit and template rockets | A dozen parts and a few working designs, so a first launch takes under two minutes | First playable |
| Snapping and symmetry | Parts click into place and copy around an axis in one step | First playable |
| Live mass, centre of mass and centre of pressure | Shows stability before launch | First playable |
| Velocity change budget per stage | Estimates what the rocket can achieve and compares it with the mission | First playable |
| Staging editor | Drag stages into order and see what separates when | First playable |
| Map view | Orbit lines, high and low points, and the target in one view | First playable |
| Burn planner | Place a manoeuvre on the orbit and see the result before burning | First playable |
| Time warp with safety limits | Fast forward in orbit and slow down in atmosphere | First playable |
| Flight recorder and replay | Scrub a flight on a timeline, with graphs and force arrows | First playable |
| Subassemblies | Save any group of parts and reuse or share it | Version 1 |
| Stress and heat overlay | Colour the vessel by load and temperature to show where it will fail | Version 1 |
| Key bindings and action groups | Assign keys to any action | Version 1 |
| Flight hold modes | Hold direction, prograde and retrograde, with limits on wheels and thrusters | Version 1 |
| Block programming | Build a flight computer from visual blocks | Version 1 |
| Aircraft flight | Lift, stall and control surfaces with clear indicators | Version 1 |
| Ground vehicles | Wheels, suspension, gearing and terrain | Version 1 |
| Docking | Rendezvous and dock two vessels, and build stations | Version 1 |
| Crew and simple life support | A mass and supply budget, shown in a classroom-friendly form | Version 2 |
| Text scripting | A small, safe language for flight computers and missions | Version 2 |

**Science and worlds**

| Feature | What it does | Release |
| --- | --- | --- |
| Earth atmosphere model | Density, pressure and temperature with height, for drag and engines | First playable |
| Compact system with one moon | A small, quick system for the first lessons | First playable |
| Engine tables from chemistry | Performance for each propellant pair, mixture and pressure | First playable |
| Graphs for everything | Any quantity can be plotted against time or another quantity | First playable |
| True-scale Solar System | Real distances and sizes, with the planets in the catalog | Version 1 |
| Chemistry bench | Three levels of reaction, from observation to equilibrium | Version 1 |
| Substance editor | Define a new propellant and see its performance | Version 1 |
| Thermal model | Heating from the Sun, from engines and from re-entry, and cooling by radiators | Version 1 |
| Power model | Solar and battery power, with day and night | Version 1 |
| Weather and wind | Adjustable, or fixed by the teacher for a fair test | Version 1 |
| Science instruments | Camera, spectrometer, magnetometer and thermometer, each producing data to analyse | Version 1 |
| Planet editor | Set radius, mass, air and temperature and see the derived numbers | Version 2 |
| Material planets | Planets built from layers of real materials | Version 2 |
| Free n-body mode | Many attracting bodies, with Lagrange points | Dream list |
| Simplified fluid simulation | Flow in pipes and tanks, and around shapes | Dream list |
| Radiation environment | Radiation belts around some planets, as a design limit | Dream list |
| Real test-stand data import | Compare a student’s measured rocket motor data with the simulation | Dream list |
| Rules workbench | Dials for gravity, air, friction and more, saved with every replay | Version 1 |
| Compare ghosts | Run one craft under real and changed laws and show both flights side by side | Version 1 |
| Domain packs | Switchable bundles of parts, worlds and missions for aircraft, energy, structures and more | Version 1 |
| Scale zoom with tier label | Continuous zoom from molecule to star system, with the simulation tier shown | Version 1 |
| Signal delay dial | Slow radio signals so that delays become visible and plannable | Version 2 |
| Imaginary chemistry lab | Edit reaction energies in a clearly labelled play area | Dream list |
| Galaxy sky map | Fly a map of stars and watch them move over time, with no flight physics | Dream list |

**Goals, game and learning**

| Feature | What it does | Release |
| --- | --- | --- |
| Mission builder with replay marking | A teacher builds a mission and the game marks every run | First playable |
| Sandbox and Discovery modes | Free play with all parts, and guided play that unlocks parts as the student learns | First playable |
| Three-step hints | A nudge, a pointer and a worked example, in that order | First playable |
| Goal editor with templates | Anyone can invent a goal and have it measured | Version 1 |
| Goal idea bank | The ready-made list in this document, searchable by theme and class | Version 1 |
| Contracts and career mode | Goals with a budget and rewards that unlock parts | Version 1 |
| Budget mode | Cost per part and per launch as a constraint | Version 1 |
| Codex | An entry for each part, world and substance, filled in as the student meets it | Version 1 |
| Badges and progress | Rewards for skills and for trying new things, with no streak pressure | Version 1 |
| Concept check | Two or three short questions after a mission, tied to what the student just did | Version 1 |
| Lab report export | Data table, graph and conclusion on one page | Version 1 |
| Curriculum tags | Each mission shows the matching topics to the teacher | Version 1 |
| Survival bases | Build and supply a base on another world | Version 2 |
| Weekly challenge | A new shared challenge every week, with the best designs shown | Version 2 |
| Exam-linked tier | Senior missions that follow the Class 11 and 12 syllabus and past paper styles | Version 2 |
| Design coach | An assistant that asks questions about a student’s design and never just gives the answer | Dream list |
| Six-slot mission format | Missions stored as one choice each for build, place, laws, goal, judge and share | First playable |
| Scenario roller | Picks one choice per slot for a random scenario at the student’s level | Version 2 |
| Seed codes | Short codes that reproduce a scenario exactly on any machine | Version 2 |
| Daily school challenge | One shared scenario each day, with scores compared inside the school only | Version 2 |

**Classroom, community and platform**

| Feature | What it does | Release |
| --- | --- | --- |
| Class link and assignment | Share a class link, assign a mission and set a due time | First playable |
| Teacher dashboard | Results per student and per mission, with a CSV export | First playable |
| Accessibility settings | Scalable text, colour-blind palette, captions, reduced motion | First playable |
| Classroom controls | Lock parts, worlds and chat, and switch hazards on or off | Version 1 |
| Class gallery | Students share designs inside their class | Version 1 |
| School server mode | The game runs from one machine on the school network | Version 1 |
| APRO cloud | Hosted service for schools with no server | Version 1 |
| Offline mission packs | Signed files moved by USB or QR code | Version 1 |
| Full Urdu interface | Every screen, hint and glossary term in Urdu | Version 1 |
| Crew multiplayer and mission control | Several students on one mission, with different roles and screens | Version 2 |
| Moderated public library | Designs and missions shared beyond a class, reviewed before they appear | Version 2 |
| Teacher collections | Teachers bundle and rate missions for others | Version 2 |
| Data packs and plug-ins | Community content added without touching the game’s code | Version 2 |
| Tablet support | A touch-first interface | Version 2 |
| Parent summary | A simple progress page for parent-paid clubs | Version 2 |
| Competitions between schools | Verified contests with shared leaderboards | Dream list |
| Virtual reality | A walk-around view of the pad and the lab | Dream list |
| Project bank | Term-long questions with a notebook, a replay and a three minute defence | Version 1 |
| Pakistan mission set | Missions from real events, with linked sources and Urdu text | Version 1 |
| Roles and crews | Twelve roles, each with its own first tools | Version 2 |
| Classroom space agency | Departments, a signed design review and one shared launch | Version 2 |
| Group marks from action logs | A teacher-only view of who changed what in a shared mission | Version 2 |
| Events calendar | Week-long challenges tied to dates in the school year | Version 2 |
| Career cards | A short, honest job description for each role | Version 2 |

## Edge cases: when things go wrong

A classroom is a place where things go wrong all day, so the game’s behaviour in each failure is part of the design. Four rules sit behind every row below: failure is information, the game warns and never blocks, the teacher’s time is protected, and nothing is ever treated as cheating automatically.

| Situation | What the game does | Why |
| --- | --- | --- |
| The rocket cannot lift off | Shows thrust against weight before launch, warns, and still lets the student launch | Seeing it fail teaches more than a locked button |
| The rocket breaks apart | Replays the moment, highlights the failed part and shows the load against its limit | The student learns what failed and why |
| A student is stuck for ten minutes | Offers the next hint and flags the student quietly to the teacher | Help arrives without shame, and the teacher sees who needs it |
| Fuel runs out in orbit | Offers to reload the last save, or accepts the result as the outcome | Both are useful, and the student chooses |
| Two submissions are almost the same | Shows the teacher both side by side, with no accusation | Shared designs are allowed, and the teacher judges |
| A replay does not verify | Marks the run as unverified and shows the reason to the teacher | A mismatch can be a bug, so a person decides |
| The internet drops mid-lesson | Play continues, saves continue, and submissions queue until the link returns | Lessons must not depend on the network |
| The school server is down | Students open an offline pack, and their results sync later | A lesson still happens |
| A crash or a power cut | Restores the last autosave and the replay so far | A crash costs seconds and not a lesson |
| An impossible mission | The mission builder warns when the target needs more velocity change than any allowed build could give, and asks the teacher to test it first | Prevents a class from chasing the impossible |
| A goal the game cannot measure | The editor offers the nearest measurable goal, or lets the teacher mark by hand | Every goal needs a clear finish line |
| A physics glitch gives free speed | A report button, plus a check on energy that flags impossible runs for the teacher | Players find glitches, and the game must notice |
| An old replay on a newer game | Replays carry the game version and a content hash, and the game keeps the older simulation core for them or marks them unverified | Results must not change when the game updates |
| A weak machine slows down | Suggests the low-detail mode and warns when a build is heavy | Keeps the lesson moving |
| Inappropriate names or shared content | Public sharing is off by default, class sharing is filtered, any item can be reported, and a teacher can remove it at once | Protects students and the school |
| A science error in the codex | A report button on every entry, and a reviewed fix that ships with a version note | Teachers must be able to trust the content |
| Many failures in a row | Shows what changed between attempts and keeps a gallery of the most spectacular failures | Keeps trying fun |
| A lesson ends mid-flight | Pause and save, so the student can continue as homework | Lessons end by the bell, and flights do not |
| A missing Urdu string | Shows the English text with a small marker and logs it for the translators | No blank labels |

**Some failures are really design decisions.**

- **Solutions shared too early.** A teacher can lock sharing for one mission until its due time. The default is open sharing, because borrowing and improving designs is how builders learn, and the teacher decides when it should stop.
- **Hints that give the game away.** The third hint is a worked example, and the game records that it was used, so the teacher sees it and the student’s mark can reflect it.
- **Students who finish early.** The next challenge is already visible, with a harder variation of the same goal and a few open-ended invitations from the goal idea bank.

## Risks and open questions

| Risk | Why it matters | What to do |
| --- | --- | --- |
| Scope creep | This concept spans rockets, aircraft, chemistry, planets, creation tools, multiplayer and modding. KSP2 shows how a big vision can outrun a team | Ship the first playable above and nothing more. Add a layer only when the one beneath it works in a real classroom |
| Launch quality | KSP2 launched in early access with bugs and performance problems, and its reception never recovered | Do not release widely until the pilot machines run it smoothly. Treat frame rate on the weakest lab computer as a feature |
| Determinism and floating point | Fair marking, sharing and co-op all need the same input to give the same result on every machine | Build the five-point plan from the Technology section into the first playable. Run replays across Windows, Mac, Linux and browsers on every build |
| School hardware | Lab computers may be old, and the 4 GB laptop floor in this document is an assumption | Test on the actual Bahria machines in the first two weeks. Keep a low-detail mode and a browser build |
| Science accuracy | A teaching tool that is wrong teaches wrong things, and teachers will notice | Label every simplification in the game. Check the chemistry tables against published data, and have a teacher review each lesson |
| Licences of research tools | Some chemistry tools are open source under strong terms. For example the Combustion Toolbox is GPLv3 | Read each licence before using any code. Prefer precomputed data tables, and keep a record of every dependency |
| Child safety in shared content | Public libraries and chat can expose young students to strangers and unsuitable material. Research on young Roblox creators raises safety concerns | Keep sharing class-level by default. Moderate anything public, and keep chat off unless the teacher turns it on |
| Teacher adoption | A game that takes hours to learn will not get used in a 40-minute lesson | Ship ready-made lessons, a short teacher guide and training. Measure how long a new teacher takes to assign a first mission |
| Selling to schools | Procurement, pricing and timing are covered in the market document, and are still unproven | Treat the Bahria pilot as a test of the sales process as much as of the software |
| Rights over student creations | Students will make things worth sharing. Who owns them is a legal question | Get a lawyer to write the terms before any public library opens |
| Too many choices | Six slots and many packs can look like a wall of options to a twelve year old, and to a teacher with 40 minutes | Show three choices per slot and keep the rest in an advanced drawer. Test the first lesson with real teachers before adding packs |
| Accuracy of local missions | The Pakistan missions use real events, and a wrong date or claim would cost trust with schools | Link every fact to its source and ask SUPARCO and the Institute of Space Technology to review before release |

**Open questions for the next conversation.**

1. Which single lesson should the first playable be built around?
2. How much of the chemistry should be in the first release, and how much can wait?
3. Should the first release be browser only, or browser plus a desktop app?
4. What art direction makes the game look as good as intended without needing a large art team?
5. Who on the team owns the physics core, and who owns the content and lessons?
6. What is the right balance between free play and set missions in the first lessons?

## Sources

These are the pages the research drew on, grouped by topic. Store pages and news reports describe each game as it stood when read. Anything in this document with no link beside it is a design proposal by the author and not a sourced fact. Figures such as the 4 GB laptop floor are assumptions to test at Bahria. Mission names, propellant reactions and specific impulse ranges come from the three rocketry curriculum files for Classes 6 to 8, 9 to 10 and 11 to 12.

**Reference games**

- Kerbal Space Program: [game modes](https://wiki.kerbalspaceprogram.com/wiki/Category:Game_Modes), [Sandbox](https://wiki.kerbalspaceprogram.com/wiki/Sandbox), [Science mode](https://wiki.kerbalspaceprogram.com/wiki/Science_mode), [community mods](<https://en.wikipedia.com/wiki/Squad_(company)>), [a player thread on the Sandbox learning curve](https://steamcommunity.com/app/220200/discussions/0/1489987634021484473)
- KerbalEdu: [launch report](https://pcgamer.com/kerbaledu-launches-to-bring-kerbal-space-program-to-more-classrooms), [December launch](https://pcgamer.com/kerbal-space-programs-school-friendly-version-officially-launches-december-18), [feature overview](https://shacknews.com/article/87549/kerbal-space-program-gets-educational-with-kerbaledu)
- Kerbal Space Program 2: [studio closure](https://www.pcgamer.com/uk/games/sim/kerbal-space-program-2-developer-intercept-games-may-be-closing-as-part-of-take-twos-big-layoff-plan/), [two years without an update](https://www.windowscentral.com/gaming/pc-gaming/kerbal-space-program-2-is-the-scam-that-wont-die)
- [Juno: New Origins](https://store.steampowered.com/app/870200/Juno_New_Origins/) on Steam
- Universe Sandbox: [Steam](https://store.steampowered.com/app/230290/Universe_Sandbox/), [Epic Games Store](https://store.epicgames.com/en-us/p/universe-sandbox)
- [Noita](https://www.noitagame.com), the game’s own site
- Minecraft Education: [store page](https://apps.microsoft.com/detail/9nblggh4r2r6), [chemistry update announcement](https://ukstories.microsoft.com/?p=59634), [classroom controls and Code Builder](https://new.minecraft.net/en-us/blog/code-builder--command-blocks--and-more-come-to-education-edition), [a community post on the compound list](https://feedback.minecraft.net/hc/en-us/community/posts/10253494006797-Let-s-talk-about-Education-Edition)
- [Oxygen Not Included, a Klei forum thread on gas behaviour](https://forums.kleientertainment.com/forums/topic/74114-gases-and-behavior/)
- Algodoo: [Algoryx](https://www.algoryx.se/?p=354), [Algodoo site](https://www.algodoo.com/?p=7), [scripting language](https://r5.ieee.org/pikespeak/?p=7149)
- [Besiege review](https://pcgamer.com/uk/besiege-review) and [Trailmakers on Steam](https://store.steampowered.com/app/585420/Trailmakers/)
- Space Engineers: [Workshop support in the sequel](https://www.pcgamesn.com/space-engineers-2/update-steam-workshop-support), [Steam Workshop](https://steamcommunity.com/app/5582040/workshop/)
- Factorio: [Friday Facts 329, campaign reassessment](https://direct.factorio.com/blog/post/fff-329), [about the game and its modding](https://wiki.factorio.com/About_Factorio)
- Dreams: [how the toolset was designed](https://gamedeveloper.com/design/how-media-molecule-designed-a-fun-and-robust-toolset-for-i-dreams-i-), [creation prompts during early access](https://www.gamesradar.com/dreams-creator-early-access)
- Roblox: [teen developer communities](https://arxiv.org/pdf/2502.18120v1), [digital risks for creators](https://www.usenix.org/system/files/conference/usenixsecurity26/sec26_prepub_song-qiurong.pdf)

**Orbits and chemistry**

- [Patched conic approximation](https://en.wikipedia.org/wiki/Patched_conic_approximation) and [KSP’s bug tracker entry on orbit recalculation](https://bugs.kerbalspaceprogram.com/issues/1043)
- [NASA CEA](https://www.nasa.gov/glenn/research/chemical-equilibrium-with-applications), [CEA and Cantera compared](https://kyleniemeyer.github.io/rocket-propulsion/thermochemistry/cea_cantera.html), [a 2015 Cantera comparison paper](https://nmt.edu/academics/mecheng/faculty/mhargather/docs/Youngblood2015.pdf) and the [Combustion Toolbox](https://arxiv.org/html/2409.15086v1), whose licence is GPLv3
- [NASA planetary fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/index.html), the source of the gravity and escape speed values in the world catalog
- [NASA Earth fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html), for the mean radius used on the scale ladder
- [NASA Sun fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html), for the Earth to Sun distance used on the scale ladder

**Learning research and goal design**

- [A meta-analysis of 86 studies of digital game-based STEM learning](https://link.springer.com/doi/10.1186/s40594-023-00424-9) and [a review of 44 studies](https://link.springer.com/article/10.1007/s44217-025-00756-4)
- [A study of students using Algodoo](https://iopscience.iop.org/article/10.1088/1361-6552/ab83e7/meta)
- [The player defined goals pattern](https://www.math.vu.nl/~eliens/demo/@slide-playerdefinedgoals-pattern.html) and [letting players craft their own experience](https://gamedeveloper.com/design/letting-the-player-craft-their-own-experience)
- [A university thesis on Blastronaut](https://dspace.ut.ee/bitstreams/ff579923-d0bb-482d-9b1a-df868fb88919/download)

**Determinism and technology**

- [Deterministic lockstep](https://gafferongames.com/post/deterministic_lockstep/) and [floating point determinism](https://gafferongames.com/post/floating_point_determinism), both by Glenn Fiedler
- [A lockstep paper](https://arxiv.org/pdf/1705.09704), [a GDC 2024 talk on cross-platform determinism](https://media.gdcvault.com/gdc2024/Slides/GDC+slide+presentations/Pollard_Bradley_CrossPlatformDeterminism+2024-03-26+09.34.19.pdf), [Osmos on floating point](https://www.gamedeveloper.com/programming/osmos-updates-and-floating-point-determinism), [lockstep multiplayer](https://gamedeveloper.com/programming/minimizing-the-pain-of-lockstep-multiplayer) and [a state hash testing note](https://raw.githubusercontent.com/Suvitruf/box3d-unity/dev/Documentation~/determinism-testing.md)
- Web engines: [WebGPU reaching the major browsers](https://news.viverse.com/?p=10361), [engine guide](https://app.cinevva.com/guides/unity-godot-playcanvas-web), [Godot and Unity on the web](https://app.cinevva.com/guides/godot-vs-unity-web-games), [WebGPU engines](https://abratabia.com/webgpu/webgpu-engines.php)
- Material grids: [chunking for Noita-style engines](https://itch.io/post/4269003) and [notes on Noita](https://benlau6.github.io/notes/noita)

**Pakistan and space history**

- [Dawn: Pakistan’s first rocket soars 80 miles high](https://www.dawn.com/2012/06/08/pakistans-first-rocket-soars-80-miles-high/)
- [Rehbar rocket family](https://en.wikipedia.org/wiki/Rehbar_%28rocket_family%29)
- [SUPARCO satellite programs](https://suparco.gov.pk/?p=3180)
- Wikipedia: [SUPARCO, with its satellite tables](https://en.wikipedia.org/wiki/SUPARCO)
- [Dawn: PakSat-MM1 launch announcement](https://www.dawn.com/news/1834950/suparco-to-launch-paksat-satellite-on-30th)
- [Planning Commission note on Pakistan’s satellites](https://pc.gov.pk/web/press/get_press/1608)
- [Dawn: the ICUBE-Q lunar mission](https://www.dawn.com/news/1830608/pakistans-historic-lunar-mission-to-be-launched-on-friday-aboard-china-lunar-probe)
- [nanosats.eu: iCUBE-Q](https://www.nanosats.eu/sat/icube-q)

**Dates and observances**

- [United Nations: International Day of Human Space Flight, with related observances](https://www.un.org/en/node/52659)
- [UN Office for Outer Space Affairs: World Space Week](https://www.unoosa.org/oosa/wsw/index.html)
