// The words a Class 9 student meets in phase 3, with one plain line each.
// The Words panel shows the name and the meaning.
import { translate, type Key } from '../i18n/core.ts';

export type Term = { en: string; meaning: string; key: Key };

export const GLOSSARY: Term[] = [
  { en: 'Orbit', meaning: 'Falling round the Earth so fast sideways that the ground keeps curving away.', key: 'gloss.orbit' },
  { en: 'Thrust', meaning: 'The push from the engine.', key: 'gloss.thrust' },
  { en: 'Weight', meaning: 'The pull of gravity on the rocket.', key: 'gloss.weight' },
  { en: 'Gravity', meaning: 'What pulls everything towards the Earth.', key: 'gloss.gravity' },
  { en: 'Drag', meaning: 'The air pushing back as the rocket moves through it.', key: 'gloss.drag' },
  { en: 'Mass', meaning: 'How much stuff the rocket is made of.', key: 'gloss.mass' },
  { en: 'Propellant', meaning: 'The fuel and oxygen the engine burns.', key: 'gloss.propellant' },
  { en: 'Stage', meaning: 'A part of the rocket with its own engine, dropped when empty.', key: 'gloss.stage' },
  { en: 'Δv (delta-v)', meaning: 'How much the rocket can change its speed with the fuel it has.', key: 'gloss.dv' },
  { en: 'Thrust to weight', meaning: 'Push divided by weight. Above 1 the rocket can rise.', key: 'gloss.twr' },
  { en: 'Centre of mass', meaning: 'The point where the rocket would balance.', key: 'gloss.com' },
  { en: 'Centre of pressure', meaning: 'Where the air pushes on the rocket on average.', key: 'gloss.cop' },
  { en: 'Stability', meaning: 'Whether the rocket keeps pointing forward on its own.', key: 'gloss.stability' },
  { en: 'Prograde', meaning: 'The direction the rocket is moving.', key: 'gloss.prograde' },
  { en: 'High point (apoapsis)', meaning: 'The highest point of an orbit.', key: 'gloss.apoapsis' },
  { en: 'Low point (periapsis)', meaning: 'The lowest point of an orbit.', key: 'gloss.periapsis' },
  { en: 'Air pressure on the nose', meaning: 'How hard the air hits the rocket. Highest about a minute after launch.', key: 'gloss.q' },
  { en: 'Compression', meaning: 'A load that squashes a part.', key: 'gloss.compression' },
  { en: 'Bending', meaning: 'A load that tries to bend a part sideways.', key: 'gloss.bending' },
  { en: 'Time warp', meaning: 'Running time faster to wait less.', key: 'gloss.warp' },
];

/** A term's meaning. */
export const meaningOf = (t: Term) => translate(t.key);
