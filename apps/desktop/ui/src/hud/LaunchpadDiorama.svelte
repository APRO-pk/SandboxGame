<script lang="ts">
  /*
    Live launch-complex diorama: a real-time Three.js scene (low-poly, three-point
    studio lighting, ACES tone mapping) composited under the HUD, with telemetry
    callouts projected from 3D anchor points via elbowed leader lines. The whole
    material palette is derived from assets/tokens/colors.json, so it stays on the
    classroom's colour-blind-safe tokens. Decorative motion (auto-orbit, rising
    vent puffs) is gated behind prefers-reduced-motion; the user can always orbit
    by dragging.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

  // --- Palette, straight from the design tokens (hex -> 0x) ---------------
  const C = {
    floor: 0x14171c,      // composite[0]
    charcoal: 0x23282f,   // composite[1]
    slate: 0x363d47,      // composite[2]
    steelDk: 0x4a5059,    // steel[1]
    steel: 0x6b737e,      // steel[2]
    white: 0xe9edf2,      // paint_white[3]
    orange: 0xd55e00,     // paint_accent[2]
    sky: 0x56b4e9,        // accents.sky_blue  (the "cyan" glow)
    amber: 0xe69f00,      // accents.orange
    green: 0x009e73,      // status.good
    plumeCore: 0xfff1c2,  // plume_kerolox[4]
    plumeOuter: 0xc4500e, // plume_kerolox[1]
    puff: 0xb3c0d0,       // aluminium[3]
    ambient: 0xa2c8ea,    // sky_day[3]
    keyLight: 0xfff4e6,
  };

  type Status = 'good' | 'warning' | 'off';
  interface Facility {
    id: string; code: string; name: string; status: Status;
    val: string; unit: string; metric: string; coords: string;
    anchor: [number, number, number]; offset: [number, number];
  }
  const facilities: Facility[] = [
    { id: 'pad', code: 'PAD# 01', name: 'HEAVY LIFT', status: 'good', val: '96', unit: '%', metric: 'PROP',
      coords: '28.5°N 80.6°W', anchor: [0.2, 5.6, 0.2], offset: [228, -30] },
    { id: 'tower', code: 'TOWER# 17', name: 'FLIGHT CONTROL', status: 'good', val: '64', unit: 'Gb/s', metric: 'DATA',
      coords: '28.6°N 80.6°W', anchor: [-2.3, 7.4, -2.0], offset: [-250, -60] },
    { id: 'silo', code: 'SILO# 03', name: 'CRYO PROPELLANT', status: 'warning', val: '71', unit: '%', metric: 'LOX',
      coords: '28.5°N 80.7°W', anchor: [4.5, 2.4, -2.4], offset: [206, 30] },
    { id: 'land', code: 'LAND# 09', name: 'RETURN PAD', status: 'good', val: 'CLR', unit: '', metric: 'GND',
      coords: '28.4°N 80.5°W', anchor: [3.3, 1.1, 3.4], offset: [-250, 60] },
  ];

  interface Label { f: Facility; sx: number; sy: number; cx: number; cy: number; shown: boolean; bars: number[]; }
  let labels = $state<Label[]>(
    facilities.map((f) => ({ f, sx: 0, sy: 0, cx: 0, cy: 0, shown: false, bars: [10, 15, 8, 14, 11] }))
  );

  let wrap: HTMLDivElement;
  let reduced = false;
  let raf = 0;
  let barTimer: ReturnType<typeof setInterval> | undefined;
  let renderer: THREE.WebGLRenderer | undefined;
  let scene: THREE.Scene, camera: THREE.PerspectiveCamera, controls: OrbitControls;
  const clock = new THREE.Clock();
  const vents: THREE.Mesh[] = [];
  let ro: ResizeObserver | undefined;

  const box = (w: number, h: number, d: number, mat: THREE.Material) =>
    new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat);

  function build() {
    const W = wrap.clientWidth, H = wrap.clientHeight;
    scene = new THREE.Scene();
    scene.fog = new THREE.FogExp2(0x0c1220, 0.012); // space[2]

    camera = new THREE.PerspectiveCamera(40, W / H, 0.1, 300);
    camera.position.set(17.5, 14.2, 18.5);

    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setSize(W, H);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.1;
    wrap.appendChild(renderer.domElement);

    controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.06;
    controls.maxPolarAngle = Math.PI * 0.47;
    controls.minDistance = 8;
    controls.maxDistance = 38;
    controls.target.set(0.3, 2.4, 0.3);
    controls.autoRotate = !reduced;
    controls.autoRotateSpeed = 0.5;

    // --- Lighting: three-point studio + accents -------------------------
    scene.add(new THREE.AmbientLight(C.ambient, 0.55));
    const key = new THREE.DirectionalLight(C.keyLight, 1.3);
    key.position.set(16, 26, 14);
    key.castShadow = true;
    key.shadow.mapSize.set(2048, 2048);
    key.shadow.camera.near = 2; key.shadow.camera.far = 70;
    const d = 18;
    key.shadow.camera.left = -d; key.shadow.camera.right = d;
    key.shadow.camera.top = d; key.shadow.camera.bottom = -d;
    key.shadow.bias = -0.0006;
    scene.add(key);
    const fill = new THREE.DirectionalLight(C.sky, 0.42);
    fill.position.set(-18, 12, 10); scene.add(fill);
    const rim = new THREE.DirectionalLight(C.sky, 0.5);
    rim.position.set(-12, 14, -18); scene.add(rim);
    const cab = new THREE.PointLight(C.sky, 1.3, 18);
    cab.position.set(-2.3, 7.1, -2.0); scene.add(cab);

    // --- Shadow-catcher floor ------------------------------------------
    const floor = new THREE.Mesh(
      new THREE.CircleGeometry(44, 64),
      new THREE.MeshStandardMaterial({ color: C.floor, roughness: 0.92, metalness: 0.06 })
    );
    floor.rotation.x = -Math.PI / 2; floor.position.y = -0.02; floor.receiveShadow = true;
    scene.add(floor);

    buildDiorama();
    startLoop();
  }

  function buildDiorama() {
    const g = new THREE.Group(); scene.add(g);
    const mSlate = new THREE.MeshStandardMaterial({ color: C.slate, roughness: 0.72, metalness: 0.22 });
    const mCharcoal = new THREE.MeshStandardMaterial({ color: C.charcoal, roughness: 0.8, metalness: 0.25 });
    const mWhite = new THREE.MeshStandardMaterial({ color: C.white, roughness: 0.35, metalness: 0.12 });
    const mOrange = new THREE.MeshStandardMaterial({ color: C.orange, roughness: 0.45, metalness: 0.12 });
    const mSteel = new THREE.MeshStandardMaterial({ color: C.steel, roughness: 0.48, metalness: 0.55 });
    const mSteelDk = new THREE.MeshStandardMaterial({ color: C.steelDk, roughness: 0.55, metalness: 0.5 });
    const mGlow = new THREE.MeshStandardMaterial({ color: C.sky, emissive: C.sky, emissiveIntensity: 1.5, roughness: 0.3 });
    const add = (m: THREE.Mesh, x: number, y: number, z: number, parent: THREE.Object3D = g) => {
      m.position.set(x, y, z); m.castShadow = true; m.receiveShadow = true; parent.add(m); return m;
    };

    // Baseplate + cyan LED trim
    add(box(12.6, 0.55, 11.4, mCharcoal), 0, 0.275, 0.3);
    add(box(6.4, 0.45, 5.8, mSlate), -0.2, 0.75, -0.3);
    add(box(6.44, 0.06, 0.08, mGlow), -0.2, 0.98, 2.6);
    add(box(0.08, 0.06, 5.84, mGlow), 3.0, 0.98, -0.3);

    // Rocket on pad
    const pad = new THREE.Group(); pad.position.set(0.2, 1.0, 0.2); g.add(pad);
    add(new THREE.Mesh(new THREE.CylinderGeometry(1.7, 1.9, 0.28, 8), mCharcoal), 0, 0.14, 0, pad);
    add(new THREE.Mesh(new THREE.CylinderGeometry(0.76, 0.82, 4.2, 20), mOrange), 0, 2.6, 0, pad);
    add(new THREE.Mesh(new THREE.ConeGeometry(0.76, 1.25, 20), mOrange), 0, 5.32, 0, pad);
    [-1.12, 1.12].forEach((bx, i) => {
      const b = new THREE.Group(); b.position.set(bx, 0, i === 0 ? -0.25 : 0.25); pad.add(b);
      add(new THREE.Mesh(new THREE.CylinderGeometry(0.36, 0.38, 3.5, 16), i === 0 ? mSteel : mWhite), 0, 2.15, 0, b);
      add(new THREE.Mesh(new THREE.CylinderGeometry(0.375, 0.375, 0.32, 16), mOrange), 0, 2.85, 0, b);
      add(new THREE.Mesh(new THREE.ConeGeometry(0.36, 0.75, 16), i === 0 ? mSteel : mWhite), 0, 4.27, 0, b);
      add(new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.32, 0.42, 12), mCharcoal), 0, 0.24, 0, b);
    });
    // Orbiter with cyan cockpit glass
    const orb = new THREE.Group(); orb.position.set(0, 1.95, 0.92); pad.add(orb);
    add(new THREE.Mesh(new THREE.CylinderGeometry(0.38, 0.44, 2.2, 14), mWhite), 0, 0, 0, orb);
    add(new THREE.Mesh(new THREE.ConeGeometry(0.38, 0.85, 14), mWhite), 0, 1.52, 0, orb);
    add(box(0.34, 0.42, 0.2, mGlow), 0, 0.92, 0.28, orb);
    add(box(1.45, 0.72, 0.1, mWhite), 0, -0.55, -0.05, orb);

    // Lattice gantry tower + glowing control cab
    const tw = new THREE.Group(); tw.position.set(-2.35, 1.0, -2.05); g.add(tw);
    ([[-0.65, -0.65], [0.65, -0.65], [-0.65, 0.65], [0.65, 0.65]] as const).forEach(([cx, cz]) =>
      add(box(0.12, 6.2, 0.12, mSteel), cx, 3.1, cz, tw));
    for (let lv = 0; lv < 5; lv++) {
      const ly = 0.8 + lv * 1.18;
      add(box(1.38, 0.08, 0.08, mSteelDk), 0, ly, 0.65, tw);
      add(box(1.38, 0.08, 0.08, mSteelDk), 0, ly, -0.65, tw);
      add(box(0.08, 0.08, 1.38, mSteelDk), 0.65, ly, 0, tw);
      add(box(0.08, 0.08, 1.38, mSteelDk), -0.65, ly, 0, tw);
    }
    add(box(2.3, 0.16, 0.28, mSteel), 1.4, 4.4, 1.1, tw);
    add(box(2.1, 1.05, 1.9, mCharcoal), 0.15, 6.65, 0.15, tw);
    add(box(2.25, 0.18, 2.05, mSlate), 0.15, 7.25, 0.15, tw);
    add(box(1.75, 0.34, 1.94, mGlow), 0.15, 6.68, 0.15, tw);
    add(box(2.14, 0.34, 1.55, mGlow), 0.15, 6.68, 0.15, tw);
    add(box(0.06, 1.5, 0.06, mSteel), -0.5, 8.0, -0.4, tw);

    // Cryo silo: dome + ring + pipe
    const silo = new THREE.Group(); silo.position.set(4.5, 0.55, -2.4); g.add(silo);
    add(new THREE.Mesh(new THREE.CylinderGeometry(1.55, 1.7, 0.5, 24), mSlate), 0, 0.25, 0, silo);
    add(new THREE.Mesh(new THREE.SphereGeometry(1.38, 24, 18), mCharcoal), 0, 1.5, 0, silo);
    const ring = new THREE.Mesh(new THREE.TorusGeometry(1.4, 0.07, 10, 28), mGlow);
    ring.rotation.x = Math.PI / 2; add(ring, 0, 1.5, 0, silo);

    // Return pad + small lander
    const land = new THREE.Group(); land.position.set(3.3, 0.75, 3.4); g.add(land);
    add(new THREE.Mesh(new THREE.CylinderGeometry(2.15, 2.35, 0.36, 32), mCharcoal), 0, 0.18, 0, land);
    const pr = new THREE.Mesh(new THREE.RingGeometry(1.5, 1.68, 32),
      new THREE.MeshBasicMaterial({ color: C.sky, side: THREE.DoubleSide, transparent: true, opacity: 0.8 }));
    pr.rotation.x = -Math.PI / 2; pr.position.y = 0.37; land.add(pr);
    add(new THREE.Mesh(new THREE.CylinderGeometry(0.42, 0.5, 1.1, 10), mWhite), 0, 0.95, 0, land);
    add(new THREE.Mesh(new THREE.ConeGeometry(0.42, 0.55, 10), mWhite), 0, 1.78, 0, land);

    // Rising cryo-vent puffs on the tower
    const puffMat = new THREE.MeshStandardMaterial({ color: C.puff, transparent: true, opacity: 0.4, roughness: 1 });
    for (let i = 0; i < 12; i++) {
      const p = new THREE.Mesh(new THREE.DodecahedronGeometry(0.18 + Math.random() * 0.14, 0), puffMat.clone());
      p.position.set(-2.85 + (Math.random() - 0.5) * 0.3, 8.1 + i * 0.36, -2.45 + (Math.random() - 0.5) * 0.3);
      p.userData = { baseY: 8.0, speed: 0.5 + Math.random() * 0.3 };
      g.add(p); vents.push(p);
    }
  }

  function project() {
    if (!renderer) return;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    const v = new THREE.Vector3();
    labels = labels.map((l) => {
      v.set(...l.f.anchor).project(camera);
      const shown = v.z < 1;
      const sx = (v.x * 0.5 + 0.5) * W;
      const sy = (-v.y * 0.5 + 0.5) * H;
      const cx = Math.max(12, Math.min(W - 208, sx + l.f.offset[0]));
      const cy = Math.max(64, Math.min(H - 150, sy + l.f.offset[1]));
      return { ...l, sx, sy, cx, cy, shown };
    });
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      const t = clock.elapsedTime;
      if (!reduced) {
        vents.forEach((p) => {
          p.position.y += (p.userData as any).speed * dt;
          const prog = (p.position.y - (p.userData as any).baseY) / 4.0;
          if (prog > 1) { p.position.y = (p.userData as any).baseY; }
          p.scale.setScalar(0.6 + Math.max(0, prog) * 1.4);
          (p.material as THREE.MeshStandardMaterial).opacity = Math.max(0, (1 - prog) * 0.4);
          void t;
        });
      }
      controls.update();
      renderer!.render(scene, camera);
      project();
    };
    tick();
  }

  function leaderPoints(l: Label): string {
    const elbowX = l.f.offset[0] >= 0 ? l.cx : l.cx + 200;
    const ey = l.cy + 16;
    return `${l.sx},${l.sy} ${l.sx},${ey} ${elbowX},${ey}`;
  }

  onMount(() => {
    reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    build();
    barTimer = setInterval(() => {
      if (reduced) return;
      labels = labels.map((l) => ({ ...l, bars: l.bars.map(() => 4 + Math.floor(Math.random() * 14)) }));
    }, 620);
    ro = new ResizeObserver(() => {
      if (!renderer) return;
      const W = wrap.clientWidth, H = wrap.clientHeight;
      camera.aspect = W / H; camera.updateProjectionMatrix(); renderer.setSize(W, H);
    });
    ro.observe(wrap);
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    if (barTimer) clearInterval(barTimer);
    ro?.disconnect();
    renderer?.dispose();
    renderer?.domElement.remove();
  });
</script>

<div class="stage">
  <div class="viewport" bind:this={wrap}></div>

  <!-- Leader lines + glowing 3D-anchored dots -->
  <svg class="leaders" aria-hidden="true">
    {#each labels as l (l.f.id)}
      {#if l.shown}
        <polyline points={leaderPoints(l)} fill="none" stroke="rgba(255,255,255,0.72)" stroke-width="1" />
        <circle cx={l.sx} cy={l.sy} r="3.5" fill="var(--accent-sky-blue)" />
        <circle cx={l.sx} cy={l.sy} r="6" fill="none" stroke="var(--accent-sky-blue)" stroke-width="1" opacity="0.5" />
      {/if}
    {/each}
  </svg>

  <!-- Telemetry callout cards -->
  {#each labels as l (l.f.id)}
    <div class={['card', { hidden: !l.shown }]} style="left:{l.cx}px; top:{l.cy}px">
      <div class="chead">
        <span class="code">{l.f.code}</span>
        <span class="st {l.f.status}">{l.f.status === 'warning' ? 'HOLD' : l.f.status === 'off' ? 'OFFLINE' : 'ONLINE'}</span>
      </div>
      <div class="cname">{l.f.name}</div>
      <div class="cmetrics">
        <div class="num">{l.f.val}<span>{l.f.unit}</span></div>
        <div class="bars">
          {#each l.bars as b}<i style="height:{b}px"></i>{/each}
        </div>
      </div>
      <div class="ccoords"><span>{l.f.metric}</span><span>{l.f.coords}</span></div>
    </div>
  {/each}

  <!-- HUD chrome -->
  <header class="ident">
    <h2>LAUNCH COMPLEX 39</h2>
    <div class="sub"><span>ORBITER 01</span><span>PRE-LAUNCH</span><span>T-00:04:10</span></div>
  </header>

  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7" /><path d="M93 1 H99 V7" /><path d="M99 93 V99 H93" /><path d="M7 99 H1 V93" />
  </svg>

  <footer class="band">
    <div class="r"><span>WIND</span><b>5<small>km/h</small></b></div>
    <div class="r"><span>PAD TEMP</span><b>17<small>°C</small></b></div>
    <div class="r"><span>LOX</span><b>-183<small>°C</small></b></div>
    <div class="r"><span>TANK PRESS</span><b>3.1<small>bar</small></b></div>
    <div class="r"><span>GO / NO-GO</span><b class="go">GO</b></div>
    <div class="hint">drag to orbit · scroll to zoom</div>
  </footer>
</div>

<style>
  .stage {
    position: absolute; inset: 0; overflow: hidden;
    background: radial-gradient(circle at 54% 44%, #101e2d 0%, #09111a 48%, #05080d 100%);
    font-family: var(--font-ui, 'Inter', system-ui, sans-serif);
    color: var(--text-primary, #eaf6ff);
  }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }

  .leaders { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }

  .card {
    position: absolute; z-index: 12; width: 196px;
    display: flex; flex-direction: column; gap: 5px;
    padding: 8px 10px;
    background: rgba(8, 17, 26, 0.72);
    border: 1px solid rgba(120, 150, 190, 0.26);
    clip-path: polygon(0 0, calc(100% - 10px) 0, 100% 10px, 100% 100%, 10px 100%, 0 calc(100% - 10px));
  }
  .card.hidden { display: none; }
  .chead { display: flex; justify-content: space-between; align-items: center; }
  .code {
    font-family: var(--font-mono, 'JetBrains Mono', monospace);
    font-size: 11px; font-weight: 700; letter-spacing: 0.1em; color: #fff;
  }
  .st { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; }
  .st.good { color: var(--status-good, #5fe0b0); }
  .st.warning { color: var(--status-warning, #f5b83a); }
  .st.off { color: var(--text-disabled, #8592a6); }
  .cname {
    font-size: 10px; letter-spacing: 0.14em; color: var(--text-secondary, #c9d3e2);
    text-transform: uppercase;
  }
  .cmetrics { display: flex; align-items: flex-end; justify-content: space-between; gap: 8px; }
  .num { font-family: var(--font-mono, monospace); font-size: 26px; font-weight: 700; line-height: 0.9; color: #fff; }
  .num span { font-size: 10px; font-weight: 500; margin-left: 2px; color: var(--text-secondary, #9bb0c4); }
  .bars { display: flex; align-items: flex-end; gap: 2px; height: 18px; }
  .bars i { width: 3px; background: var(--accent-sky-blue, #56b4e9); display: block; }
  .ccoords {
    display: flex; justify-content: space-between;
    font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.04em;
    color: var(--text-disabled, #7f9bb0); border-block-start: 1px solid rgba(120, 150, 190, 0.18); padding-block-start: 4px;
  }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 {
    margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif);
    font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff;
  }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span {
    font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em;
    color: var(--text-secondary, #7f9bb0);
  }

  .brackets { position: absolute; inset: 10px; width: calc(100% - 20px); height: calc(100% - 20px); z-index: 13; pointer-events: none; }
  .brackets path { fill: none; stroke: rgba(150, 180, 210, 0.5); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .band {
    position: absolute; left: 0; right: 0; bottom: 0; z-index: 14;
    display: flex; align-items: center; gap: 30px;
    padding: 12px 24px;
    background: linear-gradient(to top, rgba(5, 9, 14, 0.9), transparent);
  }
  .band .r { display: flex; flex-direction: column; gap: 1px; }
  .band .r span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.12em; color: var(--text-disabled, #7f9bb0); }
  .band .r b { font-family: var(--font-mono, monospace); font-size: 17px; font-weight: 600; color: #fff; }
  .band .r b small { font-size: 9px; font-weight: 400; margin-left: 2px; color: var(--text-secondary, #9bb0c4); }
  .band .r b.go { color: var(--status-good, #5fe0b0); }
  .band .hint { margin-left: auto; font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.1em; color: var(--text-disabled, #64788a); }
</style>
