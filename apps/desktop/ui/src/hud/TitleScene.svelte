<script lang="ts">
  /*
    Live title scene: a craft slowly orbiting a rotating planet in starfield space,
    behind the title and a thin-line menu. Token-driven; motion gated behind
    prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, prefersReduced, type Stage } from './three/stage';

  const items = [
    { k: 'BUILD', d: 'Assemble a craft from real parts' },
    { k: 'FLY', d: 'Launch, orbit, land' },
    { k: 'WORLDS', d: 'Planets, moons and their laws' },
    { k: 'LABORATORY', d: 'Run reactions on the bench' },
    { k: 'CLASSROOM', d: 'Missions, marks and the class' },
  ];

  let wrap: HTMLDivElement;
  let reduced = false, raf = 0;
  let st: Stage | undefined;
  let planet: THREE.Mesh, craft: THREE.Group, craftPivot: THREE.Group;
  const clock = new THREE.Clock();

  function earthTex(): THREE.CanvasTexture {
    const c = document.createElement('canvas'); c.width = 512; c.height = 256;
    const x = c.getContext('2d')!; const R = (n: number) => Math.random() * n;
    x.fillStyle = '#2A6FB0'; x.fillRect(0, 0, 512, 256);
    x.fillStyle = '#009E73';
    for (let i = 0; i < 20; i++) { x.beginPath(); x.ellipse(R(512), 30 + R(196), 26 + R(46), 15 + R(26), R(1), 0, 6.28); x.fill(); }
    x.fillStyle = 'rgba(233,237,242,0.34)';
    for (let i = 0; i < 26; i++) { x.beginPath(); x.ellipse(R(512), R(256), 36 + R(48), 5 + R(9), 0.15, 0, 6.28); x.fill(); }
    return new THREE.CanvasTexture(c);
  }

  function build() {
    reduced = prefersReduced();
    st = createStage(wrap, { fov: 42, camPos: [0, 2, 16], target: [2, 0, 0], far: 600 });
    st.controls.enabled = false;
    const { scene } = st;

    scene.add(new THREE.AmbientLight(0x3a5570, 0.5));
    const sun = new THREE.DirectionalLight(0xffe8c4, 2.0); sun.position.set(-8, 6, 10); scene.add(sun);

    // Starfield
    const sp: number[] = [];
    for (let i = 0; i < 1600; i++) { const r = 80 + Math.random() * 180, th = Math.random() * 6.28, ph = Math.acos(2 * Math.random() - 1); sp.push(r * Math.sin(ph) * Math.cos(th), r * Math.cos(ph), r * Math.sin(ph) * Math.sin(th)); }
    const sg = new THREE.BufferGeometry(); sg.setAttribute('position', new THREE.Float32BufferAttribute(sp, 3));
    scene.add(new THREE.Points(sg, new THREE.PointsMaterial({ color: 0xd8f0ff, size: 0.7, transparent: true, opacity: 0.85 })));

    // Planet, lower-left, large
    planet = new THREE.Mesh(new THREE.SphereGeometry(6, 48, 48), new THREE.MeshStandardMaterial({ map: earthTex(), roughness: 0.7, metalness: 0.1 }));
    planet.position.set(-7, -6.5, -3); scene.add(planet);
    const atmo = new THREE.Mesh(new THREE.SphereGeometry(6.3, 48, 48), new THREE.MeshBasicMaterial({ color: 0x56b4e9, transparent: true, opacity: 0.12, side: THREE.BackSide }));
    atmo.position.copy(planet.position); scene.add(atmo);

    // Craft orbiting the planet
    craftPivot = new THREE.Group(); craftPivot.position.copy(planet.position); scene.add(craftPivot);
    craft = new THREE.Group(); craft.position.set(10, 4, 3); craftPivot.add(craft);
    const mWhite = new THREE.MeshStandardMaterial({ color: 0xe9edf2, roughness: 0.35, metalness: 0.15 });
    const mOrange = new THREE.MeshStandardMaterial({ color: 0xd55e00, roughness: 0.45, metalness: 0.12 });
    const mGlow = new THREE.MeshStandardMaterial({ color: 0x56b4e9, emissive: 0x56b4e9, emissiveIntensity: 1.4, roughness: 0.3 });
    const b1 = new THREE.Mesh(new THREE.CylinderGeometry(0.34, 0.38, 2.2, 16), mOrange); craft.add(b1);
    const b2 = new THREE.Mesh(new THREE.ConeGeometry(0.34, 0.7, 16), mWhite); b2.position.y = 1.45; craft.add(b2);
    const g = new THREE.Mesh(new THREE.BoxGeometry(0.3, 0.3, 0.16), mGlow); g.position.set(0, 0.4, 0.3); craft.add(g);
    const w = new THREE.Mesh(new THREE.BoxGeometry(1.3, 0.1, 0.5), mWhite); w.position.y = -0.6; craft.add(w);
    craft.rotation.z = -0.5;

    startLoop();
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      if (!reduced) { planet.rotation.y += dt * 0.04; craftPivot.rotation.z += dt * 0.08; craft.rotation.y += dt * 0.3; }
      st!.renderer.render(st!.scene, st!.camera);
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
  <div class="scrim" aria-hidden="true"></div>

  <div class="title">
    <h1>SANDBOX</h1>
    <p>A physics &amp; chemistry sandbox</p>
  </div>

  <nav class="menu">
    {#each items as it}
      <button class="mi" type="button">
        <span class="mk">{it.k}</span>
        <span class="md">{it.d}</span>
      </button>
    {/each}
  </nav>

  <footer class="foot"><span>SELECT A DESTINATION</span><span class="mk2">ORBITER 01 READY</span></footer>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; background: radial-gradient(circle at 60% 40%, #0c1626 0%, #070c16 55%, #03050a 100%); font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #eaf6ff); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .scrim { position: absolute; inset: 0; z-index: 5; pointer-events: none; background: linear-gradient(to right, rgba(3, 5, 10, 0.86) 0%, rgba(3, 5, 10, 0.5) 26%, rgba(3, 5, 10, 0) 52%); }

  .title { position: absolute; top: 20%; left: 8%; z-index: 10; }
  .title h1 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 84px; font-weight: 700; letter-spacing: 0.12em; color: #fff; line-height: 1; }
  .title p { margin: 8px 0 0; font-family: var(--font-mono, monospace); font-size: 12px; letter-spacing: 0.22em; color: var(--text-secondary, #7f9bb0); text-transform: uppercase; }

  .menu { position: absolute; left: 8%; bottom: 14%; z-index: 10; display: flex; flex-direction: column; min-width: 320px; }
  .mi { display: flex; align-items: baseline; gap: 16px; padding: 12px 2px; background: none; border: none; border-block-end: 1px solid rgba(120, 150, 190, 0.18); text-align: left; cursor: pointer; }
  .mi:hover { border-block-end-color: var(--accent-sky-blue, #56b4e9); }
  .mk { font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 18px; font-weight: 600; letter-spacing: 0.1em; color: #fff; min-width: 130px; }
  .md { font-size: 11px; letter-spacing: 0.04em; color: var(--text-secondary, #7f9bb0); }

  .foot { position: absolute; left: 0; right: 0; bottom: 0; z-index: 10; display: flex; justify-content: space-between; padding: 14px 26px; }
  .foot span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.14em; color: var(--text-disabled, #64788a); }
  .foot .mk2 { color: var(--accent-sky-blue, #56b4e9); }
</style>
