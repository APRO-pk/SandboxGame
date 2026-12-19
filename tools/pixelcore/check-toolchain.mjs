#!/usr/bin/env node
// Checks this machine can run pixelcore (the pixel-art skill): Node 22 or later,
// Chrome or Chromium, and optionally ffmpeg. If PIXELCORE_DIR points at the
// skill's folder, it also runs the skill's own scripts/selftest.mjs.
//
//   node tools/pixelcore/check-toolchain.mjs
//   PIXELCORE_DIR=/path/to/pixelcore node tools/pixelcore/check-toolchain.mjs
import { existsSync, readdirSync } from 'node:fs';
import { execFileSync, spawnSync } from 'node:child_process';
import { join } from 'node:path';

let failed = false;
const ok = (m) => console.log(`ok    ${m}`);
const bad = (m) => { console.log(`FAIL  ${m}`); failed = true; };
const note = (m) => console.log(`note  ${m}`);

const major = Number(process.versions.node.split('.')[0]);
major >= 22 ? ok(`Node ${process.versions.node}`) : bad(`Node ${process.versions.node}: pixelcore needs 22 or later`);

function findChrome() {
  const candidates = [
    process.env.CHROME_PATH,
    'C:/Program Files/Google/Chrome/Application/chrome.exe',
    'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe',
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser',
  ].filter(Boolean);
  // Playwright's bundled Chromium, where present.
  for (const base of ['/opt/pw-browsers']) {
    if (!existsSync(base)) continue;
    for (const d of readdirSync(base)) {
      candidates.push(join(base, d, 'chrome-linux', 'chrome'), join(base, d, 'chrome-linux64', 'chrome'));
    }
  }
  return candidates.find((p) => existsSync(p));
}
const chrome = findChrome();
chrome ? ok(`Chrome: ${chrome}`) : bad('Chrome or Chromium not found (set CHROME_PATH)');

try {
  const v = execFileSync('ffmpeg', ['-version'], { encoding: 'utf8' }).split('\n')[0];
  ok(v);
} catch {
  note('ffmpeg not found: optional, needed only to record loops as MP4 or GIF');
}

const dir = process.env.PIXELCORE_DIR;
if (!dir) {
  note('PIXELCORE_DIR not set: the skill folder is not in this repository, so its selftest was not run');
} else if (!existsSync(join(dir, 'scripts', 'selftest.mjs'))) {
  bad(`PIXELCORE_DIR=${dir} has no scripts/selftest.mjs`);
} else {
  const r = spawnSync(process.execPath, [join(dir, 'scripts', 'selftest.mjs')], { stdio: 'inherit' });
  r.status === 0 ? ok('pixelcore selftest') : bad('pixelcore selftest');
}

process.exit(failed ? 1 : 0);
