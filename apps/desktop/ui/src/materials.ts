// The structural materials, with the numbers the material picker compares.
// They match the part catalogue (crates/parts/src/materials.rs): mass is for
// the same 0.1 m³ of material, strength is the yield strength, and cost is
// that mass at the catalogue's price per kilogram.
import type { Tier } from './glass/tier';

export type Material = Tier & { id: string };

export const MATERIALS: Material[] = [
  { id: 'aluminium', name: 'Aluminium', mass_kg: 270, strength_mpa: 276, cost: 1080 },
  { id: 'steel', name: 'Steel', mass_kg: 785, strength_mpa: 350, cost: 785 },
  { id: 'titanium', name: 'Titanium', mass_kg: 443, strength_mpa: 880, cost: 13290 },
  { id: 'composite', name: 'Composite', mass_kg: 160, strength_mpa: 600, cost: 3200 },
];

export function materialIndex(id: string): number {
  return Math.max(0, MATERIALS.findIndex((m) => m.id === id));
}
