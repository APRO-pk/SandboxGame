# Phase 7 results: the dream list

Phase 7 builds the spec's dream list. Two items were dropped on the owner's
instruction: **VR** and **competitions between schools**. Every other item is
built. The simulation lives in `crates/explore` (deterministic, same clippy
rules as every simulation crate); the design coach is in `crates/class`. In the
app they sit on a new **Explore** screen (toolbar button), one tab each, all
behind one command (`explore`, `apps/desktop/src-tauri/src/explore.rs`).

| Item | Tab | Built |
| --- | --- | --- |
| Free n-body mode with Lagrange points | Gravity | Yes |
| Galaxy sky map | Galaxy | Yes |
| Radiation environment (belts as a design limit) | Radiation | Yes |
| Simplified fluids (pipes, tanks, flow round shapes) | Fluids | Yes |
| Light and radiation lab (spectra, optics, half-life) | Light | Yes |
| Real test-stand data import | Test stand | Yes |
| Reactors, electrochemistry and industrial plants | Industry | Yes |
| Imaginary chemistry lab | Imaginary lab | Yes |
| Design coach (asks, never answers) | Coach | Yes |
| VR | — | Dropped by the owner |
| Competitions between schools | — | Dropped by the owner |

## Gravity (n-body)

**Built** (`nbody.rs`): every body pulls on every other (leapfrog, fixed step).
Four scenes: Earth–Moon with a test particle at each Lagrange point,
Sun–Jupiter with the Trojans, the three-star figure of eight, and a binary
planet. Paths can be seen still or turning with the pair, where L1–L5 stand
still and are marked. A mass slider shows the Routh limit: make Jupiter 100×
heavier and the Trojans leave.

**Checked:** L4/L5 stay within 15% of the pair distance over 12 Jupiter
orbits; L1–L3 wander off; energy keeps to better than one part in a million;
the figure of eight comes back round; the same run gives the same hash.

## Galaxy sky map

**Built** (`galaxy.rs`): 32 real stars with positions, distances and motions,
14 constellation lines. A slider moves time ±200,000 years. A second map shows
the neighbours within 30 light years from above.

**Checked:** the Big Dipper's shape changes over 100,000 years while Dubhe and
Alkaid move apart; distances and magnitudes match the catalogue today.

## Radiation

**Built** (`radiation.rs`): Earth's and Jupiter's belts as smooth shells,
shielding that stops electrons faster than protons, the dose an elliptical
orbit collects, and three grades of electronics that survive or fail.

**Checked:** the space station's orbit is low dose, a transfer to geostationary
crosses both belts with outer-belt electrons dominating, thicker shielding
always lowers the dose.

## Fluids

**Built** (`fluids.rs`): pipe flow with smooth, mixed and churning regimes
and the friction formula; a draining tank against Torricelli's formula; and a
lattice-gas (D2Q9) flow round five shapes, drawn as a pixel image of speed or
swirl, with drag and lift coefficients.

**Checked:** the tank empties within 1% of the formula; doubling the pipe's
push raises the flow; a flat plate drags more than a teardrop; a tilted wing
lifts and a symmetric shape does not.

## Light and radiation lab

**Built** (`light.rs`): emission lines for eight elements and a mystery star
(optionally moving, so its lines shift) to identify; refraction with total
internal reflection; a thin lens; and decay of real isotopes, counted atom by
atom against the formula. The mystery's answer never reaches the panel.

**Checked:** the hydrogen Balmer lines; Snell's law and the critical angle;
lens images real and virtual; counted decay within a few percent of the
formula.

## Test stand

**Built** (`teststand.rs`): paste time and thrust (s or ms; N, kgf, lbf or g;
commas, tabs or spaces). It finds the peak, burn time, total push and motor
class, the measured efficiency, the model's thrust curve for the same motor,
and how high a rocket would go on each.

**Checked:** the example C motor reads as class C; bad lines are named by line
number; unit conversions.

## Industry

**Built** (`industry.rs`): the Haber–Bosch and contact plants. Temperature,
pressure, catalyst and recycling change what could react (equilibrium), what
reacts in one pass (rate) and what comes out overall, with the heat and the
compressor power. Four electrolysis cells by Faraday's law.

**Checked:** higher pressure raises ammonia at balance; heat lowers it;
recycling raises the overall share; Faraday's law to the gram.

## Imaginary lab

**Built** (`imaginary.rs`): change any substance's energy of formation and
compare a reaction or an engine with the real tables side by side. Everything
is labelled IMAGINARY in its own colour, and the real tables never change.

**Checked:** the real tables are the same after an imaginary run; a more
energetic fuel gives a hotter flame and faster exhaust.

**Rough:** the engine model has no splitting of hot gas, so flames read high in
both columns.

## Design coach

**Built** (`crates/class/src/coach.rs`): reads the rocket in the builder and
asks about push, lift-off, stability, shape, speed change and staging, for
"just fly", "reach a height" or "reach orbit". Each question has a smaller
"Stuck?" question and the reading to look at.

**Checked:** questions contain no numbers and no "add/use/should"; a good
rocket only gets "what next"; the starter template gets no lift-off question.

## Tests

- `crates/explore`: 33 tests; `crates/class` coach: 4 tests.
- The desktop crate runs every Explore tool once and checks the mystery hides
  its answer.
- Nine screenshot tests, one per tab (`explore-*.png`), from saved results.
