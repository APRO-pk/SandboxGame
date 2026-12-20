"""Run: python tools/tablegen/substances.py assets/chem/substances.json

Writes assets/chem/substances.json: the compounds the lab and the engine
builder share. Values at 298.15 K and 1 bar unless the state says otherwise.
Sources: enthalpies of formation and entropies from NIST-JANAF and the NBS
tables as printed in the CRC Handbook of Chemistry and Physics; densities,
melting and boiling points from the CRC Handbook. Cryogenic liquids use NASA
CEA's liquid enthalpies at their boiling points, as the engine tables do.
"""
import json, sys

# id, name, formula, state, density g/cm3 (None for gases: computed), mp C, bp C, dHf kJ/mol, S J/mol K, shelf, note
R = [
# --- Elements in their standard states and common forms ---
("hydrogen","Hydrogen","H2","g",None,-259.2,-252.9,0.0,130.68,"fuel",None),
("oxygen","Oxygen","O2","g",None,-218.8,-183.0,0.0,205.15,"oxidiser",None),
("nitrogen","Nitrogen","N2","g",None,-210.0,-195.8,0.0,191.61,None,None),
("chlorine","Chlorine","Cl2","g",None,-101.5,-34.0,0.0,223.08,None,"Toxic gas: the lab shows it with a hazard note and never as a route to make it."),
("fluorine","Fluorine","F2","g",None,-219.7,-188.1,0.0,202.79,None,"Toxic and very reactive."),
("helium","Helium","He","g",None,-272.2,-268.9,0.0,126.15,None,None),
("neon","Neon","Ne","g",None,-248.6,-246.0,0.0,146.33,None,None),
("argon","Argon","Ar","g",None,-189.3,-185.8,0.0,154.85,None,None),
("xenon","Xenon","Xe","g",None,-111.7,-108.1,0.0,169.69,"propellant","Ion engine propellant."),
("ozone","Ozone","O3","g",None,-192.2,-112.0,142.7,238.93,None,None),
("carbon","Carbon (graphite)","C","s",2.26,3642,3642,0.0,5.74,None,"Sublimes."),
("diamond","Carbon (diamond)","C","s",3.51,3550,4827,1.9,2.38,None,None),
("sulfur","Sulfur","S","s",2.07,115.2,444.6,0.0,32.07,None,None),
("phosphorus","Phosphorus (white)","P4","s",1.82,44.1,280.5,0.0,164.4,None,"Catches fire in air."),
("iodine","Iodine","I2","s",4.93,113.7,184.3,0.0,116.14,None,None),
("bromine","Bromine","Br2","l",3.10,-7.2,58.8,0.0,152.21,None,"Toxic and corrosive."),
("sodium","Sodium","Na","s",0.97,97.8,883,0.0,51.3,None,"Reacts violently with water: shown as a game effect."),
("potassium","Potassium","K","s",0.86,63.5,759,0.0,64.7,None,"Reacts violently with water: shown as a game effect."),
("lithium","Lithium","Li","s",0.53,180.5,1342,0.0,29.1,None,None),
("magnesium","Magnesium","Mg","s",1.74,650,1091,0.0,32.7,None,"Burns with a very bright light."),
("calcium","Calcium","Ca","s",1.55,842,1484,0.0,41.6,None,None),
("aluminium","Aluminium","Al","s",2.70,660.3,2519,0.0,28.3,"fuel","Powdered aluminium is a solid-rocket fuel."),
("iron","Iron","Fe","s",7.87,1538,2861,0.0,27.3,None,None),
("copper","Copper","Cu","s",8.96,1084.6,2562,0.0,33.2,None,None),
("zinc","Zinc","Zn","s",7.14,419.5,907,0.0,41.6,None,None),
("silver","Silver","Ag","s",10.49,961.8,2162,0.0,42.6,None,None),
("gold","Gold","Au","s",19.3,1064.2,2856,0.0,47.4,None,None),
("lead","Lead","Pb","s",11.34,327.5,1749,0.0,64.8,None,"Toxic."),
("tin","Tin","Sn","s",7.29,231.9,2602,0.0,51.2,None,None),
("nickel","Nickel","Ni","s",8.91,1455,2913,0.0,29.9,None,None),
("titanium","Titanium","Ti","s",4.51,1668,3287,0.0,30.7,None,None),
("silicon","Silicon","Si","s",2.33,1414,3265,0.0,18.8,None,None),
("mercury","Mercury","Hg","l",13.53,-38.8,356.7,0.0,75.9,None,"Toxic vapour."),
# --- Water and simple oxides ---
("water","Water","H2O","l",0.997,0.0,100.0,-285.83,69.95,None,None),
("steam","Water vapour","H2O","g",None,0.0,100.0,-241.82,188.84,None,None),
("ice","Ice","H2O","s",0.917,0.0,100.0,-291.83,41.0,None,"Enthalpy and entropy at 0 °C."),
("hydrogen_peroxide","Hydrogen peroxide","H2O2","l",1.45,-0.4,150.2,-187.8,109.6,"oxidiser","Concentrated peroxide is a monopropellant and burns skin."),
("carbon_dioxide","Carbon dioxide","CO2","g",None,-56.6,-78.5,-393.51,213.79,None,"Sublimes at -78.5 °C."),
("carbon_monoxide","Carbon monoxide","CO","g",None,-205.0,-191.5,-110.53,197.66,None,"Poisonous: comes from incomplete burning."),
("nitric_oxide","Nitrogen monoxide","NO","g",None,-163.6,-151.8,91.29,210.76,None,None),
("nitrogen_dioxide","Nitrogen dioxide","NO2","g",None,-11.2,21.2,33.10,240.04,None,"Brown and toxic."),
("dinitrogen_tetroxide","Dinitrogen tetroxide","N2O4","g",None,-11.2,21.2,9.16,304.38,None,"Colourless; in equilibrium with brown NO2."),
("ntо_liquid","Dinitrogen tetroxide (liquid)","N2O4","l",1.44,-11.2,21.2,-19.56,209.2,"oxidiser","Hypergolic oxidiser; toxic."),
("nitrous_oxide","Dinitrogen monoxide","N2O","g",None,-90.9,-88.5,81.6,219.96,"oxidiser",None),
("sulfur_dioxide","Sulfur dioxide","SO2","g",None,-72.0,-10.0,-296.81,248.22,None,"Choking gas."),
("sulfur_trioxide","Sulfur trioxide","SO3","g",None,16.9,45.0,-395.72,256.77,None,"Corrosive."),
("silicon_dioxide","Silicon dioxide (quartz, sand)","SiO2","s",2.65,1713,2950,-910.7,41.5,None,None),
("alumina","Aluminium oxide","Al2O3","s",3.95,2072,2977,-1675.7,50.9,None,None),
("iron_iii_oxide","Iron(III) oxide (rust)","Fe2O3","s",5.24,1566,None,-824.2,87.4,None,None),
("magnetite","Iron(II,III) oxide","Fe3O4","s",5.17,1597,None,-1118.4,146.4,None,None),
("magnesium_oxide","Magnesium oxide","MgO","s",3.58,2852,3600,-601.6,26.9,None,None),
("calcium_oxide","Calcium oxide (quicklime)","CaO","s",3.34,2613,2850,-634.9,38.1,None,"Heats strongly with water."),
("zinc_oxide","Zinc oxide","ZnO","s",5.61,1975,None,-350.5,43.7,None,None),
("copper_ii_oxide","Copper(II) oxide","CuO","s",6.31,1326,None,-157.3,42.6,None,"Black powder."),
("copper_i_oxide","Copper(I) oxide","Cu2O","s",6.0,1232,1800,-168.6,93.1,None,"Red powder."),
("manganese_dioxide","Manganese dioxide","MnO2","s",5.03,535,None,-520.0,53.1,None,"Catalyst for peroxide."),
("titanium_dioxide","Titanium dioxide","TiO2","s",4.23,1843,2972,-944.0,50.6,None,None),
("lead_ii_oxide","Lead(II) oxide","PbO","s",9.53,888,1477,-219.0,66.5,None,None),
# --- Acids and bases ---
("hydrogen_chloride","Hydrogen chloride","HCl","g",None,-114.2,-85.1,-92.31,186.9,None,"Dissolves in water as hydrochloric acid."),
("hydrochloric_acid","Hydrochloric acid (dilute)","HCl","aq",1.02,None,None,-167.16,56.5,"reagent","Corrosive."),
("sulfuric_acid","Sulfuric acid","H2SO4","l",1.83,10.3,337,-814.0,156.9,None,"Corrosive."),
("nitric_acid","Nitric acid","HNO3","l",1.51,-42,83,-174.1,155.6,"oxidiser","Corrosive oxidiser."),
("acetic_acid","Ethanoic acid (acetic acid)","CH3COOH","l",1.05,16.6,118.1,-484.3,159.8,None,None),
("vinegar","Vinegar (5 % ethanoic acid)","CH3COOH","aq",1.01,None,None,-486.0,86.6,"reagent","The acid in kitchen vinegar."),
("citric_acid","Citric acid","C6H8O7","s",1.66,153,None,-1543.8,252.1,"reagent",None),
("formic_acid","Methanoic acid (formic acid)","HCOOH","l",1.22,8.4,100.8,-425.0,129.0,None,None),
("oxalic_acid","Ethanedioic acid (oxalic acid)","C2H2O4","s",1.90,189.5,None,-821.7,109.8,None,"Poisonous."),
("benzoic_acid","Benzoic acid","C6H5COOH","s",1.27,122.4,249.2,-385.2,167.6,None,None),
("phosphoric_acid","Phosphoric acid","H3PO4","s",1.83,42.4,213,-1284.4,110.5,None,None),
("hydrofluoric_acid","Hydrogen fluoride","HF","g",None,-83.6,19.5,-273.3,173.8,None,"Very dangerous: shown only as a hazard note."),
("sodium_hydroxide","Sodium hydroxide","NaOH","s",2.13,318,1388,-425.6,64.5,"reagent","Corrosive."),
("potassium_hydroxide","Potassium hydroxide","KOH","s",2.12,406,1327,-424.6,78.9,None,"Corrosive."),
("calcium_hydroxide","Calcium hydroxide (slaked lime)","Ca(OH)2","s",2.21,580,None,-985.2,83.4,None,None),
("limewater","Limewater","Ca(OH)2","aq",1.0,None,None,-1002.8,-74.5,"reagent","Turns milky with carbon dioxide."),
("sodium_hydroxide_solution","Sodium hydroxide solution","NaOH","aq",1.04,None,None,-470.1,48.1,"reagent","Corrosive alkali."),
("salt_solution","Salt water","NaCl","aq",1.03,None,None,-407.3,115.5,None,None),
("zinc_chloride_solution","Zinc chloride solution","ZnCl2","aq",1.05,None,None,-488.2,0.8,None,None),
("calcium_chloride_solution","Calcium chloride solution","CaCl2","aq",1.04,None,None,-877.1,59.8,None,None),
("sodium_acetate_solution","Sodium ethanoate solution","CH3COONa","aq",1.03,None,None,-726.1,145.6,None,None),
("ammonia","Ammonia","NH3","g",None,-77.7,-33.3,-45.94,192.77,None,"Pungent gas."),
("magnesium_hydroxide","Magnesium hydroxide","Mg(OH)2","s",2.34,350,None,-924.5,63.2,None,None),
# --- Salts ---
("sodium_chloride","Sodium chloride (table salt)","NaCl","s",2.17,801,1465,-411.2,72.1,"reagent",None),
("potassium_chloride","Potassium chloride","KCl","s",1.98,770,1420,-436.5,82.6,None,None),
("calcium_chloride","Calcium chloride","CaCl2","s",2.15,772,1935,-795.4,108.4,None,None),
("magnesium_chloride","Magnesium chloride","MgCl2","s",2.32,714,1412,-641.3,89.6,None,None),
("zinc_chloride","Zinc chloride","ZnCl2","s",2.91,290,732,-415.1,111.5,None,None),
("iron_iii_chloride","Iron(III) chloride","FeCl3","s",2.90,307.6,316,-399.5,142.3,None,None),
("copper_ii_chloride","Copper(II) chloride","CuCl2","s",3.39,498,993,-220.1,108.1,None,None),
("silver_chloride","Silver chloride","AgCl","s",5.56,455,1547,-127.0,96.3,None,"White precipitate."),
("silver_nitrate","Silver nitrate","AgNO3","s",4.35,212,440,-124.4,140.9,"reagent","Stains skin."),
("sodium_hydrogencarbonate","Sodium hydrogencarbonate (baking soda)","NaHCO3","s",2.20,50,None,-950.8,101.7,"reagent","Breaks down above 50 °C."),
("sodium_carbonate","Sodium carbonate (washing soda)","Na2CO3","s",2.54,851,1600,-1130.7,135.0,None,None),
("calcium_carbonate","Calcium carbonate (chalk, limestone)","CaCO3","s",2.71,825,None,-1206.9,92.9,"reagent","Breaks down to quicklime when strongly heated."),
("magnesium_carbonate","Magnesium carbonate","MgCO3","s",2.96,350,None,-1095.8,65.7,None,None),
("copper_ii_carbonate","Copper(II) carbonate","CuCO3","s",4.0,200,None,-595.0,88.0,None,"Green powder."),
("potassium_carbonate","Potassium carbonate","K2CO3","s",2.43,891,None,-1151.0,155.5,None,None),
("sodium_acetate","Sodium ethanoate (sodium acetate)","CH3COONa","s",1.53,324,None,-708.8,123.0,None,None),
("sodium_sulfate","Sodium sulfate","Na2SO4","s",2.66,884,1429,-1387.1,149.6,None,None),
("copper_ii_sulfate","Copper(II) sulfate","CuSO4","s",3.60,110,None,-771.4,109.2,"reagent","White when dry, blue with water."),
("copper_sulfate_hydrate","Copper(II) sulfate pentahydrate","CuSO4·5H2O","s",2.29,110,None,-2279.6,300.4,"reagent","Blue crystals."),
("zinc_sulfate","Zinc sulfate","ZnSO4","s",3.54,680,None,-982.8,110.5,None,None),
("magnesium_sulfate","Magnesium sulfate","MgSO4","s",2.66,1124,None,-1284.9,91.6,None,None),
("calcium_sulfate","Calcium sulfate","CaSO4","s",2.96,1460,None,-1434.1,106.7,None,None),
("barium_sulfate","Barium sulfate","BaSO4","s",4.50,1580,None,-1473.2,132.2,None,"White precipitate."),
("iron_ii_sulfate","Iron(II) sulfate","FeSO4","s",3.65,680,None,-928.4,107.5,None,None),
("potassium_nitrate","Potassium nitrate","KNO3","s",2.11,334,400,-494.6,133.1,"oxidiser","Oxidiser in black powder."),
("sodium_nitrate","Sodium nitrate","NaNO3","s",2.26,308,380,-467.9,116.5,None,None),
("ammonium_nitrate","Ammonium nitrate","NH4NO3","s",1.73,169.6,210,-365.6,151.1,None,"Shown only as a hazard note."),
("ammonium_chloride","Ammonium chloride","NH4Cl","s",1.52,338,None,-314.4,94.6,None,"Sublimes."),
("ammonium_perchlorate","Ammonium perchlorate","NH4ClO4","s",1.95,240,None,-295.3,184.2,"oxidiser","Solid-rocket oxidiser."),
("potassium_chlorate","Potassium chlorate","KClO3","s",2.32,356,400,-397.7,143.1,None,"Shown only as a hazard note."),
("potassium_permanganate","Potassium manganate(VII)","KMnO4","s",2.70,240,None,-837.2,171.7,"reagent","Purple oxidiser."),
("potassium_iodide","Potassium iodide","KI","s",3.12,681,1330,-327.9,106.3,"reagent",None),
("lead_ii_nitrate","Lead(II) nitrate","Pb(NO3)2","s",4.53,470,None,-451.9,217.9,None,"Toxic."),
("lead_ii_iodide","Lead(II) iodide","PbI2","s",6.16,402,954,-175.5,174.9,None,"Yellow precipitate; toxic."),
("barium_chloride","Barium chloride","BaCl2","s",3.86,962,1560,-855.0,123.7,None,"Toxic."),
("calcium_phosphate","Calcium phosphate","Ca3(PO4)2","s",3.14,1670,None,-4120.8,236.0,None,None),
("sodium_hypochlorite","Sodium chlorate(I) (bleach)","NaClO","aq",1.1,None,None,-347.3,100.4,None,"Never mixed with acid in the lab: shown as a hazard note."),
# --- Hydrocarbons and fuels ---
("methane","Methane","CH4","g",None,-182.5,-161.5,-74.87,186.25,"fuel","Natural gas."),
("ethane","Ethane","C2H6","g",None,-182.8,-88.6,-84.0,229.2,None,None),
("propane","Propane","C3H8","g",None,-187.7,-42.1,-103.8,270.3,"fuel","Bottled gas."),
("butane","Butane","C4H10","g",None,-138.3,-0.5,-125.6,310.2,"fuel","Lighter gas."),
("pentane","Pentane","C5H12","l",0.626,-129.7,36.1,-173.5,263.5,None,None),
("hexane","Hexane","C6H14","l",0.655,-95.3,68.7,-198.7,296.0,None,None),
("heptane","Heptane","C7H16","l",0.684,-90.6,98.4,-224.4,328.6,None,None),
("octane","Octane","C8H18","l",0.703,-56.8,125.6,-250.1,361.1,"fuel","A petrol component."),
("decane","Decane","C10H22","l",0.730,-29.7,174.1,-300.9,425.9,None,None),
("ethene","Ethene (ethylene)","C2H4","g",None,-169.2,-103.7,52.4,219.3,None,None),
("propene","Propene","C3H6","g",None,-185.2,-47.6,20.0,267.0,None,None),
("ethyne","Ethyne (acetylene)","C2H2","g",None,-80.8,-84.0,227.4,200.9,"fuel","Welding gas. Sublimes at -84 °C."),
("benzene","Benzene","C6H6","l",0.876,5.5,80.1,49.1,173.4,None,"Toxic."),
("toluene","Methylbenzene (toluene)","C7H8","l",0.867,-95.0,110.6,12.4,220.96,None,None),
("naphthalene","Naphthalene","C10H8","s",1.14,80.3,218,78.5,167.4,None,None),
("cyclohexane","Cyclohexane","C6H12","l",0.779,6.5,80.7,-156.4,204.4,None,None),
("kerosene","Kerosene (RP-1)","C12H23","l",0.81,-40,216,-303.4,None,"fuel","A mixture; modelled as C12H23, as in the engine tables."),
("paraffin_wax","Paraffin wax","C25H52","s",0.90,58,370,-722.0,None,"fuel","A mixture; modelled as C25H52 (approximate)."),
# --- Alcohols and other organics ---
("methanol","Methanol","CH3OH","l",0.792,-97.6,64.7,-238.6,126.8,"fuel","Poisonous."),
("ethanol","Ethanol","C2H5OH","l",0.789,-114.1,78.4,-277.6,160.7,"fuel","Early rocket fuel (V-2)."),
("ethanol_vapour","Ethanol vapour","C2H5OH","g",None,None,None,-234.8,281.6,None,"Burns with a clean blue flame."),
("propan_1_ol","Propan-1-ol","C3H7OH","l",0.803,-126,97,-302.6,193.6,None,None),
("butan_1_ol","Butan-1-ol","C4H9OH","l",0.810,-89.8,117.7,-327.3,225.8,None,None),
("glycerol","Propane-1,2,3-triol (glycerol)","C3H8O3","l",1.26,17.8,290,-668.5,206.3,None,None),
("ethylene_glycol","Ethane-1,2-diol","C2H6O2","l",1.11,-12.9,197.3,-460.0,163.2,None,None),
("methanal","Methanal (formaldehyde)","HCHO","g",None,-92,-19,-108.6,218.8,None,"Toxic."),
("ethanal","Ethanal (acetaldehyde)","CH3CHO","l",0.784,-123,20.2,-192.2,160.2,None,None),
("propanone","Propanone (acetone)","CH3COCH3","l",0.784,-94.7,56.1,-248.4,199.8,None,"Flammable solvent."),
("ethyl_ethanoate","Ethyl ethanoate","CH3COOC2H5","l",0.902,-83.6,77.1,-479.3,257.7,None,None),
("diethyl_ether","Ethoxyethane (ether)","C2H5OC2H5","l",0.713,-116.3,34.6,-279.5,172.4,None,None),
("phenol","Phenol","C6H5OH","s",1.07,40.5,181.7,-165.1,144.0,None,"Toxic."),
("glucose","Glucose","C6H12O6","s",1.54,146,None,-1273.3,212.1,None,None),
("sucrose","Sucrose (sugar)","C12H22O11","s",1.59,186,None,-2226.1,360.2,"fuel","Sugar rockets are a classic hobby: shown only on the bench."),
("urea","Urea","CO(NH2)2","s",1.32,133,None,-333.1,104.3,None,None),
("tetrachloromethane","Tetrachloromethane","CCl4","l",1.59,-22.9,76.7,-128.2,216.2,None,"Toxic."),
("trichloromethane","Trichloromethane (chloroform)","CHCl3","l",1.48,-63.5,61.2,-134.1,201.7,None,"Toxic."),
("carbon_disulfide","Carbon disulfide","CS2","l",1.26,-111.6,46.2,89.0,151.3,None,"Toxic and flammable."),
("hydrogen_sulfide","Hydrogen sulfide","H2S","g",None,-85.5,-60.3,-20.6,205.81,None,"Toxic; smells of bad eggs."),
("hydrogen_cyanide","Hydrogen cyanide","HCN","g",None,-13.3,26.0,135.1,201.8,None,"Shown only as a hazard note."),
# --- Propellants (the propellant shelf) ---
("liquid_hydrogen","Liquid hydrogen","H2","l",0.0708,-259.2,-252.9,-9.012,None,"fuel","At -253 °C. Enthalpy from NASA CEA."),
("liquid_oxygen","Liquid oxygen","O2","l",1.141,-218.8,-183.0,-12.979,None,"oxidiser","At -183 °C. Enthalpy from NASA CEA."),
("liquid_methane","Liquid methane","CH4","l",0.4226,-182.5,-161.5,-89.233,None,"fuel","At -162 °C. Enthalpy from NASA CEA."),
("hydrazine","Hydrazine","N2H4","l",1.004,2.0,113.5,50.63,121.2,"fuel","Monopropellant for small thrusters; toxic."),
("mmh","Monomethylhydrazine","CH3NHNH2","l",0.875,-52.4,87.5,54.84,165.9,"fuel","Hypergolic fuel; toxic."),
("udmh","Unsymmetrical dimethylhydrazine","(CH3)2NNH2","l",0.791,-57,64,48.3,198.0,"fuel","Hypergolic fuel; toxic."),
]

def gas_density(formula_mass):
    # Ideal gas at 298.15 K and 1 bar, kg/m3.
    return 100000 * formula_mass / 1000 / (8.314462618 * 298.15)

out = []
for (sid, name, formula, state, dens, mp, bp, dhf, s, shelf, note) in R:
    sid = sid.replace("о", "o")  # guard against a look-alike letter
    item = {"id": sid, "name": name, "formula": formula, "state": state,
            "dhf_kj_mol": dhf}
    if dens is not None:
        item["density_kg_m3"] = round(dens * 1000, 1)
    # A substance whose "melting point" (its triple point) is above its normal
    # boiling point turns straight from solid to gas at 1 atm: store that as
    # a sublimation point instead.
    if mp is not None and bp is not None and mp > bp:
        item["sublime_k"] = round(bp + 273.15, 2)
    else:
        if mp is not None: item["melt_k"] = round(mp + 273.15, 2)
        if bp is not None: item["boil_k"] = round(bp + 273.15, 2)
    if s is not None: item["entropy_j_mol_k"] = s
    if shelf: item["shelf"] = shelf
    if note: item["note"] = note
    item["source"] = "NASA CEA" if name.startswith("Liquid ") and state == "l" else ("approximate" if sid in ("kerosene","paraffin_wax","vinegar","limewater") else "CRC Handbook / NIST-JANAF")
    out.append(item)

ids = [o["id"] for o in out]
assert len(ids) == len(set(ids)), "duplicate ids"
doc = {"format": "sandbox-substances", "schema": 1,
       "about": __doc__.strip().replace("\n", " "),
       "conditions": "298.15 K and 1 bar unless noted",
       "substances": out}
json.dump(doc, open(sys.argv[1], "w"), indent=1, ensure_ascii=False)
print(len(out), "substances")
