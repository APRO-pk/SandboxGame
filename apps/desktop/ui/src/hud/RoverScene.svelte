<script lang="ts">
  /*
    Live rover/lander ground scene: a vehicle on displaced Martian terrain at dusk,
    with selection brackets projected from the craft's 3D bounding box each frame.
    Action rail, context menu, mini-map and camera dial are HUD chrome.
    Token-driven; motion gated behind prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, projView, prefersReduced, type Stage } from './three/stage';

  const menu = [
    { k: 'GO HERE', on: false }, { k: 'ANALYSE', on: true }, { k: 'ZOOM', on: false }, { k: 'GRAB', on: false },
  ];
  const rail = ['◐', '▣', '◉'];
  const readout = [
    { k: 'ENERGY', v: '250', u: 'km' }, { k: 'HUMIDITY', v: '75', u: '%' }, { k: 'TEMP', v: '17', u: '°C' },
    { k: 'PRESSURE', v: '12.49', u: 'kPa' }, { k: 'SIGNAL DELAY', v: '4m 34s', u: '', warn: true },
  ];

  let wrap: HTMLDivElement;
  let reduced = false, raf = 0;
  let st: Stage | undefined;
  let vehicle: THREE.Group;
  let heading = $state(212);
  let bbox = $state({ x: 0, y: 0, w: 0, h: 0, shown: false });
  const clock = new THREE.Clock();
  const corners: THREE.Vector3[] = [];

  function build() {
    reduced = prefersReduced();
    st = createStage(wrap, { fov: 42, camPos: [7, 4.2, 9], target: [0, 1.4, 0], minD: 6, maxD: 18, maxPolar: Math.PI * 0.49, shadows: true, exposure: 1.15, far: 500 });
    const { scene } = st;
    scene.fog = new THREE.FogExp2(0x241a1a, 0.02);

    // Dusk lighting: warm low key + cool fill
    scene.add(new THREE.AmbientLight(0xd9855c, 0.5));
    const key = new THREE.DirectionalLight(0xffd2a0, 1.5);
    key.position.set(-14, 9, -8); key.castShadow = true;
    key.shadow.mapSize.set(2048, 2048);
    key.shadow.camera.near = 1; key.shadow.camera.far = 60;
    const d = 16; key.shadow.camera.left = -d; key.shadow.camera.right = d; key.shadow.camera.top = d; key.shadow.camera.bottom = -d;
    key.shadow.bias = -0.0006; scene.add(key);
    const fill = new THREE.DirectionalLight(0x6da8ff, 0.4); fill.position.set(12, 8, 10); scene.add(fill);

    // Martian terrain (displaced plane)
    const geo = new THREE.PlaneGeometry(120, 120, 80, 80);
    const pos = geo.attributes.position as THREE.BufferAttribute;
    for (let i = 0; i < pos.count; i++) {
      const x = pos.getX(i), y = pos.getY(i);
      const d2 = Math.hypot(x, y);
      const h = Math.sin(x * 0.12) * Math.cos(y * 0.1) * 1.1 + Math.sin(x * 0.4 + y * 0.3) * 0.3 + Math.max(0, (d2 - 14)) * 0.12;
      pos.setZ(i, d2 < 5 ? 0 : h);
    }
    geo.computeVertexNormals();
    const terrain = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ color: 0x8a5a36, roughness: 0.98, metalness: 0.02, flatShading: true }));
    terrain.rotation.x = -Math.PI / 2; terrain.receiveShadow = true; scene.add(terrain);

    // Vehicle: a lander
    vehicle = new THREE.Group(); scene.add(vehicle);
    const mWhite = new THREE.MeshStandardMaterial({ color: 0xe9edf2, roughness: 0.4, metalness: 0.15 });
    const mDark = new THREE.MeshStandardMaterial({ color: 0x23282f, roughness: 0.7, metalness: 0.3 });
    const mGlow = new THREE.MeshStandardMaterial({ color: 0x56b4e9, emissive: 0x56b4e9, emissiveIntensity: 1.3, roughness: 0.3 });
    const addV = (m: THREE.Mesh, x: number, y: number, z: number) => { m.position.set(x, y, z); m.castShadow = true; vehicle.add(m); return m; };
    addV(new THREE.Mesh(new THREE.CylinderGeometry(0.85, 1.0, 2.0, 16), mWhite), 0, 1.5, 0);
    addV(new THREE.Mesh(new THREE.ConeGeometry(0.85, 1.3, 16), mWhite), 0, 3.15, 0);
    addV(new THREE.Mesh(new THREE.BoxGeometry(0.6, 0.5, 0.2), mGlow), 0, 2.0, 0.78);
    addV(new THREE.Mesh(new THREE.CylinderGeometry(0.4, 0.6, 0.5, 12), mDark), 0, 0.4, 0);
    // legs
    for (let i = 0; i < 4; i++) {
      const a = (i / 4) * 6.28 + 0.78;
      const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.08, 1.6, 6), mDark);
      leg.position.set(Math.cos(a) * 1.1, 0.7, Math.sin(a) * 1.1); leg.rotation.z = Math.cos(a) * 0.4; leg.rotation.x = -Math.sin(a) * 0.4;
      leg.castShadow = true; vehicle.add(leg);
      const foot = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.22, 0.1, 10), mDark);
      foot.position.set(Math.cos(a) * 1.5, 0.05, Math.sin(a) * 1.5); vehicle.add(foot);
    }
    // small distant figures for scale, set back behind the lander
    [[-4.6, -3.4], [-5.3, -3.0], [-4.0, -3.9]].forEach(([x, z]) => {
      const f = new THREE.Mesh(new THREE.CapsuleGeometry(0.09, 0.3, 4, 8), mDark);
      f.position.set(x, 0.35, z); f.castShadow = true; scene.add(f);
    });

    // Bounding-box corners for selection brackets
    const bb = new THREE.Box3().setFromObject(vehicle);
    for (const xx of [bb.min.x, bb.max.x]) for (const yy of [bb.min.y, bb.max.y]) for (const zz of [bb.min.z, bb.max.z]) corners.push(new THREE.Vector3(xx, yy, zz));

    startLoop();
  }

  function updateBrackets() {
    if (!st) return;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity, any = false;
    for (const c of corners) {
      const p = projView(c, st.camera, W, H);
      if (!p.visible) continue;
      any = true;
      minX = Math.min(minX, p.x); minY = Math.min(minY, p.y); maxX = Math.max(maxX, p.x); maxY = Math.max(maxY, p.y);
    }
    if (any) {
      const pad = 14;
      bbox = { x: minX - pad, y: minY - pad, w: (maxX - minX) + pad * 2, h: (maxY - minY) + pad * 2, shown: true };
    } else bbox = { ...bbox, shown: false };
    // camera heading readout
    const az = Math.atan2(st.camera.position.x - st.controls.target.x, st.camera.position.z - st.controls.target.z);
    heading = Math.round(((az * 180) / Math.PI + 360) % 360);
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      st!.controls.update();
      st!.renderer.render(st!.scene, st!.camera);
      updateBrackets();
    };
    tick();
    void clock;
    void reduced;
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

  <!-- Selection brackets -->
  {#if bbox.shown}
    <svg class="brk" style="left:{bbox.x}px; top:{bbox.y}px; width:{bbox.w}px; height:{bbox.h}px" viewBox="0 0 {bbox.w} {bbox.h}" aria-hidden="true">
      <path d="M0 16 V0 H16" /><path d="M{bbox.w - 16} 0 H{bbox.w} V16" />
      <path d="M{bbox.w} {bbox.h - 16} V{bbox.h} H{bbox.w - 16}" /><path d="M16 {bbox.h} H0 V{bbox.h - 16}" />
    </svg>
  {/if}

  <!-- Context menu, pinned near the vehicle -->
  <div class="ctx" style="left:{bbox.x + bbox.w + 16}px; top:{bbox.y + 8}px">
    <div class="ctitle">PROJECT DAEDALUS</div>
    <div class="cdesc">British interstellar lander</div>
    {#each menu as m}
      <button class={['citem', { on: m.on }]} type="button">{m.k}</button>
    {/each}
  </div>

  <header class="ident">
    <h2>DAEDALUS</h2>
    <div class="sub"><span>ROVER</span><span>SECTOR 4</span><span>SOL 128</span></div>
  </header>

  <!-- Left action rail -->
  <nav class="railc">
    {#each rail as g}
      <button class="rbtn" type="button">{g}</button>
    {/each}
  </nav>

  <!-- Mini-map -->
  <div class="minimap">
    <div class="mm-dot"></div>
    <span>MAP YOUR JOURNEY</span>
  </div>

  <!-- Camera heading dial -->
  <div class="dial">
    <svg viewBox="0 0 100 100" aria-hidden="true">
      <circle cx="50" cy="50" r="44" class="d-ring" />
      {#each Array(12) as _, i}
        <line x1="50" y1="8" x2="50" y2="14" class="d-tick" transform="rotate({i * 30} 50 50)" />
      {/each}
      <line x1="50" y1="50" x2="50" y2="14" class="d-needle" transform="rotate({heading} 50 50)" />
    </svg>
    <b>{heading}</b><span>CAMERA</span>
  </div>

  <footer class="band">
    {#each readout as r}
      <div class="r"><span>{r.k}</span><b class={r.warn ? 'warn' : ''}>{r.v}<small>{r.u}</small></b></div>
    {/each}
    <div class="hint">drag to orbit</div>
  </footer>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; background: linear-gradient(to bottom, #d9a06a 0%, #b4745a 34%, #6e4a44 62%, #2e2024 100%); font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #f4ece4); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }

  .brk { position: absolute; z-index: 11; pointer-events: none; overflow: visible; }
  .brk path { fill: none; stroke: #fff; stroke-width: 2; opacity: 0.9; }

  .ctx { position: absolute; z-index: 13; width: 170px; }
  .ctitle { font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 14px; font-weight: 700; letter-spacing: 0.08em; color: #fff; text-shadow: 0 1px 4px rgba(0,0,0,0.6); }
  .cdesc { font-size: 10px; color: rgba(255,255,255,0.82); margin-bottom: 8px; text-shadow: 0 1px 3px rgba(0,0,0,0.6); }
  .citem { display: block; width: 100%; text-align: left; padding: 8px 12px; margin-bottom: 2px; background: rgba(20, 20, 24, 0.72); border: none; color: #fff; font-family: var(--font-mono, monospace); font-size: 11px; letter-spacing: 0.08em; cursor: pointer; }
  .citem.on { background: #f4ece4; color: #1a1a1e; }

  .ident { position: absolute; top: 18px; left: 72px; z-index: 14; }
  .ident h2 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; text-shadow: 0 1px 6px rgba(0,0,0,0.5); }
  .ident .sub { display: flex; gap: 14px; margin-top: 4px; }
  .ident .sub span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em; color: rgba(255,255,255,0.78); }

  .railc { position: absolute; top: 60px; left: 20px; z-index: 14; display: flex; flex-direction: column; gap: 10px; }
  .rbtn { width: 40px; height: 40px; border-radius: 50%; display: grid; place-items: center; background: rgba(20, 20, 24, 0.5); border: 1px solid rgba(255,255,255,0.4); color: #fff; font-size: 16px; cursor: pointer; }

  .minimap { position: absolute; top: 20px; right: 22px; z-index: 14; width: 180px; height: 110px; background: rgba(20, 16, 14, 0.55); border: 1px solid rgba(255,255,255,0.4); display: flex; flex-direction: column; justify-content: space-between; padding: 8px; }
  .mm-dot { width: 10px; height: 10px; border-radius: 50%; background: #fff; align-self: center; margin-top: 28px; box-shadow: 0 0 0 4px rgba(255,255,255,0.25); }
  .minimap span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: rgba(255,255,255,0.85); text-align: center; background: rgba(20,16,14,0.7); padding: 4px; }

  .dial { position: absolute; right: 30px; bottom: 70px; z-index: 14; width: 92px; text-align: center; }
  .dial svg { width: 92px; height: 92px; }
  .d-ring { fill: none; stroke: rgba(255,255,255,0.5); stroke-width: 1.5; }
  .d-tick { stroke: rgba(255,255,255,0.5); stroke-width: 1.5; }
  .d-needle { stroke: #fff; stroke-width: 2.5; }
  .dial b { position: absolute; top: 34px; left: 0; right: 0; font-family: var(--font-mono, monospace); font-size: 22px; font-weight: 700; color: #fff; }
  .dial span { display: block; font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.14em; color: rgba(255,255,255,0.8); margin-top: -6px; }

  .band { position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; align-items: center; gap: 30px; padding: 12px 24px; background: linear-gradient(to top, rgba(28, 18, 16, 0.85), transparent); }
  .band .r { display: flex; flex-direction: column; gap: 1px; }
  .band .r span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: rgba(255,255,255,0.7); }
  .band .r b { font-family: var(--font-mono, monospace); font-size: 17px; font-weight: 600; color: #fff; }
  .band .r b.warn { color: var(--status-warning, #f5b83a); }
  .band .r b small { font-size: 9px; font-weight: 400; margin-left: 2px; color: rgba(255,255,255,0.8); }
  .band .hint { margin-left: auto; font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.1em; color: rgba(255,255,255,0.6); }
</style>
