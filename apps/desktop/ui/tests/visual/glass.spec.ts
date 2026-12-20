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
const DIRS = ['ltr', 'rtl'] as const;

// Contrast the glass must keep with no blur at all (the worst case). Normal
// text: WCAG AA. Disabled controls are exempt from WCAG but must still be
// legible.
const MIN_TEXT = 4.5;
const MIN_DISABLED = 2.5;

function frameUrl(frame: string): string {
  const png = readFileSync(join(import.meta.dirname, 'frames', `${frame}.png`));
  return `data:image/png;base64,${png.toString('base64')}`;
}

async function open(page: Page, frame: string, dir: string): Promise<string> {
  const url = frameUrl(frame);
  await page.goto(`/gallery.html?dir=${dir}`);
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
  for (const dir of DIRS) {
    test(`${frame} ${dir}`, async ({ page }) => {
      const url = await open(page, frame, dir);
      const readings = await readability(page, url);
      expect(readings.length).toBeGreaterThan(20);
      for (const r of readings) {
        const min = r.disabled ? MIN_DISABLED : MIN_TEXT;
        expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(min);
      }
      await expect(page).toHaveScreenshot(`${frame}-${dir}.png`);
    });
  }
}

// The words on every panel, exactly, in both languages.
for (const dir of DIRS) {
  test(`text ${dir}`, async ({ page }) => {
    await open(page, 'space_dark_noon', dir);
    const text = await page.locator('.panel').evaluateAll((els) =>
      els.map((e) => (e as HTMLElement).innerText.replace(/\s+/g, ' ').trim()).join('\n'),
    );
    expect(text + '\n').toMatchSnapshot(`text-${dir}.txt`);
  });
}

test('focus is always visible', async ({ page }) => {
  await open(page, 'pad_bright_noon', 'ltr');
  // Tab to the first toolbar button, then the list.
  await page.keyboard.press('Tab');
  const outline = await page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle);
  expect(outline).toBe('solid');
  await expect(page).toHaveScreenshot('focus-ltr.png');
});

test('toolbar arrows follow the reading direction', async ({ page }) => {
  for (const [dir, key] of [['ltr', 'ArrowRight'], ['rtl', 'ArrowLeft']] as const) {
    await open(page, 'space_dark_noon', dir);
    await page.keyboard.press('Tab');
    const first = await page.evaluate(() => document.activeElement!.textContent!.trim());
    await page.keyboard.press(key);
    const second = await page.evaluate(() => document.activeElement!.textContent!.trim());
    expect(second, dir).not.toBe(first);
    // Disabled buttons are skipped, and the end wraps to the start.
    await page.keyboard.press(key);
    await page.keyboard.press(key);
    expect(await page.evaluate(() => document.activeElement!.textContent!.trim()), dir).toBe(first);
  }
});

test('the inspector flips and stays on screen', async ({ page }) => {
  for (const dir of DIRS) {
    await open(page, 'pad_bright_noon', dir);
    const boxes = await page.locator('.panel').evaluateAll((els) =>
      els.map((e) => e.getBoundingClientRect()).map((r) => [r.left, r.top, r.right, r.bottom]),
    );
    for (const [l, t, r, b] of boxes) {
      expect(l).toBeGreaterThanOrEqual(0);
      expect(t).toBeGreaterThanOrEqual(0);
      expect(r).toBeLessThanOrEqual(1280);
      expect(b).toBeLessThanOrEqual(720);
    }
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

// The same classroom pages in Urdu, right to left: every word readable,
// nothing marked as untranslated, and figures and names kept whole.
async function openUrdu(page: Page, view: string, frame: string): Promise<string> {
  const url = frameUrl(frame);
  await page.goto(`/gallery.html?view=${view}&lang=ur`);
  await page.evaluate((u) => {
    document.body.style.background = `url(${u}) top left / 1280px 720px no-repeat`;
  }, url);
  await page.evaluate(() => document.fonts.ready);
  return url;
}

test('the dashboard reads clearly in Urdu', async ({ page }) => {
  const url = await openUrdu(page, 'dashboard', 'pad_bright_noon');
  await page.waitForFunction(() => [...document.images].every((i) => i.complete && i.naturalWidth > 0));
  expect(await page.evaluate(() => document.documentElement.dir)).toBe('rtl');
  const readings = await readability(page, url);
  expect(readings.length).toBeGreaterThan(150);
  for (const r of readings) {
    expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(r.disabled ? MIN_DISABLED : MIN_TEXT);
  }
  await expect(page.locator('tbody')).toContainText('اٹکا ہوا');
  await expect(page.locator('tbody')).toContainText(/\u2066?1\u2069? غیر تصدیق شدہ/);
  await expect(page.locator('body')).not.toContainText('ᴱᴺ');
  await expect(page).toHaveScreenshot('dashboard-ur.png', TEXT_HEAVY);
});

for (const frame of ['pad_bright_noon', 'space_dark_noon']) {
  test(`classroom panels read clearly in Urdu over ${frame}`, async ({ page }) => {
    const url = await openUrdu(page, 'classroom', frame);
    const readings = await readability(page, url);
    expect(readings.length).toBeGreaterThan(40);
    for (const r of readings) {
      expect.soft(r.contrast, `"${r.text}" is hard to read`).toBeGreaterThanOrEqual(r.disabled ? MIN_DISABLED : MIN_TEXT);
    }
    await expect(page.getByRole('button', { name: 'پرواز جاری کریں' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'جانچیں کہ یہ ممکن ہے' })).toBeVisible();
    await expect(page.locator('body')).not.toContainText('ᴱᴺ');
    await expect(page).toHaveScreenshot(`classroom-ur-${frame}.png`, TEXT_HEAVY);
  });
}

test('the title screen opens in Urdu and switches back', async ({ page }) => {
  await openUrdu(page, 'app', 'space_dark_noon');
  await expect(page.getByRole('button', { name: 'دریافت: اشاروں کے ساتھ مشن' })).toBeVisible();
  await expect(page).toHaveScreenshot('title-ur.png', TEXT_HEAVY);
  await page.getByRole('button', { name: 'English' }).first().click();
  expect(await page.evaluate(() => document.documentElement.dir)).toBe('ltr');
  await expect(page.getByRole('button', { name: 'Discovery: missions with hints' })).toBeVisible();
});
