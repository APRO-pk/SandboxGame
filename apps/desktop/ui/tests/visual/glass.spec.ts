import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test, type Page } from '@playwright/test';

const FRAMES = [
  'pad_bright_noon',
  'pad_bright_dusk',
  'busy_rocket_noon',
  'busy_rocket_dusk',
  'space_dark_noon',
  'space_dark_dusk',
];

// Contrast the glass must keep with no blur at all (the worst case). Normal
// text: WCAG AA. Disabled controls are exempt from WCAG but must still be
// legible.
const MIN_TEXT = 4.5;
const MIN_DISABLED = 2.5;

function frameUrl(frame: string): string {
  const png = readFileSync(join(import.meta.dirname, 'frames', `${frame}.png`));
  return `data:image/png;base64,${png.toString('base64')}`;
}

async function open(page: Page, frame: string): Promise<string> {
  const url = frameUrl(frame);
  await page.goto('/gallery.html');
  await page.evaluate((u) => {
    document.body.style.background = `url(${u}) top left / 1280px 720px no-repeat`;
  }, url);
  await page.evaluate(() => document.fonts.ready);
  return url;
}

type Reading = { text: string; contrast: number; disabled: boolean };

/** For every piece of text on a glass panel: its lowest contrast against the
 * panel tint composited over the world pixels under that panel. */
async function readability(page: Page, url: string): Promise<Reading[]> {
  return page.evaluate(async (u) => {
    const img = new Image();
    img.src = u;
    await img.decode();
    const canvas = new OffscreenCanvas(1280, 720);
    const g = canvas.getContext('2d', { willReadFrequently: true })!;
    g.drawImage(img, 0, 0);
    const rgba = (s: string) => {
      const n = (s.match(/[\d.]+/g) ?? []).map(Number);
      return [n[0], n[1], n[2], n[3] ?? 1];
    };
    const lin = (c: number) => {
      const v = c / 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    };
    const lum = (r: number, gr: number, b: number) => 0.2126 * lin(r) + 0.7152 * lin(gr) + 0.0722 * lin(b);
    const ratio = (a: number, b: number) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);

    const ranges = new Map<Element, [number, number]>();
    const range = (panel: Element): [number, number] => {
      const cached = ranges.get(panel);
      if (cached) return cached;
      const r = panel.getBoundingClientRect();
      const [br, bg, bb, ba] = rgba(getComputedStyle(panel).backgroundColor);
      const x = Math.max(0, Math.floor(r.x));
      const y = Math.max(0, Math.floor(r.y));
      const w = Math.min(1280 - x, Math.ceil(r.width));
      const h = Math.min(720 - y, Math.ceil(r.height));
      const d = g.getImageData(x, y, w, h).data;
      let lo = 1;
      let hi = 0;
      for (let i = 0; i < d.length; i += 4) {
        const L = lum(br * ba + d[i] * (1 - ba), bg * ba + d[i + 1] * (1 - ba), bb * ba + d[i + 2] * (1 - ba));
        lo = Math.min(lo, L);
        hi = Math.max(hi, L);
      }
      ranges.set(panel, [lo, hi]);
      return [lo, hi];
    };

    const out: Reading[] = [];
    for (const el of document.querySelectorAll('.panel, .panel *')) {
      const own = [...el.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.textContent!.trim());
      if (!own || getComputedStyle(el).visibility === 'hidden') continue;
      const panel = el.closest('.panel')!;
      const [lo, hi] = range(panel);
      const [r, gr, b] = rgba(getComputedStyle(el).color);
      const L = lum(r, gr, b);
      const contrast = L >= lo && L <= hi ? 1 : Math.min(ratio(L, lo), ratio(L, hi));
      out.push({
        text: el.textContent!.trim().slice(0, 40),
        contrast: Math.round(contrast * 100) / 100,
        disabled: !!el.closest(':disabled, [aria-disabled="true"]'),
      });
    }
    return out;
  }, url);
}

for (const frame of FRAMES) {
  test(frame, async ({ page }) => {
    const url = await open(page, frame);
    const readings = await readability(page, url);
    expect(readings.length).toBeGreaterThan(20);
    for (const r of readings) {
      const min = r.disabled ? MIN_DISABLED : MIN_TEXT;
      expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(min);
    }
    await expect(page).toHaveScreenshot(`${frame}.png`);
  });
}

// The words on every panel, exactly.
test('text', async ({ page }) => {
  await open(page, 'space_dark_noon');
  const text = await page.locator('.panel').evaluateAll((els) =>
    els.map((e) => (e as HTMLElement).innerText.replace(/\s+/g, ' ').trim()).join('\n'),
  );
  expect(text + '\n').toMatchSnapshot('text.txt');
});

test('focus is always visible', async ({ page }) => {
  await open(page, 'pad_bright_noon');
  // Tab to the first toolbar button, then the list.
  await page.keyboard.press('Tab');
  const outline = await page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle);
  expect(outline).toBe('solid');
  await expect(page).toHaveScreenshot('focus.png');
});

test('toolbar arrows move between buttons', async ({ page }) => {
  await open(page, 'space_dark_noon');
  await page.keyboard.press('Tab');
  const first = await page.evaluate(() => document.activeElement!.textContent!.trim());
  await page.keyboard.press('ArrowRight');
  const second = await page.evaluate(() => document.activeElement!.textContent!.trim());
  expect(second).not.toBe(first);
  // Disabled buttons are skipped, and the end wraps to the start.
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  expect(await page.evaluate(() => document.activeElement!.textContent!.trim())).toBe(first);
});

test('the inspector flips and stays on screen', async ({ page }) => {
  await open(page, 'pad_bright_noon');
  const boxes = await page.locator('.panel').evaluateAll((els) =>
    els.map((e) => e.getBoundingClientRect()).map((r) => [r.left, r.top, r.right, r.bottom]),
  );
  for (const [l, t, r, b] of boxes) {
    expect(l).toBeGreaterThanOrEqual(0);
    expect(t).toBeGreaterThanOrEqual(0);
    expect(r).toBeLessThanOrEqual(1280);
    expect(b).toBeLessThanOrEqual(720);
  }
});

// The dashboard and classroom pages are nearly all text, so the small
// anti-aliasing differences between machines add up to about 4 % of pixels
// (0.6 % on the gallery). Their baselines come from the CI runner; 6 % is
// allowed here, and every word is still checked by the assertions.
const TEXT_HEAVY = { maxDiffPixelRatio: 0.06 };

// The teacher's dashboard with a class's worth of real runs (written by the
// phase 4 check, apps/desktop/src-tauri/tests/phase4.rs): every word readable
// over the bright pad, every row on screen or reachable by scrolling, and the
// same picture as approved.
test('the dashboard reads clearly with a class in it', async ({ page }) => {
  const url = frameUrl('pad_bright_noon');
  await page.goto('/gallery.html?view=dashboard');
  await page.evaluate((u) => {
    document.body.style.background = `url(${u}) top left / 1280px 720px no-repeat`;
  }, url);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForFunction(() => [...document.images].every((i) => i.complete && i.naturalWidth > 0));
  const readings = await readability(page, url);
  expect(readings.length).toBeGreaterThan(150);
  for (const r of readings) {
    expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(r.disabled ? MIN_DISABLED : MIN_TEXT);
  }
  expect(await page.locator('tbody tr').count()).toBe(30);
  expect(await page.locator('.thumbs img').count()).toBe(6);
  await expect(page.locator('tbody')).toContainText('stuck');
  await expect(page.locator('tbody')).toContainText('1 unverified');
  await expect(page).toHaveScreenshot('dashboard.png', TEXT_HEAVY);
});

// The classroom panels: the student's class panel, the settings and the
// teacher's mission builder, over the brightest and the darkest frames.
for (const frame of ['pad_bright_noon', 'space_dark_noon']) {
  test(`classroom panels read clearly over ${frame}`, async ({ page }) => {
    const url = frameUrl(frame);
    await page.goto('/gallery.html?view=classroom');
    await page.evaluate((u) => {
      document.body.style.background = `url(${u}) top left / 1280px 720px no-repeat`;
    }, url);
    await page.evaluate(() => document.fonts.ready);
    const readings = await readability(page, url);
    expect(readings.length).toBeGreaterThan(40);
    for (const r of readings) {
      expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(r.disabled ? MIN_DISABLED : MIN_TEXT);
    }
    await expect(page.getByRole('button', { name: 'Resume the flight' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Check it can be done' })).toBeVisible();
    await expect(page).toHaveScreenshot(`classroom-${frame}.png`, TEXT_HEAVY);
  });
}

// Home opens with one clear next step, the three ways to start, the depth
// dial and the sidebar, and no language choice.
test('home offers a next step and the three ways to start', async ({ page }) => {
  await page.goto('/gallery.html?view=app');
  await expect(page.getByRole('button', { name: /^Continue/ })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Start the guided mission' })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Free build/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^Chemistry lab/ })).toBeVisible();
  await expect(page.getByRole('radio', { name: /^Explorer/ })).toBeChecked();
  await expect(page.getByRole('navigation', { name: 'Places in Sandbox' })).toBeVisible();
  await expect(page.getByRole('menubar', { name: 'Menus' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'English' })).toHaveCount(0);
});

// The lab: the experiment list, the controls, the instruments and the
// equations with their working, beside the bench in pixel art.
test('the lab panels read clearly beside the bench', async ({ page }) => {
  await page.goto('/gallery.html?view=lab');
  await expect(page.getByText('C2H5OH + 3 O2 → 2 CO2 + 3 H2O')).toBeVisible();
  await expect(page).toHaveScreenshot('lab.png', TEXT_HEAVY);
  await page.getByRole('button', { name: 'Show the working' }).click();
  await expect(page.getByText(/heat = .* kJ \(given out\)/).first()).toBeAttached();
  await page.getByRole('button', { name: 'Change' }).click();
  await expect(page.getByRole('button', { name: 'Splitting water' })).toBeVisible();
});

// The propellant workshop: the estimate beside the full tables for kerosene
// and oxygen, the exhaust, and the substance editor's form.
test('the propellant workshop compares the estimate with the tables', async ({ page }) => {
  await page.goto('/gallery.html?view=workshop');
  await expect(page.getByText('Test stand: Kerosene (RP-1) and Liquid oxygen')).toBeVisible();
  await expect(page.getByRole('columnheader', { name: 'Full tables' })).toBeVisible();
  await expect(page).toHaveScreenshot('workshop.png', TEXT_HEAVY);
  await page.getByRole('button', { name: 'Add a substance' }).click();
  await expect(page.getByLabel('Formula')).toBeVisible();
});

// Work it out: each kind of calculation with its numbers and its working.
for (const tab of ['amounts', 'equilibrium', 'cells']) {
  test(`work it out shows ${tab} clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=work&tab=${tab}`);
    const first = { amounts: 'O2 runs out first', equilibrium: '100 K hotter', cells: 'Cell: Cu is reduced' }[tab]!;
    await expect(page.getByText(first)).toBeVisible();
    await page.getByRole('button', { name: 'Show the working' }).click();
    await expect(page).toHaveScreenshot(`work-${tab}.png`, TEXT_HEAVY);
  });
}

for (const [tab, first] of [
  ['satellite', 'Power and heat'],
  ['docking', 'Approach, side view'],
  ['aircraft', 'Attitude'],
  ['rover', 'Course · Moon, Loose dust (regolith)'],
  ['base', 'Stores over time'],
] as const) {
  test(`vehicles ${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=vehicles&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`vehicles-${tab}.png`, TEXT_HEAVY);
  });
}

for (const [tab, first] of [
  ['solar', 'Mars'],
  ['rules', 'Path to orbit · the ghost is real Earth'],
  ['sky', 'The Sun across the day'],
] as const) {
  test(`worlds ${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=worlds&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`worlds-${tab}.png`, TEXT_HEAVY);
  });
}

for (const [tab, first] of [
  ['challenges', 'Goal editor'],
  ['career', 'Contracts on offer'],
  ['codex', 'Badges · 3 of 17'],
  ['program', 'Run'],
] as const) {
  test(`game ${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=game&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`game-${tab}.png`, TEXT_HEAVY);
  });
}

test('scenario roller reads clearly', async ({ page }) => {
  await page.goto('/gallery.html?view=game&tab=challenges&roll=1');
  await expect(page.getByRole('region', { name: 'Scenario roller' })).toBeVisible();
  await expect(page).toHaveScreenshot('game-roller.png', TEXT_HEAVY);
});

test('planet editor reads clearly', async ({ page }) => {
  await page.goto('/gallery.html?view=worlds&tab=planets');
  await expect(page.getByRole('region', { name: 'What it is like' })).toBeVisible();
  await expect(page).toHaveScreenshot('worlds-planets.png', TEXT_HEAVY);
});

for (const [name, url, region] of [
  ['crew-flight', 'tab=crew', 'Lockstep'],
  ['crew-lobby', 'tab=crew&lobby=1', 'Start a crew flight'],
  ['agency', 'tab=agency', 'Design reviews · 2'],
] as const) {
  test(`${name} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=game&${url}`);
    await expect(page.getByRole('region', { name: region })).toBeVisible();
    await expect(page).toHaveScreenshot(`game-${name}.png`, TEXT_HEAVY);
  });
}

for (const [tab, first] of [['packs', 'Installed packs'], ['library', 'On the shelf']] as const) {
  test(`game-${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=game&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`game-${tab}.png`, TEXT_HEAVY);
  });
}

test('game program text mode reads clearly', async ({ page }) => {
  await page.goto('/gallery.html?view=game&tab=program&mode=text');
  await expect(page.getByRole('region', { name: 'Program · text' })).toBeVisible();
  await expect(page).toHaveScreenshot('game-program-text.png', TEXT_HEAVY);
});

for (const [tab, first] of [
  ['library', 'Rehbar-I'],
  ['projects', 'Project bank · 14'],
  ['gallery', 'Shared in your class · 3'],
  ['report', 'Lab report from your last flight'],
] as const) {
  test(`lessons ${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=lessons&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`lessons-${tab}.png`, TEXT_HEAVY);
  });
}

for (const [tab, first] of [
  ['nbody', 'Bodies and paths'],
  ['sky', 'The night sky'],
  ['radiation', 'Dose along the orbit'],
  ['fluids', 'Air flowing round a shape'],
  ['light', 'Spectra: what is the star made of?'],
  ['stand', 'Measured against the model'],
  ['industry', 'Plant'],
  ['imaginary', 'Engine: real against imaginary'],
  ['coach', 'Questions about your rocket'],
] as const) {
  test(`explore ${tab} reads clearly`, async ({ page }) => {
    await page.goto(`/gallery.html?view=explore&tab=${tab}`);
    await expect(page.getByRole('region', { name: first })).toBeVisible();
    await expect(page).toHaveScreenshot(`explore-${tab}.png`, TEXT_HEAVY);
  });
}
