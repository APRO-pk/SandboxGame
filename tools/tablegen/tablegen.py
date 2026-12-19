"""Builds the propellant performance tables with Cantera (BSD-3-Clause).

Run offline, never in the game:

    python tools/tablegen/tablegen.py assets/chem/propellants.json

For each propellant pair, mixture ratio and chamber pressure it finds the
chamber equilibrium (constant enthalpy and pressure), then expands the gas
isentropically with shifting equilibrium: the throat is where mass flux peaks
(choked flow), and each exit is the supersonic point with the area ratio's
mass flux. Thermodynamic data: NASA Glenn coefficients shipped with Cantera
(nasa_gas.yaml), which come from the same database as NASA CEA.

The game reads the JSON through the `sandbox-chem` crate. See
docs/licences/chemistry.md for the licences.
"""

import json
import math
import sys

import cantera as ct

G0 = 9.80665
P_ATM = 101_325.0

# Liquid propellant enthalpies of formation, J/mol, at their storage
# temperatures, from the NASA CEA thermo database (thermo.inp) entries for
# the liquid species: H2(L) 20.27 K, O2(L) 90.17 K, CH4(L) 111.64 K,
# Jet-A(L) 298.15 K (kerosene, C12H23), N2O4(L) and N2H4(L) 298.15 K.
LIQUID = {
    "H2": -9_012.0,
    "O2": -12_979.0,
    "CH4": -89_233.0,
    "Jet-A(g)": -303_403.0,
    "N2O4": -19_564.0,
    "N2H4": 50_630.0,
}

PAIRS = [
    {
        "id": "lox_lh2",
        "name": "Liquid oxygen and liquid hydrogen",
        "fuel": "H2",
        "oxidiser": "O2",
        "mixture_ratios": [3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0],
    },
    {
        "id": "lox_methane",
        "name": "Liquid oxygen and liquid methane",
        "fuel": "CH4",
        "oxidiser": "O2",
        "mixture_ratios": [2.4, 2.7, 3.0, 3.2, 3.4, 3.6, 3.8, 4.0],
    },
    {
        "id": "lox_kerosene",
        "name": "Liquid oxygen and kerosene",
        "fuel": "Jet-A(g)",
        "oxidiser": "O2",
        "mixture_ratios": [1.8, 2.0, 2.2, 2.4, 2.56, 2.7, 2.9, 3.1],
    },
    {
        "id": "n2o4_hydrazine",
        "name": "Nitrogen tetroxide and hydrazine",
        "fuel": "N2H4",
        "oxidiser": "N2O4",
        "mixture_ratios": [0.9, 1.0, 1.1, 1.2, 1.36, 1.5, 1.7],
    },
]

CHAMBER_PRESSURES_PA = [2.0e6, 4.0e6, 6.895e6, 10.0e6, 20.0e6]
AREA_RATIOS = [5.0, 10.0, 25.0, 50.0, 100.0, 200.0]


def gas_phase():
    species = [
        s
        for s in ct.Species.list_from_file("nasa_gas.yaml")
        if set(s.composition) <= {"C", "H", "O", "N"} and s.charge == 0
    ]
    return ct.Solution(thermo="ideal-gas", species=species)


def reactant_state(gas, pair, of):
    """Mole fractions and specific enthalpy of the unburnt liquids."""
    fuel, ox = pair["fuel"], pair["oxidiser"]
    mw_f = gas.molecular_weights[gas.species_index(fuel)]
    mw_o = gas.molecular_weights[gas.species_index(ox)]
    n_f = 1.0 / mw_f  # mol per kg of fuel
    n_o = of / mw_o
    mass = 1.0 + of  # kg
    h_mass = (n_f * LIQUID[fuel] + n_o * LIQUID[ox]) * 1000.0 / mass  # J/kg (kmol units)
    return {fuel: n_f, ox: n_o}, h_mass


def expand(gas, s0, h0, p):
    """Shifting-equilibrium state at pressure p on the chamber's isentrope."""
    gas.SP = s0, p
    gas.equilibrate("SP")
    u = math.sqrt(max(2.0 * (h0 - gas.enthalpy_mass), 0.0))
    return u, gas.density * u


def throat(gas, s0, h0, pc):
    """Golden-section search for the pressure of peak mass flux."""
    lo, hi = 0.3 * pc, 0.9 * pc
    k = (math.sqrt(5.0) - 1.0) / 2.0
    a, b = hi - k * (hi - lo), lo + k * (hi - lo)
    fa, fb = expand(gas, s0, h0, a)[1], expand(gas, s0, h0, b)[1]
    for _ in range(60):
        if fa > fb:
            hi, b, fb = b, a, fa
            a = hi - k * (hi - lo)
            fa = expand(gas, s0, h0, a)[1]
        else:
            lo, a, fa = a, b, fb
            b = lo + k * (hi - lo)
            fb = expand(gas, s0, h0, b)[1]
    pt = 0.5 * (lo + hi)
    return pt, expand(gas, s0, h0, pt)[1]


def exit_pressure(gas, s0, h0, pt, g_target):
    """Supersonic pressure where mass flux has fallen to g_target."""
    lo, hi = math.log(pt * 1e-7), math.log(pt)
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        g = expand(gas, s0, h0, math.exp(mid))[1]
        if g > g_target:
            hi = mid  # still too dense: go to lower pressure
        else:
            lo = mid
    return math.exp(0.5 * (lo + hi))


def point(gas, pair, of, pc):
    x, h0 = reactant_state(gas, pair, of)
    # The liquids' enthalpy is below the gas data's temperature range, so
    # start from hot products and let the solver find the chamber state.
    gas.TPX = 3000.0, pc, x
    gas.equilibrate("TP")
    gas.HP = h0, pc
    gas.equilibrate("HP")
    tc, mw, gamma = gas.T, gas.mean_molecular_weight, gas.cp / gas.cv
    s0 = gas.entropy_mass
    pt, gt = throat(gas, s0, h0, pc)
    c_star = pc / gt
    exits = []
    for eps in AREA_RATIOS:
        pe = exit_pressure(gas, s0, h0, pt, gt / eps)
        ue, _ = expand(gas, s0, h0, pe)
        isp_vac = (ue + pe * eps / gt) / G0
        exits.append({"area_ratio": eps, "exit_pressure_ratio": pe / pc, "isp_vacuum_s": isp_vac})
    # Ideal sea-level expansion: exit pressure equal to one atmosphere.
    u_sl, _ = expand(gas, s0, h0, P_ATM)
    return {
        "mixture_ratio": of,
        "chamber_pressure_pa": pc,
        "chamber_temperature_k": tc,
        "molar_mass_kg_per_kmol": mw,
        "gamma_chamber": gamma,
        "c_star_m_s": c_star,
        "isp_sea_level_optimum_s": u_sl / G0,
        "exits": exits,
    }


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "propellants.json"
    gas = gas_phase()
    tables = []
    for pair in PAIRS:
        points = []
        for of in pair["mixture_ratios"]:
            for pc in CHAMBER_PRESSURES_PA:
                points.append(point(gas, pair, of, pc))
                print(f"{pair['id']} O/F {of} Pc {pc/1e6:.1f} MPa: "
                      f"Tc {points[-1]['chamber_temperature_k']:.0f} K, "
                      f"Isp SL {points[-1]['isp_sea_level_optimum_s']:.1f} s", file=sys.stderr)
        tables.append({
            "id": pair["id"],
            "name": pair["name"],
            "mixture_ratios": pair["mixture_ratios"],
            "points": points,
        })
    doc = {
        "format": "sandbox-propellants",
        "schema": 1,
        "generator": f"tools/tablegen/tablegen.py with Cantera {ct.__version__}, nasa_gas.yaml, shifting equilibrium",
        "chamber_pressures_pa": CHAMBER_PRESSURES_PA,
        "area_ratios": AREA_RATIOS,
        "pairs": tables,
    }
    with open(out, "w") as f:
        json.dump(doc, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
