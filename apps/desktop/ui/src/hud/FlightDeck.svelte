<script lang="ts">
  /*
    Live flight deck: a real-time orbiting globe (rotating textured Earth, orbit
    ring, moving vessel marker) framed by flight instruments. Replaces the static
    wireframe cockpit. Honest low-Earth-orbit telemetry. Token-driven; motion
    gated behind prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, projView, prefersReduced, type Stage } from './three/stage';

  const flight = [
    { k: 'ALTITUDE', v: '302', u: 'km' }, { k: 'VELOCITY', v: '7,726', u: 'm/s' }, { k: 'PERIOD', v: '90.5', u: 'min' },
  ];
  const fbars = [
    { k: 'PROPELLANT', pct: 64 }, { k: 'DELTA-V BUDGET', pct: 41, warn: true }, { k: 'MAIN BUS POWER', pct: 78 },
  ];
  const apsis = [{ k: 'APOAPSIS', v: '318 km' }, { k: 'PERIAPSIS', v: '296 km' }];
  const systems = [
    { k: 'GUIDANCE', s: 'good' }, { k: 'COMMS', s: 'good' }, { k: 'THERMAL', s: 'warning' }, { k: 'LIFE SUPPORT', s: 'good' }, { k: 'REACTION CTRL', s: 'good' }, { k: 'PAYLOAD', s: 'good' },
  ];
  const band = [
    { k: 'PITCH', v: '-2.4°' }, { k: 'YAW', v: '7.1°' }, { k: 'G-FORCE', v: '0.0 g' }, { k: 'HULL TEMP', v: '6 °C' }, { k: 'CABIN O2', v: '21 %' },
  ];

  let wrap: HTMLDivElement;
  let reduced = false, raf = 0;
  let st: Stage | undefined;
  let globe: THREE.Mesh, orbitPivot: THREE.Group, ship: THREE.Mesh;
  let shipTag = $state({ x: 0, y: 0, shown: false });
  let att = $state(0);
  const clock = new THREE.Clock();

  function earthTex(): THREE.CanvasTexture {
    const c = document.createElement('canvas'); c.width = 512; c.height = 256;
    const x = c.getContext('2d')!; const R = (n: number) => Math.random() * n;
    x.fillStyle = '#1e5a94'; x.fillRect(0, 0, 512, 256);
    x.fillStyle = '#009E73';
    for (let i = 0; i < 22; i++) { x.beginPath(); x.ellipse(R(512), 28 + R(200), 24 + R(50), 14 + R(28), R(1), 0, 6.28); x.fill(); }
    x.fillStyle = 'rgba(233,237,242,0.3)';
    for (let i = 0; i < 24; i++) { x.beginPath(); x.ellipse(R(512), R(256), 34 + R(46), 5 + R(8), 0.15, 0, 6.28); x.fill(); }
    return new THREE.CanvasTexture(c);
  }

  function build() {
    reduced = prefersReduced();
    st = createStage(wrap, { fov: 40, camPos: [0, 3.5, 19], target: [0, 0, 0], minD: 13, maxD: 32, far: 400 });
    const { scene } = st;

    scene.add(new THREE.AmbientLight(0x3a5570, 0.45));
    const sun = new THREE.DirectionalLight(0xffe8c4, 2.2); sun.position.set(-10, 5, 8); scene.add(sun);

    const sp: number[] = [];
    for (let i = 0; i < 1200; i++) { const r = 90 + Math.random() * 150, th = Math.random() * 6.28, ph = Math.acos(2 * Math.random() - 1); sp.push(r * Math.sin(ph) * Math.cos(th), r * Math.cos(ph), r * Math.sin(ph) * Math.sin(th)); }
    const sg = new THREE.BufferGeometry(); sg.setAttribute('position', new THREE.Float32BufferAttribute(sp, 3));
    scene.add(new THREE.Points(sg, new THREE.PointsMaterial({ color: 0xd8f0ff, size: 0.6, transparent: true, opacity: 0.8 })));

    globe = new THREE.Mesh(new THREE.SphereGeometry(5, 56, 56), new THREE.MeshStandardMaterial({ map: earthTex(), roughness: 0.72, metalness: 0.08 }));
    scene.add(globe);
    const atmo = new THREE.Mesh(new THREE.SphereGeometry(5.28, 56, 56), new THREE.MeshBasicMaterial({ color: 0x56b4e9, transparent: true, opacity: 0.14, side: THREE.BackSide }));
    scene.add(atmo);
    // graticule
    const grat = new THREE.Mesh(new THREE.SphereGeometry(5.03, 24, 16), new THREE.MeshBasicMaterial({ color: 0x56b4e9, wireframe: true, transparent: true, opacity: 0.12 }));
    scene.add(grat);

    // Orbit ring + ground track
    const orbitR = 6.7;
    const pts: THREE.Vector3[] = [];
    for (let i = 0; i <= 128; i++) { const a = (i / 128) * 6.28; pts.push(new THREE.Vector3(Math.cos(a) * orbitR, Math.sin(a) * 0.9, Math.sin(a) * orbitR)); }
    const orbitLine = new THREE.Line(new THREE.BufferGeometry().setFromPoints(pts), new THREE.LineBasicMaterial({ color: 0x56b4e9, transparent: true, opacity: 0.7 }));
    orbitLine.rotation.z = 0.35; scene.add(orbitLine);

    orbitPivot = new THREE.Group(); orbitPivot.rotation.z = 0.35; scene.add(orbitPivot);
    ship = new THREE.Mesh(new THREE.OctahedronGeometry(0.3, 0), new THREE.MeshBasicMaterial({ color: 0xe69f00 }));
    ship.position.set(orbitR, 0, 0); orbitPivot.add(ship);

    startLoop(orbitR);
  }

  function startLoop(orbitR: number) {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      const t = clock.elapsedTime;
      if (!reduced) { globe.rotation.y += dt * 0.03; att = (att + dt * 6) % 360; }
      const a = reduced ? 0.6 : t * 0.22;
      ship.position.set(Math.cos(a) * orbitR, Math.sin(a) * 0.9, Math.sin(a) * orbitR);
      st!.controls.update();
      st!.renderer.render(st!.scene, st!.camera);
      // project ship marker
      const W = wrap.clientWidth, H = wrap.clientHeight;
      const wp = new THREE.Vector3(); ship.getWorldPosition(wp);
      const pr = projView(wp, st!.camera, W, H);
      shipTag = { x: pr.x, y: pr.y, shown: pr.visible };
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

  {#if shipTag.shown}
    <svg class="leaders" aria-hidden="true">
      <circle cx={shipTag.x} cy={shipTag.y} r="9" fill="none" stroke="var(--accent-orange)" stroke-width="1" opacity="0.7" />
      <line x1={shipTag.x + 9} y1={shipTag.y} x2={shipTag.x + 40} y2={shipTag.y} stroke="var(--accent-orange)" stroke-width="1" opacity="0.7" />
    </svg>
    <div class="shiptag" style="left:{shipTag.x + 44}px; top:{shipTag.y - 10}px">ORBITER 01</div>
  {/if}

  <header class="ident">
    <h2>ORBITER 01</h2>
    <div class="sub"><span>LOW EARTH ORBIT</span><span>INCL 51.6°</span><span>T+00:14:22</span></div>
  </header>

  <aside class="panel flight">
    <div class="ph"><i></i>FLIGHT</div>
    {#each flight as f}
      <div class="rd"><span>{f.k}</span><b>{f.v}<small>{f.u}</small></b></div>
    {/each}
    {#each fbars as b}
      <div class="bar"><div class="bl"><span>{b.k}</span><span>{b.pct}%</span></div><div class="track"><i class={b.warn ? 'warn' : ''} style="width:{b.pct}%"></i></div></div>
    {/each}
    <div class="apsis">{#each apsis as a}<div><span>{a.k}</span><b>{a.v}</b></div>{/each}</div>
  </aside>

  <aside class="panel systems">
    <div class="ph"><i></i>SYSTEMS</div>
    {#each systems as s}
      <div class="srow"><span class={['dot', s.s]}></span>{s.k}<b class={s.s}>{s.s === 'warning' ? 'WATCH' : 'OK'}</b></div>
    {/each}
  </aside>

  <div class="att">
    <svg viewBox="0 0 100 100" aria-hidden="true">
      <circle cx="50" cy="50" r="44" class="a-ring" />
      <line x1="50" y1="50" x2="50" y2="12" class="a-needle" transform="rotate({att} 50 50)" />
    </svg>
    <b>{Math.round(att)}</b><span>ATTITUDE</span>
  </div>

  <footer class="band">
    {#each band as b}
      <div class="r"><span>{b.k}</span><b>{b.v}</b></div>
    {/each}
    <div class="cap">302 KM CIRCULAR   GROUND TRACK LIVE</div>
  </footer>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; background: radial-gradient(circle at 50% 46%, #0b1726 0%, #070d18 52%, #03050a 100%); font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #eaf6ff); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .leaders { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }
  .shiptag { position: absolute; z-index: 12; font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.1em; color: var(--accent-orange, #e69f00); }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em; color: var(--text-secondary, #7f9bb0); }

  .panel { position: absolute; z-index: 14; width: 210px; padding: 13px; background: rgba(7, 12, 21, 0.86); border: 1px solid rgba(120, 150, 190, 0.22); clip-path: polygon(0 0, calc(100% - 12px) 0, 100% 12px, 100% 100%, 12px 100%, 0 calc(100% - 12px)); }
  .flight { left: 22px; top: 92px; }
  .systems { right: 22px; top: 92px; width: 196px; }
  .ph { display: flex; align-items: center; gap: 8px; font-family: var(--font-mono, monospace); font-size: 10px; font-weight: 700; letter-spacing: 0.16em; color: var(--text-secondary, #c9d3e2); margin-bottom: 11px; }
  .ph i { width: 16px; height: 2px; background: var(--accent-sky-blue, #56b4e9); }
  .rd { display: flex; flex-direction: column; gap: 1px; margin-bottom: 8px; }
  .rd span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .rd b { font-family: var(--font-mono, monospace); font-size: 22px; font-weight: 700; color: #fff; line-height: 1; }
  .rd b small { font-size: 10px; font-weight: 400; margin-left: 3px; color: var(--text-secondary, #9bb0c4); }
  .bar { margin-bottom: 8px; }
  .bl { display: flex; justify-content: space-between; font-family: var(--font-mono, monospace); font-size: 9px; color: var(--text-secondary, #9bb0c4); margin-bottom: 3px; }
  .track { height: 7px; background: rgba(120, 150, 190, 0.16); }
  .track i { display: block; height: 100%; background: var(--accent-sky-blue, #56b4e9); }
  .track i.warn { background: var(--status-warning, #f5b83a); }
  .apsis { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 10px; padding-top: 9px; border-top: 1px solid rgba(120, 150, 190, 0.16); }
  .apsis span { display: block; font-family: var(--font-mono, monospace); font-size: 8px; letter-spacing: 0.08em; color: var(--text-disabled, #7f9bb0); }
  .apsis b { font-family: var(--font-mono, monospace); font-size: 14px; color: #fff; }

  .srow { display: flex; align-items: center; gap: 8px; padding: 6px 0; font-family: var(--font-mono, monospace); font-size: 11px; letter-spacing: 0.04em; color: var(--text-secondary, #c9d3e2); }
  .srow b { margin-left: auto; font-size: 9px; }
  .dot { width: 9px; height: 9px; flex: none; }
  .dot.good { background: var(--status-good, #5fe0b0); } .srow b.good { color: var(--status-good, #5fe0b0); }
  .dot.warning { background: var(--status-warning, #f5b83a); } .srow b.warning { color: var(--status-warning, #f5b83a); }

  .att { position: absolute; right: 30px; bottom: 76px; z-index: 14; width: 92px; text-align: center; }
  .att svg { width: 92px; height: 92px; }
  .a-ring { fill: none; stroke: rgba(120, 150, 190, 0.5); stroke-width: 1.5; }
  .a-needle { stroke: var(--accent-sky-blue, #56b4e9); stroke-width: 2.5; }
  .att b { position: absolute; top: 34px; left: 0; right: 0; font-family: var(--font-mono, monospace); font-size: 22px; font-weight: 700; color: #fff; }
  .att span { display: block; font-family: var(--font-mono, monospace); font-size: 8px; letter-spacing: 0.14em; color: var(--text-secondary, #9bb0c4); margin-top: -6px; }

  .band { position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; align-items: center; gap: 28px; padding: 12px 24px; background: linear-gradient(to top, rgba(5, 9, 14, 0.9), transparent); }
  .band .r { display: flex; flex-direction: column; gap: 1px; }
  .band .r span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .band .r b { font-family: var(--font-mono, monospace); font-size: 16px; font-weight: 600; color: #fff; }
  .band .cap { margin-left: auto; font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.12em; color: var(--text-disabled, #64788a); }
</style>
