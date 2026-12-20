// Screenshots of the real HUD over rendered world frames, with the app's
// commands and events mocked from data the Rust side produced. Checks the
// panels with real numbers without a native window. From apps/desktop/ui:
//
//   npm run build
//   cargo run -p sandbox-desktop --example flight_frames -- /tmp/frames
//   cargo run -p sandbox-desktop --example hud_fixtures > /tmp/fixtures.json
//   node scripts/hud-shots.mjs dist /tmp/fixtures.json /tmp/frames /tmp/hud
import { createRequire } from 'node:module';
const { chromium } = createRequire(import.meta.url)('playwright');
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join } from 'node:path';

const [dist, fixFile, frames, out] = process.argv.slice(2);
const fx = JSON.parse(readFileSync(fixFile, 'utf8'));
const types = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.woff2': 'font/woff2', '.json': 'application/json' };
const server = createServer((req, res) => {
  const p = join(dist, decodeURIComponent(req.url.split('?')[0]) === '/' ? 'index.html' : decodeURIComponent(req.url.split('?')[0]));
  try { res.writeHead(200, { 'content-type': types[extname(p)] ?? 'application/octet-stream' }); res.end(readFileSync(p)); }
  catch { res.writeHead(404); res.end(); }
}).listen(4180);

const browser = await chromium.launch();
async function shot(name, frame, setup) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  await page.addInitScript((fx) => {
    const cbs = {}; let next = 1; const listeners = {};
    window.__fx = fx; window.__listeners = listeners; window.__cbs = cbs;
    window.__TAURI_INTERNALS__ = {
      transformCallback: (cb) => { const id = next++; cbs[id] = cb; return id; },
      unregisterCallback: () => {},
      invoke: async (cmd, args) => {
        if (cmd === 'plugin:event|listen') { listeners[args.event] = args.handler; return 1; }
        if (cmd === 'plugin:event|unlisten') return null;
        const a = args?.args;
        switch (cmd) {
          case 'builder': case 'use_template': case 'set_stack': return fx.builder;
          case 'list_crafts': return ['Kerosene orbiter', 'Orbit try 2'];
          case 'set_view': return a;
          case 'series': return { series: a.series, points: a.series === 'load' ? fx.load : fx.altitude };
          case 'launch': case 'set_screen': case 'controls': case 'scrub': return null;
          default: return null;
        }
      },
    };
    window.__emit = (event, payload) => { const id = listeners[event]; if (id) cbs[id]({ event, id: 0, payload }); };
  }, fx);
  await page.goto('http://localhost:4180/');
  const png = readFileSync(join(frames, frame));
  await page.evaluate((u) => { document.body.style.background = `url(${u}) top left / 1280px 720px no-repeat`; }, `data:image/png;base64,${png.toString('base64')}`);
  await page.evaluate(() => document.fonts.ready);
  await setup(page);
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(out, name) });
  await page.close();
}

const emit = (page, ev, payload) => page.evaluate(([e, p]) => window.__emit(e, p), [ev, payload]);
const frameInfo = { anchor: null, anchor_visible: false, selected: null, frame_ms: 16.6, adapter: 'test' };

await shot('1_title.png', '02_build_done.png', async () => {});
await shot('2_builder.png', '02_build_done.png', async (p) => {
  await p.getByRole('button', { name: /Discovery/ }).click();
  await p.getByRole('option', { name: /Long tank/ }).click();
  await p.getByRole('button', { name: 'Hint' }).click().catch(() => {});
});
for (const [name, frame, key, screen] of [
  ['3_climb.png', '04_climb_forces.png', 'climb', 'flight'],
  ['4_map.png', '07_map_plan.png', 'orbit', 'map'],
  ['5_broke.png', '08_break_up.png', 'broke', 'flight'],
]) {
  await shot(name, frame, async (p) => {
    await p.getByRole('button', { name: /Discovery/ }).click();
    await p.getByRole('button', { name: 'Launch' }).click();
    if (screen === 'map') await p.keyboard.press('m');
    for (let i = 0; i < 4; i++) { await emit(p, 'summary', fx[key]); await emit(p, 'frame', frameInfo); await p.waitForTimeout(50); }
    if (key === 'broke') { await p.getByRole('button', { name: 'Hint' }).click(); await p.getByRole('button', { name: 'Another hint' }).click(); }
  });
}
await browser.close();
server.close();
console.log('done');
