<!--
  Pixel art for the title screen and the mission card (art bible: pixel art
  is small and fixed). Drawn by code at a whole-number scale, one art pixel
  to N screen pixels, from the shared palette in assets/tokens/colors.json,
  with flat colour and ordered dithering only. With reduced motion (the
  system's setting, or the app's, which sets data-reduced-motion on the
  page) it shows one still frame. `seed` starts each card at its own moment
  of the loop, so a row of mission cards does not move in step.

  - "title": a rocket lifting off the pad through the sky into space, on a
    six-second loop.
  - "orbit": the Earth's edge with a small craft going round it.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import colors from '../../../../../assets/tokens/colors.json';

  let {
    scene = 'title',
    width = 96,
    height = 54,
    scale = 4,
    label,
    seed = 0,
  }: { scene?: 'title' | 'orbit'; width?: number; height?: number; scale?: number; label: string; seed?: number } = $props();

  let canvas: HTMLCanvasElement;
  const R = colors.ramps as Record<string, string[]>;
  // 4×4 Bayer thresholds, 0 to 1.
  const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map((v) => (v + 0.5) / 16);

  function hash(n: number): number {
    const s = Math.sin(n * 127.1) * 43758.5453;
    return s - Math.floor(s);
  }

  function draw(g: CanvasRenderingContext2D, t: number) {
    const px = (x: number, y: number, c: string) => {
      g.fillStyle = c;
      g.fillRect(Math.round(x), Math.round(y), 1, 1);
    };
    const rect = (x: number, y: number, w: number, h: number, c: string) => {
      g.fillStyle = c;
      g.fillRect(Math.round(x), Math.round(y), Math.round(w), Math.round(h));
    };
    // Sky: space at the top dithered down into day sky.
    const bands = [R.space[0], R.space[2], R.space[4], R.sky_day[0], R.sky_day[1], R.sky_day[2], R.sky_day[3]];
    for (let y = 0; y < height; y++) {
      const u = (y / height) * (bands.length - 1);
      for (let x = 0; x < width; x++) {
        const i = Math.floor(u);
        const f = u - i;
        const c = f > BAYER[(y % 4) * 4 + (x % 4)] ? bands[Math.min(i + 1, bands.length - 1)] : bands[i];
        px(x, y, c);
      }
    }
    // Stars in the dark part, twinkling.
    for (let k = 0; k < 24; k++) {
      const x = Math.floor(hash(k) * width);
      const y = Math.floor(hash(k + 50) * height * 0.35);
      if (Math.sin(t * 3 + k) > -0.3) px(x, y, k % 3 ? R.paint_white[2] : R.paint_white[4]);
    }

    if (scene === 'orbit') {
      // The Earth's edge as a big circle below, the craft going round.
      const cx = width / 2;
      const cy = height * 2.1;
      const r = height * 1.55;
      for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
          const d = Math.hypot(x - cx, y - cy);
          if (d < r) px(x, y, d > r - 1.5 ? R.sky_day[3] : d > r - 4 ? R.sky_day[0] : '#2E5C96');
        }
      }
      const a = -Math.PI / 2 + Math.sin(t * 0.6) * 0.9;
      const ox = cx + Math.cos(a) * (r + 7);
      const oy = cy + Math.sin(a) * (r + 7);
      rect(ox - 1, oy - 1, 3, 2, R.paint_white[3]);
      px(ox + 2, oy - 1, R.paint_accent[2]);
      return;
    }

    // Ground and pad.
    const ground = height - 8;
    rect(0, ground, width, 8, R.sand_coast[2]);
    rect(0, ground, width, 1, R.sand_coast[3]);
    const padX = Math.floor(width * 0.55);
    rect(padX - 8, ground - 1, 16, 2, R.ground_pad[2]);
    rect(padX - 11, ground - 22, 2, 22, R.steel[1]);

    // The rocket: still for a second, then rising out of the top.
    const loop = t % 6;
    const rise = loop < 1 ? 0 : (loop - 1) ** 2 * 2.6;
    const top = ground - 17 - rise;
    if (top > -20) {
      rect(padX - 1, top, 3, 3, R.paint_accent[2]); // nose
      px(padX, top - 1, R.paint_accent[3]);
      rect(padX - 1, top + 3, 3, 10, R.paint_white[3]); // body
      rect(padX - 1, top + 8, 3, 1, R.steel[2]); // decoupler
      px(padX - 2, top + 11, R.paint_accent[2]); // fins
      px(padX + 2, top + 11, R.paint_accent[2]);
      px(padX - 2, top + 12, R.paint_accent[2]);
      px(padX + 2, top + 12, R.paint_accent[2]);
      rect(padX - 1, top + 13, 3, 2, R.steel[1]); // engine
      if (loop >= 0.6) {
        // Flame: longer once it is climbing, flickering.
        const len = 3 + Math.min(6, rise * 0.3) + (Math.sin(t * 40) > 0 ? 1 : 0);
        for (let i = 0; i < len; i++) {
          const c = R.plume_kerolox[Math.max(0, 4 - Math.floor((i / len) * 4))];
          const w = i < len * 0.5 ? 3 : 1;
          rect(padX - (w === 3 ? 1 : 0), top + 15 + i, w, 1, c);
        }
      }
      // Dust on the pad at lift-off.
      if (loop > 0.6 && loop < 2.2) {
        for (let k = 0; k < 10; k++) {
          const s = (loop - 0.6) * 6 * hash(k + 9);
          px(padX + (k % 2 ? s : -s), ground - 1 - hash(k) * 2, R.sand_coast[4]);
        }
      }
    }
  }

  onMount(() => {
    const g = canvas.getContext('2d');
    if (!g) return;
    const still = () =>
      window.matchMedia('(prefers-reduced-motion: reduce)').matches ||
      document.documentElement.dataset.reducedMotion === 'true';
    const offset = (seed % 6000) / 1000;
    let raf = 0;
    const start = performance.now();
    const frame = (now: number) => {
      draw(g, still() ? 2.2 : offset + (now - start) / 1000);
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  });
</script>

<div role="img" aria-label={label}>
  <canvas
    bind:this={canvas}
    {width}
    {height}
    aria-hidden="true"
    style="inline-size: {width * scale}px; block-size: {height * scale}px"
  ></canvas>
</div>

<style>
  canvas {
    display: block;
    image-rendering: pixelated;
  }
</style>
