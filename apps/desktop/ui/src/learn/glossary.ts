// The words a Class 9 student meets in phase 3, in English and Urdu, with
// one plain line each. The Words panel shows both names and the meaning in
// the reader's language.
import { translate, type Key, type Lang } from '../i18n/core.ts';

export type Term = { en: string; ur: string; meaning: string; key: Key };

export const GLOSSARY: Term[] = [
  { en: 'Orbit', ur: 'مدار', meaning: 'Falling round the Earth so fast sideways that the ground keeps curving away.', key: 'gloss.orbit' },
  { en: 'Thrust', ur: 'دھکا', meaning: 'The push from the engine.', key: 'gloss.thrust' },
  { en: 'Weight', ur: 'وزن', meaning: 'The pull of gravity on the rocket.', key: 'gloss.weight' },
  { en: 'Gravity', ur: 'کشش ثقل', meaning: 'What pulls everything towards the Earth.', key: 'gloss.gravity' },
  { en: 'Drag', ur: 'ہوا کی رکاوٹ', meaning: 'The air pushing back as the rocket moves through it.', key: 'gloss.drag' },
  { en: 'Mass', ur: 'کمیت', meaning: 'How much stuff the rocket is made of.', key: 'gloss.mass' },
  { en: 'Propellant', ur: 'دھکیلنے والا ایندھن', meaning: 'The fuel and oxygen the engine burns.', key: 'gloss.propellant' },
  { en: 'Stage', ur: 'مرحلہ', meaning: 'A part of the rocket with its own engine, dropped when empty.', key: 'gloss.stage' },
  { en: 'Δv (delta-v)', ur: 'رفتار میں تبدیلی', meaning: 'How much the rocket can change its speed with the fuel it has.', key: 'gloss.dv' },
  { en: 'Thrust to weight', ur: 'دھکے اور وزن کا تناسب', meaning: 'Push divided by weight. Above 1 the rocket can rise.', key: 'gloss.twr' },
  { en: 'Centre of mass', ur: 'مرکزِ کمیت', meaning: 'The point where the rocket would balance.', key: 'gloss.com' },
  { en: 'Centre of pressure', ur: 'مرکزِ دباؤ', meaning: 'Where the air pushes on the rocket on average.', key: 'gloss.cop' },
  { en: 'Stability', ur: 'استحکام', meaning: 'Whether the rocket keeps pointing forward on its own.', key: 'gloss.stability' },
  { en: 'Prograde', ur: 'حرکت کی سمت', meaning: 'The direction the rocket is moving.', key: 'gloss.prograde' },
  { en: 'High point (apoapsis)', ur: 'بلند ترین نقطہ', meaning: 'The highest point of an orbit.', key: 'gloss.apoapsis' },
  { en: 'Low point (periapsis)', ur: 'نچلا ترین نقطہ', meaning: 'The lowest point of an orbit.', key: 'gloss.periapsis' },
  { en: 'Air pressure on the nose', ur: 'ناک پر ہوا کا دباؤ', meaning: 'How hard the air hits the rocket. Highest about a minute after launch.', key: 'gloss.q' },
  { en: 'Compression', ur: 'دباؤ', meaning: 'A load that squashes a part.', key: 'gloss.compression' },
  { en: 'Bending', ur: 'خم', meaning: 'A load that tries to bend a part sideways.', key: 'gloss.bending' },
  { en: 'Time warp', ur: 'وقت کی رفتار', meaning: 'Running time faster to wait less.', key: 'gloss.warp' },
];

/** A term's meaning in `lang`. */
export const meaningIn = (t: Term, lang: Lang) => translate(lang, t.key);
