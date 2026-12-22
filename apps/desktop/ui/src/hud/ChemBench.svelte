<script lang="ts">
  /*
    Live chemistry bench: a real-time Three.js apparatus driven by a small heat
    simulation. A Bunsen burner (the scene's real light source) heats a flask of
    reagent; bubbles rise faster as the temperature climbs, vapour passes through
    a condenser, and gas collects in a graduated cell. Telemetry callouts are
    projected from the 3D apparatus. This is the animated-apparatus reference,
    built as an instrument rather than a pasted loop: the readouts follow the sim.
    Token-driven (bench_* ramps); motion gated behind prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, projView, prefersReduced, type Stage } from './three/stage';

  interface Tag { id: string; anchor: [number, number, number]; off: [number, number]; label: string; }
  const tagDefs: Tag[] = [
    { id: 'flask', anchor: [-1.4, 1.5, 0], off: [-150, -30], label: 'REACTION FLASK' },
    { id: 'burner', anchor: [-1.4, 0.2, 0], off: [-150, 60], label: 'BURNER' },
    { id: 'cond', anchor: [0.2, 2.6, 0], off: [90, -70], label: 'CONDENSER' },
    { id: 'gas', anchor: [2.2, 1.9, 0], off: [120, 20], label: 'GAS CELL' },
  ];
  interface Proj { t: Tag; x: number; y: number; cx: number; cy: number; shown: boolean; val: string; }
  let tags = $state<Proj[]>(tagDefs.map((t) => ({ t, x: 0, y: 0, cx: 0, cy: 0, shown: false, val: '' })));

  // Reactive sim readouts
  let temp = $state(64);
  let pressure = $state(119);
  let ph = $state(5.6);
  let yield_ = $state(34);
  let rate = $state(41);
  let heating = $state(true);

  let wrap: HTMLDivElement;
  let reduced = false, raf = 0;
  let st: Stage | undefined;
  const clock = new THREE.Clock();

  let flame: THREE.Mesh, flameLight: THREE.PointLight, liquid: THREE.Mesh, gasCol: THREE.Mesh;
  const bubbles: THREE.Mesh[] = [];
  const gasBubbles: THREE.Mesh[] = [];
  let drip: THREE.Mesh;
  let heat = 0.55; // 0..1

  function build() {
    reduced = prefersReduced();
    st = createStage(wrap, { fov: 42, camPos: [3.5, 3.2, 8.5], target: [0.3, 1.8, 0], minD: 6, maxD: 16, maxPolar: Math.PI * 0.52, shadows: true, exposure: 1.08 });
    const { scene } = st;
    scene.fog = new THREE.FogExp2(0x16282c, 0.02);

    scene.add(new THREE.AmbientLight(0x6c978e, 0.78));
    const key = new THREE.DirectionalLight(0xf0f4ec, 1.4); key.position.set(8, 16, 10); key.castShadow = true;
    key.shadow.mapSize.set(2048, 2048); key.shadow.camera.near = 1; key.shadow.camera.far = 50;
    const d = 10; key.shadow.camera.left = -d; key.shadow.camera.right = d; key.shadow.camera.top = d; key.shadow.camera.bottom = -d;
    key.shadow.bias = -0.0006; scene.add(key);
    const fill = new THREE.DirectionalLight(0x56b4e9, 0.3); fill.position.set(-10, 8, 6); scene.add(fill);

    // Bench top
    const bench = new THREE.Mesh(new THREE.BoxGeometry(14, 0.5, 7), new THREE.MeshStandardMaterial({ color: 0x38434f, roughness: 0.8, metalness: 0.2 }));
    bench.position.y = -0.25; bench.receiveShadow = true; scene.add(bench);
    // back wall tiles
    const wall = new THREE.Mesh(new THREE.BoxGeometry(14, 8, 0.4), new THREE.MeshStandardMaterial({ color: 0x22393a, roughness: 0.95, metalness: 0.03 }));
    wall.position.set(0, 3.5, -3.3); wall.receiveShadow = true; scene.add(wall);

    const mMetal = new THREE.MeshStandardMaterial({ color: 0x5d6168, roughness: 0.4, metalness: 0.7 });
    const mGlass = new THREE.MeshStandardMaterial({ color: 0xb9d3d8, roughness: 0.1, metalness: 0, transparent: true, opacity: 0.32 });

    // Ring stand (holds the flask over the burner)
    const base = new THREE.Mesh(new THREE.BoxGeometry(2.4, 0.2, 1.6), mMetal); base.position.set(-1.4, 0.1, 0); base.castShadow = true; scene.add(base);
    const rod = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, 4.2, 10), mMetal); rod.position.set(-2.3, 2.2, 0); rod.castShadow = true; scene.add(rod);
    const clampArm = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.08, 0.08), mMetal); clampArm.position.set(-1.75, 2.0, 0); scene.add(clampArm);
    const tripod = new THREE.Mesh(new THREE.TorusGeometry(0.75, 0.05, 8, 24), mMetal); tripod.rotation.x = Math.PI / 2; tripod.position.set(-1.4, 0.95, 0); scene.add(tripod);
    for (let i = 0; i < 3; i++) { const a = (i / 3) * 6.28; const leg = new THREE.Mesh(new THREE.CylinderGeometry(0.04, 0.04, 0.95, 6), mMetal); leg.position.set(-1.4 + Math.cos(a) * 0.7, 0.48, Math.sin(a) * 0.7); leg.castShadow = true; scene.add(leg); }

    // Erlenmeyer flask (cone) with liquid
    const flaskGrp = new THREE.Group(); flaskGrp.position.set(-1.4, 1.0, 0); scene.add(flaskGrp);
    const cone = new THREE.Mesh(new THREE.CylinderGeometry(0.28, 0.78, 1.3, 24, 1, true), mGlass); cone.position.y = 0.65; flaskGrp.add(cone);
    const neck = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.28, 0.7, 20, 1, true), mGlass); neck.position.y = 1.6; flaskGrp.add(neck);
    liquid = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.68, 0.85, 24), new THREE.MeshStandardMaterial({ color: 0x63792b, roughness: 0.3, metalness: 0, transparent: true, opacity: 0.85, emissive: 0x1a2a08, emissiveIntensity: 0.4 }));
    liquid.position.y = 0.45; flaskGrp.add(liquid);
    // bubbles in the flask
    const bmat = new THREE.MeshStandardMaterial({ color: 0xc4ccd3, transparent: true, opacity: 0.7, roughness: 0.4 });
    for (let i = 0; i < 14; i++) { const b = new THREE.Mesh(new THREE.SphereGeometry(0.04 + Math.random() * 0.04, 8, 8), bmat.clone()); b.position.set(-1.4 + (Math.random() - 0.5) * 0.7, 0.4 + Math.random() * 0.8, (Math.random() - 0.5) * 0.4); b.userData = { base: 0.3, speed: 0.4 + Math.random() * 0.5 }; scene.add(b); bubbles.push(b); }

    // Burner + flame (the light source)
    const burner = new THREE.Mesh(new THREE.CylinderGeometry(0.14, 0.26, 0.9, 14), mMetal); burner.position.set(-1.4, 0.35, 0); burner.castShadow = true; scene.add(burner);
    flame = new THREE.Mesh(new THREE.ConeGeometry(0.2, 0.9, 14), new THREE.MeshBasicMaterial({ color: 0xff9a2e, transparent: true, opacity: 0.9 }));
    flame.position.set(-1.4, 1.1, 0); scene.add(flame);
    const flameTip = new THREE.Mesh(new THREE.ConeGeometry(0.1, 0.5, 12), new THREE.MeshBasicMaterial({ color: 0xffe08a, transparent: true, opacity: 0.95 }));
    flameTip.position.set(-1.4, 1.2, 0); scene.add(flameTip);
    flameLight = new THREE.PointLight(0xe0560a, 0, 8); flameLight.position.set(-1.4, 1.2, 0); scene.add(flameLight);

    // Condenser (angled glass tube) to the beaker
    const cond = new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.16, 2.2, 16, 1, true), mGlass); cond.position.set(-0.4, 2.5, 0); cond.rotation.z = -0.9; cond.castShadow = true; scene.add(cond);
    const jacket = new THREE.Mesh(new THREE.CylinderGeometry(0.26, 0.26, 1.7, 16, 1, true), new THREE.MeshStandardMaterial({ color: 0x3a7db3, roughness: 0.2, transparent: true, opacity: 0.3 })); jacket.position.set(-0.4, 2.5, 0); jacket.rotation.z = -0.9; scene.add(jacket);
    // beaker catching condensate
    const beaker = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.5, 1.0, 24, 1, true), mGlass); beaker.position.set(0.7, 0.9, 0); scene.add(beaker);
    const beakerLiq = new THREE.Mesh(new THREE.CylinderGeometry(0.46, 0.46, 0.4, 24), new THREE.MeshStandardMaterial({ color: 0x275e8e, roughness: 0.3, transparent: true, opacity: 0.8 })); beakerLiq.position.set(0.7, 0.6, 0); scene.add(beakerLiq);
    drip = new THREE.Mesh(new THREE.SphereGeometry(0.05, 8, 8), new THREE.MeshStandardMaterial({ color: 0x5fa2d4, transparent: true, opacity: 0.8 })); drip.position.set(0.55, 1.7, 0); scene.add(drip);

    // Graduated gas cell (collects gas)
    const cell = new THREE.Mesh(new THREE.CylinderGeometry(0.4, 0.4, 2.6, 24, 1, true), mGlass); cell.position.set(2.2, 1.5, 0); cell.castShadow = true; scene.add(cell);
    const cellWater = new THREE.Mesh(new THREE.CylinderGeometry(0.37, 0.37, 2.2, 24), new THREE.MeshStandardMaterial({ color: 0x1a4268, roughness: 0.3, transparent: true, opacity: 0.6 })); cellWater.position.set(2.2, 1.4, 0); scene.add(cellWater);
    gasCol = new THREE.Mesh(new THREE.CylinderGeometry(0.37, 0.37, 0.1, 24), new THREE.MeshStandardMaterial({ color: 0x566a82, roughness: 0.4, transparent: true, opacity: 0.4 })); gasCol.position.set(2.2, 2.55, 0); scene.add(gasCol);
    const gmat = new THREE.MeshStandardMaterial({ color: 0xc4ccd3, transparent: true, opacity: 0.6, roughness: 0.4 });
    for (let i = 0; i < 8; i++) { const b = new THREE.Mesh(new THREE.SphereGeometry(0.05, 8, 8), gmat.clone()); b.position.set(2.2 + (Math.random() - 0.5) * 0.5, 0.4 + Math.random() * 2, (Math.random() - 0.5) * 0.3); b.userData = { speed: 0.5 + Math.random() * 0.6 }; scene.add(b); gasBubbles.push(b); }
    const base2 = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.2, 1.1), mMetal); base2.position.set(2.2, 0.1, 0); scene.add(base2);

    startLoop();
  }

  function project() {
    if (!st) return;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    const valOf: Record<string, string> = {
      flask: `${Math.round(temp)}°C`, burner: heating ? '≈850°C' : 'OFF',
      cond: `${pressure} kPa`, gas: `${Math.round(yield_)}%`,
    };
    tags = tags.map((p) => {
      const pr = projView(new THREE.Vector3(...p.t.anchor), st!.camera, W, H);
      const cx = Math.max(12, Math.min(W - 176, pr.x + p.t.off[0]));
      const cy = Math.max(58, Math.min(H - 120, pr.y + p.t.off[1]));
      return { ...p, x: pr.x, y: pr.y, cx, cy, shown: pr.visible, val: valOf[p.t.id] };
    });
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      const t = clock.elapsedTime;

      // Heat simulation
      const target = heating ? 1 : 0;
      heat += (target - heat) * dt * (reduced ? 1 : 0.35);
      temp = 22 + heat * 76;                    // 22 -> ~98 °C
      rate = Math.max(0, (temp - 40) / 58) * 100; // starts near 40 °C
      pressure = Math.round(101 + heat * 46);
      ph = +(6.8 - heat * 2.1).toFixed(1);
      if (!reduced && heating) yield_ = Math.min(100, yield_ + dt * rate * 0.05);

      if (!reduced) {
        // flame flicker + light
        const fl = 0.85 + Math.sin(t * 22) * 0.1 + Math.random() * 0.1;
        flame.scale.set(fl, (0.8 + heat * 0.5) * fl, fl);
        flameLight.intensity = (0.4 + heat * 3.2) * fl;
        flame.visible = flameLight.visible = heating || heat > 0.05;

        // liquid colour shifts greener->amber with reaction, emissive glows with heat
        (liquid.material as THREE.MeshStandardMaterial).emissiveIntensity = 0.3 + heat * 0.7;

        // bubbles rise faster with heat
        bubbles.forEach((b) => {
          b.position.y += (b.userData as any).speed * (0.2 + heat) * dt;
          if (b.position.y > 1.35) b.position.y = 0.3;
          (b.material as THREE.MeshStandardMaterial).opacity = 0.2 + heat * 0.6;
        });
        gasBubbles.forEach((b) => {
          b.position.y += (b.userData as any).speed * (0.2 + heat) * dt;
          if (b.position.y > 2.5) b.position.y = 0.4;
          (b.material as THREE.MeshStandardMaterial).opacity = 0.15 + heat * 0.5;
        });
        // gas column grows with yield
        const gh = 0.1 + (yield_ / 100) * 2.0;
        gasCol.scale.y = gh / 0.1; gasCol.position.y = 2.6 - gh / 2;
        // condenser drip
        drip.position.y = 1.7 - ((t * 0.6 * (0.3 + heat)) % 0.9);
        (drip.material as THREE.MeshStandardMaterial).opacity = heating ? 0.8 : 0;
      }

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
    {#each tags as p (p.t.id)}
      {#if p.shown}
        <line x1={p.x} y1={p.y} x2={p.cx + (p.t.off[0] >= 0 ? 0 : 148)} y2={p.cy + 12} stroke="rgba(255,255,255,0.6)" stroke-width="1" />
        <circle cx={p.x} cy={p.y} r="3.5" fill="none" stroke="var(--accent-sky-blue)" stroke-width="1.5" />
      {/if}
    {/each}
  </svg>

  {#each tags as p (p.t.id)}
    <div class={['tag', { hidden: !p.shown }]} style="left:{p.cx}px; top:{p.cy}px">
      <span class="tl">{p.t.label}</span>
      <span class="tv">{p.val}</span>
    </div>
  {/each}

  <header class="ident">
    <h2>CHEM BENCH</h2>
    <div class="sub"><span>REACTION 04</span><span>{heating ? 'HEATING' : 'COOLING'}</span><span>SEALED</span></div>
  </header>

  <aside class="panel react">
    <div class="ph"><i></i>REACTION 04</div>
    <div class="eq">CaCO₃ + 2 HCl</div>
    <div class="arrow">yields</div>
    <div class="eq">CaCl₂ + H₂O + CO₂</div>
    <div class="bar"><div class="bl"><span>RATE</span><span>{Math.round(rate)}%</span></div><div class="track"><i style="width:{rate}%"></i></div></div>
    <div class="bar"><div class="bl"><span>YIELD</span><span>{Math.round(yield_)}%</span></div><div class="track"><i style="width:{yield_}%"></i></div></div>
    <div class="ctl">
      <button type="button" class={['hb', { on: heating }]} onclick={() => (heating = true)}>HEAT</button>
      <button type="button" class={['hb', { on: !heating }]} onclick={() => (heating = false)}>STOP</button>
    </div>
  </aside>

  <footer class="band">
    <div class="r"><span>TEMP</span><b>{Math.round(temp)}<small>°C</small></b></div>
    <div class="r"><span>PRESSURE</span><b>{pressure}<small>kPa</small></b></div>
    <div class="r"><span>pH</span><b>{ph}</b></div>
    <div class="r"><span>CO₂ YIELD</span><b>{Math.round(yield_)}<small>%</small></b></div>
    <div class="r"><span>REACTION RATE</span><b>{Math.round(rate)}<small>%</small></b></div>
    <div class="hint">drag to orbit</div>
  </footer>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; background: radial-gradient(circle at 50% 44%, #16282c 0%, #0e1c1d 52%, #060d0e 100%); font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #eaf6ff); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .leaders { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }

  .tag { position: absolute; z-index: 12; display: flex; flex-direction: column; gap: 1px; padding: 6px 9px; background: rgba(8, 20, 22, 0.76); border: 1px solid rgba(120, 160, 160, 0.26); clip-path: polygon(0 0, calc(100% - 9px) 0, 100% 9px, 100% 100%, 9px 100%, 0 calc(100% - 9px)); white-space: nowrap; }
  .tag.hidden { display: none; }
  .tl { font-family: var(--font-mono, monospace); font-size: 9px; font-weight: 700; letter-spacing: 0.1em; color: #fff; }
  .tv { font-family: var(--font-mono, monospace); font-size: 14px; font-weight: 700; color: var(--accent-sky-blue, #56b4e9); }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em; color: var(--text-secondary, #8fb0a8); }

  .panel { position: absolute; z-index: 14; background: rgba(7, 16, 17, 0.86); border: 1px solid rgba(120, 160, 160, 0.22); clip-path: polygon(0 0, calc(100% - 12px) 0, 100% 12px, 100% 100%, 12px 100%, 0 calc(100% - 12px)); }
  .react { right: 22px; top: 92px; width: 220px; padding: 13px; }
  .ph { display: flex; align-items: center; gap: 8px; font-family: var(--font-mono, monospace); font-size: 10px; font-weight: 700; letter-spacing: 0.16em; color: var(--text-secondary, #c9d3e2); margin-bottom: 11px; }
  .ph i { width: 16px; height: 2px; background: var(--accent-sky-blue, #56b4e9); }
  .eq { font-family: var(--font-mono, monospace); font-size: 14px; color: #fff; letter-spacing: 0.02em; }
  .arrow { font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.1em; color: var(--text-disabled, #6f8c84); margin: 2px 0; }
  .bar { margin-top: 10px; }
  .bl { display: flex; justify-content: space-between; font-family: var(--font-mono, monospace); font-size: 9px; color: var(--text-secondary, #9bb0a8); margin-bottom: 3px; }
  .track { height: 7px; background: rgba(120, 160, 160, 0.16); }
  .track i { display: block; height: 100%; background: var(--accent-sky-blue, #56b4e9); }
  .ctl { display: flex; gap: 8px; margin-top: 13px; }
  .hb { flex: 1; padding: 8px 0; background: rgba(12, 24, 26, 0.8); border: 1px solid rgba(120, 160, 160, 0.3); color: var(--text-secondary, #9bb0a8); font-family: var(--font-mono, monospace); font-size: 11px; letter-spacing: 0.1em; cursor: pointer; clip-path: polygon(0 0, calc(100% - 7px) 0, 100% 7px, 100% 100%, 7px 100%, 0 calc(100% - 7px)); }
  .hb.on { border-color: var(--accent-sky-blue, #56b4e9); color: #fff; background: rgba(20, 50, 60, 0.7); }

  .band { position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; align-items: center; gap: 28px; padding: 12px 24px; background: linear-gradient(to top, rgba(6, 13, 14, 0.9), transparent); }
  .band .r { display: flex; flex-direction: column; gap: 1px; }
  .band .r span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: var(--text-disabled, #6f8c84); }
  .band .r b { font-family: var(--font-mono, monospace); font-size: 17px; font-weight: 600; color: #fff; }
  .band .r b small { font-size: 9px; font-weight: 400; margin-left: 2px; color: var(--text-secondary, #9bb0a8); }
  .band .hint { margin-left: auto; font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.1em; color: var(--text-disabled, #5a776f); }
</style>
