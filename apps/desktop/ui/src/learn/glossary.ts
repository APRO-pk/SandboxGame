// The words a Class 9 student meets in phase 3, in English and Urdu, with
// one plain line each. The panels are in English; this glossary is how
// Urdu readers check a word.
export type Term = { en: string; ur: string; meaning: string };

export const GLOSSARY: Term[] = [
  { en: 'Orbit', ur: 'مدار', meaning: 'Falling round the Earth so fast sideways that the ground keeps curving away.' },
  { en: 'Thrust', ur: 'دھکا', meaning: 'The push from the engine.' },
  { en: 'Weight', ur: 'وزن', meaning: 'The pull of gravity on the rocket.' },
  { en: 'Gravity', ur: 'کشش ثقل', meaning: 'What pulls everything towards the Earth.' },
  { en: 'Drag', ur: 'ہوا کی رکاوٹ', meaning: 'The air pushing back as the rocket moves through it.' },
  { en: 'Mass', ur: 'کمیت', meaning: 'How much stuff the rocket is made of.' },
  { en: 'Propellant', ur: 'دھکیلنے والا ایندھن', meaning: 'The fuel and oxygen the engine burns.' },
  { en: 'Stage', ur: 'مرحلہ', meaning: 'A part of the rocket with its own engine, dropped when empty.' },
  { en: 'Δv (delta-v)', ur: 'رفتار میں تبدیلی', meaning: 'How much the rocket can change its speed with the fuel it has.' },
  { en: 'Thrust to weight', ur: 'دھکے اور وزن کا تناسب', meaning: 'Push divided by weight. Above 1 the rocket can rise.' },
  { en: 'Centre of mass', ur: 'مرکزِ کمیت', meaning: 'The point where the rocket would balance.' },
  { en: 'Centre of pressure', ur: 'مرکزِ دباؤ', meaning: 'Where the air pushes on the rocket on average.' },
  { en: 'Stability', ur: 'استحکام', meaning: 'Whether the rocket keeps pointing forward on its own.' },
  { en: 'Prograde', ur: 'حرکت کی سمت', meaning: 'The direction the rocket is moving.' },
  { en: 'High point (apoapsis)', ur: 'بلند ترین نقطہ', meaning: 'The highest point of an orbit.' },
  { en: 'Low point (periapsis)', ur: 'نچلا ترین نقطہ', meaning: 'The lowest point of an orbit.' },
  { en: 'Air pressure on the nose', ur: 'ناک پر ہوا کا دباؤ', meaning: 'How hard the air hits the rocket. Highest about a minute after launch.' },
  { en: 'Compression', ur: 'دباؤ', meaning: 'A load that squashes a part.' },
  { en: 'Bending', ur: 'خم', meaning: 'A load that tries to bend a part sideways.' },
  { en: 'Time warp', ur: 'وقت کی رفتار', meaning: 'Running time faster to wait less.' },
];
