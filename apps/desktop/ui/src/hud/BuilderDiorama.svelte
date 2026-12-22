<script lang="ts">
  /*
    Live builder: the craft rendered in real time on a slowly rotating turntable,
    with part hotspots projected onto the real 3D geometry. Selecting a hotspot
    pins its callout. Stats, part palette and actions are solid chamfered panels.
    Token-driven; motion gated behind prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, studioLights, projView, prefersReduced, type Stage } from './three/stage';

  interface Hot { id: string; name: string; spec: string; anchor: [number, number, number]; off: [number, number]; }
  const hots: Hot[] = [
    { id: 'nose', name: 'PAYLOAD FAIRING', spec: '250 kg to LEO', anchor: [0, 5.3, 0], off: [80, -46] },
    { id: 'tank', name: 'CORE TANK', spec: 'LOX / RP-1', anchor: [0.78, 2.6, 0], off: [150, 10] },
    { id: 'booster', name: 'SIDE BOOSTER', spec: '2x solid, 148 s', anchor: [-1.12, 2.2, 0.2], off: [-150, -20] },
    { id: 'engine', name: 'MAIN ENGINES', spec: '4x gimballed', anchor: [0, 0.4, 0], off: [110, 90] },
    { id: 'orbiter', name: 'CREW ORBITER', spec: '2 seats, cyan canopy', anchor: [0, 3.0, 0.95], off: [-150, 72] },
  ];
  interface Spot { h: Hot; x: number; y: number; cx: number; cy: number; shown: boolean; }
  let spots = $state<Spot[]>(hots.map((h) => ({ h, x: 0, y: 0, cx: 0, cy: 0, shown: false })));
  let active = $state('nose');

  const stats = [
    { k: 'MASS', v: '48.2', u: 't' }, { k: 'THRUST', v: '592', u: 'kN' },
    { k: 'TWR', v: '1.32', u: '' }, { k: 'STAGES', v: '2', u: '' },
  ];
  const bars = [
    { k: 'DELTA-V', pct: 74 }, { k: 'STABILITY', pct: 88 }, { k: 'PART STRESS', pct: 36, warn: true },
  ];
  const palette = ['◣', '▭', '◼', '⬡', '⬢', '▣', '◇', '⬟'];

  let wrap: HTMLDivElement;
  let reduced = false, raf = 0;
  let st: Stage | undefined;
  let craft: THREE.Group;
  const clock = new THREE.Clock();

  function build() {
    reduced = prefersReduced();
    st = createStage(wrap, { fov: 40, camPos: [9, 5.5, 11], target: [0, 2.8, 0], minD: 7, maxD: 22, maxPolar: Math.PI * 0.52, shadows: true, exposure: 1.1 });
    const { scene } = st;
    scene.fog = new THREE.FogExp2(0x0c1220, 0.02);
    studioLights(scene, { shadow: true });

    const floor = new THREE.Mesh(new THREE.CircleGeometry(16, 64), new THREE.MeshStandardMaterial({ color: 0x14171c, roughness: 0.92, metalness: 0.06 }));
    floor.rotation.x = -Math.PI / 2; floor.receiveShadow = true; scene.add(floor);

    // Turntable pad + cyan ring
    const pad = new THREE.Mesh(new THREE.CylinderGeometry(3, 3.3, 0.4, 40), new THREE.MeshStandardMaterial({ color: 0x23282f, roughness: 0.8, metalness: 0.3 }));
    pad.position.y = 0.2; pad.receiveShadow = true; scene.add(pad);
    const ring = new THREE.Mesh(new THREE.RingGeometry(2.7, 2.9, 48), new THREE.MeshBasicMaterial({ color: 0x56b4e9, side: THREE.DoubleSide, transparent: true, opacity: 0.8 }));
    ring.rotation.x = -Math.PI / 2; ring.position.y = 0.41; scene.add(ring);

    // Craft (turntable)
    craft = new THREE.Group(); craft.position.y = 0.4; scene.add(craft);
    const mWhite = new THREE.MeshStandardMaterial({ color: 0xe9edf2, roughness: 0.35, metalness: 0.12 });
    const mOrange = new THREE.MeshStandardMaterial({ color: 0xd55e00, roughness: 0.45, metalness: 0.12 });
    const mSteel = new THREE.MeshStandardMaterial({ color: 0x6b737e, roughness: 0.48, metalness: 0.55 });
    const mDark = new THREE.MeshStandardMaterial({ color: 0x23282f, roughness: 0.8, metalness: 0.25 });
    const mGlow = new THREE.MeshStandardMaterial({ color: 0x56b4e9, emissive: 0x56b4e9, emissiveIntensity: 1.5, roughness: 0.3 });
    const add = (m: THREE.Mesh, x: number, y: number, z: number) => { m.position.set(x, y, z); m.castShadow = true; craft.add(m); return m; };
    add(new THREE.Mesh(new THREE.CylinderGeometry(0.78, 0.84, 4.2, 22), mOrange), 0, 2.6, 0);
    add(new THREE.Mesh(new THREE.ConeGeometry(0.78, 1.3, 22), mOrange), 0, 5.35, 0);
    [-1.12, 1.12].forEach((bx, i) => {
      add(new THREE.Mesh(new THREE.CylinderGeometry(0.36, 0.38, 3.5, 16), i === 0 ? mSteel : mWhite), bx, 2.15, 0.2);
      add(new THREE.Mesh(new THREE.ConeGeometry(0.36, 0.75, 16), i === 0 ? mSteel : mWhite), bx, 4.27, 0.2);
      add(new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.32, 0.42, 12), mDark), bx, 0.24, 0.2);
    });
    const orb = new THREE.Group(); orb.position.set(0, 3.0, 0.95); craft.add(orb);
    add2(orb, new THREE.Mesh(new THREE.CylinderGeometry(0.34, 0.4, 1.9, 14), mWhite), 0, 0, 0);
    add2(orb, new THREE.Mesh(new THREE.ConeGeometry(0.34, 0.75, 14), mWhite), 0, 1.3, 0);
    add2(orb, new THREE.Mesh(new THREE.BoxGeometry(0.3, 0.38, 0.18), mGlow), 0, 0.8, 0.25);
    // engines
    for (let i = 0; i < 4; i++) { const a = (i / 4) * 6.28; add(new THREE.Mesh(new THREE.CylinderGeometry(0.18, 0.28, 0.5, 12), mDark), Math.cos(a) * 0.4, 0.3, Math.sin(a) * 0.4); }

    startLoop();
    function add2(p: THREE.Object3D, m: THREE.Mesh, x: number, y: number, z: number) { m.position.set(x, y, z); m.castShadow = true; p.add(m); }
  }

  function project() {
    if (!st) return;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    spots = spots.map((s) => {
      // anchor rotates with the turntable
      const a = new THREE.Vector3(...s.h.anchor).applyAxisAngle(new THREE.Vector3(0, 1, 0), craft.rotation.y);
      a.y += 0.4;
      const pr = projView(a, st!.camera, W, H);
      const cx = Math.max(12, Math.min(W - 180, pr.x + s.h.off[0]));
      const cy = Math.max(60, Math.min(H - 120, pr.y + s.h.off[1]));
      return { ...s, x: pr.x, y: pr.y, cx, cy, shown: pr.visible };
    });
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      if (!reduced) craft.rotation.y += dt * 0.25;
      st!.controls.update();
      st!.renderer.render(st!.scene, st!.camera);
      project();
    };
    tick();
  }

  onMount(() => {
    build();
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  });
  function onResize() { st?.resize(); }
  onDestroy(() => { cancelAnimationFrame(raf); st?.dispose(); });
</script>

<div class="stage">
  <div class="viewport" bind:this={wrap}></div>

  <svg class="leaders" aria-hidden="true">
    {#each spots as s (s.h.id)}
      {#if s.shown}
        <line x1={s.x} y1={s.y} x2={s.cx + (s.h.off[0] >= 0 ? 0 : 150)} y2={s.cy + 12} stroke="rgba(255,255,255,0.6)" stroke-width="1" />
        <circle cx={s.x} cy={s.y} r={active === s.h.id ? 5 : 3.5} fill={active === s.h.id ? 'var(--accent-sky-blue)' : 'none'} stroke="var(--accent-sky-blue)" stroke-width="1.5" />
      {/if}
    {/each}
  </svg>

  {#each spots as s (s.h.id)}
    <button class={['spot', { hidden: !s.shown, on: active === s.h.id }]} style="left:{s.cx}px; top:{s.cy}px" onclick={() => (active = s.h.id)} type="button">
      <span class="sn">{s.h.name}</span>
      <span class="ss">{s.h.spec}</span>
    </button>
  {/each}

  <header class="ident">
    <h2>ORBITER 01</h2>
    <div class="sub"><span>BUILD</span><span>JAIUM-CLASS</span><span>MEDIUM LIFT</span></div>
  </header>

  <nav class="palette">
    {#each palette as glyph, i}
      <button class={['pbtn', { on: i === 2 }]} type="button" aria-label="part {i + 1}">{glyph}</button>
    {/each}
  </nav>

  <aside class="panel stats">
    <div class="ph"><i></i>SHIP STATISTICS</div>
    <div class="grid">
      {#each stats as s}
        <div class="st"><span>{s.k}</span><b>{s.v}<small>{s.u}</small></b></div>
      {/each}
    </div>
    {#each bars as b}
      <div class="bar">
        <div class="bl"><span>{b.k}</span><span>{b.pct}%</span></div>
        <div class="track"><i class={b.warn ? 'warn' : ''} style="width:{b.pct}%"></i></div>
      </div>
    {/each}
    <div class="cost"><span>BUILD COST</span><b>785 cr</b><span>PARTS</span><b>13</b></div>
  </aside>

  <footer class="actions">
    <button class="act" type="button">CLOSE</button>
    <button class="act" type="button">BLUEPRINT</button>
    <button class="act primary" type="button">BUILD</button>
  </footer>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; background: radial-gradient(circle at 50% 42%, #142232 0%, #0a131d 50%, #05080d 100%); font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #eaf6ff); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .leaders { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }

  .spot { position: absolute; z-index: 12; display: flex; flex-direction: column; gap: 1px; padding: 5px 8px; text-align: left; cursor: pointer;
    background: rgba(8, 17, 26, 0.72); border: 1px solid rgba(120, 150, 190, 0.26); font: inherit; color: inherit; white-space: nowrap; }
  .spot.hidden { display: none; }
  .spot.on { border-color: var(--accent-sky-blue, #56b4e9); background: rgba(16, 32, 48, 0.9); }
  .sn { font-family: var(--font-mono, monospace); font-size: 10px; font-weight: 700; letter-spacing: 0.1em; color: #fff; }
  .ss { font-family: var(--font-mono, monospace); font-size: 8.5px; color: var(--accent-sky-blue, #56b4e9); }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em; color: var(--text-secondary, #7f9bb0); }

  .palette { position: absolute; top: 16px; left: 50%; transform: translateX(-50%); z-index: 14; display: flex; gap: 6px; padding: 7px 9px; background: rgba(7, 12, 21, 0.86); border: 1px solid rgba(120, 150, 190, 0.22); }
  .pbtn { width: 34px; height: 34px; display: grid; place-items: center; background: rgba(20, 28, 40, 0.6); border: 1px solid rgba(120, 150, 190, 0.2); color: var(--text-secondary, #9bb0c4); font-size: 15px; cursor: pointer; }
  .pbtn.on { border-color: var(--accent-sky-blue, #56b4e9); color: #fff; }

  .panel { position: absolute; z-index: 14; background: rgba(7, 12, 21, 0.86); border: 1px solid rgba(120, 150, 190, 0.22); clip-path: polygon(0 0, calc(100% - 12px) 0, 100% 12px, 100% 100%, 12px 100%, 0 calc(100% - 12px)); }
  .stats { right: 22px; top: 92px; width: 234px; padding: 13px; }
  .ph { display: flex; align-items: center; gap: 8px; font-family: var(--font-mono, monospace); font-size: 10px; font-weight: 700; letter-spacing: 0.16em; color: var(--text-secondary, #c9d3e2); margin-bottom: 11px; }
  .ph i { width: 16px; height: 2px; background: var(--accent-sky-blue, #56b4e9); }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px 14px; margin-bottom: 13px; }
  .st { display: flex; flex-direction: column; gap: 1px; }
  .st span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .st b { font-family: var(--font-mono, monospace); font-size: 19px; font-weight: 700; color: #fff; }
  .st b small { font-size: 10px; font-weight: 400; margin-left: 2px; color: var(--text-secondary, #9bb0c4); }
  .bar { margin-bottom: 9px; }
  .bl { display: flex; justify-content: space-between; font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.08em; color: var(--text-secondary, #9bb0c4); margin-bottom: 3px; }
  .track { height: 7px; background: rgba(120, 150, 190, 0.16); }
  .track i { display: block; height: 100%; background: var(--accent-sky-blue, #56b4e9); }
  .track i.warn { background: var(--status-warning, #f5b83a); }
  .cost { display: grid; grid-template-columns: 1fr auto; gap: 2px 8px; margin-top: 11px; padding-top: 9px; border-top: 1px solid rgba(120, 150, 190, 0.16); }
  .cost span { font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.08em; color: var(--text-disabled, #7f9bb0); align-self: center; }
  .cost b { font-family: var(--font-mono, monospace); font-size: 13px; color: #fff; text-align: right; }

  .actions { position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; justify-content: center; gap: 12px; padding: 16px; background: linear-gradient(to top, rgba(5, 9, 14, 0.9), transparent); }
  .act { padding: 9px 22px; background: rgba(12, 20, 30, 0.8); border: 1px solid rgba(120, 150, 190, 0.3); color: var(--text-primary, #eaf6ff); font-family: var(--font-mono, monospace); font-size: 11px; letter-spacing: 0.12em; cursor: pointer; clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 8px, 100% 100%, 8px 100%, 0 calc(100% - 8px)); }
  .act.primary { border-color: var(--accent-sky-blue, #56b4e9); color: #fff; background: rgba(20, 50, 74, 0.7); }
</style>
