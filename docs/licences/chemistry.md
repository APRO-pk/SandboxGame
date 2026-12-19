# Chemistry data and tools: licences

Checked before building the tables, as the build plan asks.

| What | Licence | How it is used |
| --- | --- | --- |
| [Cantera](https://cantera.org) 3.2.0 | BSD 3-Clause (read from the installed package's `License.txt`) | Run offline by `tools/tablegen/tablegen.py`. Not shipped and not linked into the game. Only its output numbers are shipped. |
| `nasa_gas.yaml` (shipped with Cantera) | NASA Glenn thermodynamic coefficients (McBride, Zehe and Gordon, NASA/TP-2002-211556), a US government work | Gas properties for the equilibrium calculations |
| Liquid propellant enthalpies in `tablegen.py` | Values from the NASA CEA thermo database, a US government work | Starting enthalpy of the unburnt liquids |
| NASA CEA (the program) | Not used | Cantera covers the same calculation with a clear open licence, so CEA was not needed |

The output, `assets/chem/propellants.json`, is the game's own data. The BSD
licence asks that Cantera's notice is kept with redistributions of Cantera
itself; the game does not redistribute Cantera, so nothing more is required.
Credits in the app's about screen should still name Cantera and NASA Glenn.

## Accuracy

`crates/chem` tests the tables against the theoretical values in Sutton and
Biblarz, *Rocket Propulsion Elements*, table 5-5 (1,000 psia, sea-level optimum
expansion, shifting equilibrium):

| Pair | Mixture ratio | Textbook | Tables |
| --- | --- | --- | --- |
| Oxygen and hydrogen | 4.0 | 391 s | 389.1 s |
| Oxygen and methane | 3.2 | 311 s | 309.3 s |
| Oxygen and kerosene | 2.56 | 300 s | 299.1 s |
| Nitrogen tetroxide and hydrazine | 1.36 | 292 s | 291.9 s |

Kerosene is modelled as Jet-A (C12H23), the closest species in the data. It is
within 0.5 % of the textbook's RP-1 value.
