import { defineConfig } from '@playwright/test';

// Visual tests for the glass kit: the gallery page over the six HUD test
// frames, in English and Urdu. A screenshot that changes fails until the new
// one is approved with `npm run test:visual:approve`.
export default defineConfig({
  testDir: 'tests/visual',
  outputDir: 'test-results',
  snapshotPathTemplate: '{testDir}/baselines/{arg}{ext}',
  fullyParallel: true,
  reporter: [['list']],
  use: {
    baseURL: 'http://localhost:4174',
    viewport: { width: 1280, height: 720 },
    deviceScaleFactor: 1,
    trace: 'off',
  },
  expect: {
    // Text edges are anti-aliased a little differently on each machine (about
    // 0.6 % of pixels between this repo's baselines and the CI runner). Up to
    // 1 % is allowed; a moved panel or a changed colour changes far more. The
    // words themselves are checked exactly by a text snapshot.
    toHaveScreenshot: { maxDiffPixelRatio: 0.01, threshold: 0.2, animations: 'disabled', caret: 'hide' },
  },
  webServer: {
    command: 'npx vite build --mode gallery && npx vite preview --mode gallery --port 4174 --strictPort',
    port: 4174,
    reuseExistingServer: false,
    timeout: 120_000,
  },
});
