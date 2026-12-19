// The structural materials (crates/formats MATERIALS), with the numbers the
// material picker compares. Mass is for the same 0.1 m³ of material; strength
// is a typical yield strength; cost is in game credits. Real values for the
// part catalogue arrive with the parts in phase 3.
import type { Tier } from './glass/tier';

export const MATERIALS: Tier[] = [
  { name: 'Aluminium', mass_kg: 270, strength_mpa: 276, cost: 180 },
  { name: 'Steel', mass_kg: 785, strength_mpa: 250, cost: 100 },
  { name: 'Titanium', mass_kg: 443, strength_mpa: 880, cost: 900 },
  { name: 'Composite', mass_kg: 160, strength_mpa: 600, cost: 600 },
];
