<script lang="ts">
  /*
    Live orbital map: a real-time Three.js solar system — a GLSL plasma sun with a
    corona, procedurally-textured planets on inclined orbits, moons, a gas-giant
    ring, an instanced asteroid belt and an Earth->Mars transfer arc. Planet tags
    are projected from each body's live 3D position with a leader line. Panels are
    solid chamfered engine panels (no glassmorphism); the only glow is the real
    3D sun light. All colours derive from assets/tokens/colors.json, and motion is
    gated behind prefers-reduced-motion.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';

  interface Planet {
    id: string; name: string; sub: string; vel: string; travel: string;
    orbitR: number; speed: number; incl: number; radius: number; angle: number;
    tex: 'earth' | 'mars' | 'giant' | 'rock'; major: boolean;
    moon?: boolean; phobos?: boolean; rings?: boolean; off: [number, number];
  }
  const PLANETS: Planet[] = [
    { id: 'mercury', name: 'MERCURY', sub: '0.39 AU // INNER PROBE', vel: '47.4 km/s', travel: '105 DAYS',
      orbitR: 12, speed: 0.55, incl: 0.08, radius: 0.85, angle: 1.1, tex: 'rock', major: false, off: [26, -44] },
    { id: 'earth', name: 'EARTH', sub: '1.00 AU // LEO 250 km', vel: '29.8 km/s', travel: 'ORIGIN',
      orbitR: 21, speed: 0.28, incl: 0.02, radius: 1.55, angle: 0.35, tex: 'earth', major: true, moon: true, off: [28, -46] },
    { id: 'mars', name: 'MARS', sub: '1.52 AU // transfer 4,280 m/s', vel: '24.1 km/s', travel: '259 DAYS',
      orbitR: 31, speed: 0.17, incl: 0.05, radius: 1.25, angle: 2.35, tex: 'mars', major: true, phobos: true, off: [28, -46] },
    { id: 'giant', name: 'CRUSADER', sub: '5.20 AU // GAS GIANT', vel: '13.1 km/s', travel: '2.7 YEARS',
      orbitR: 48, speed: 0.08, incl: -0.04, radius: 3.1, angle: -0.85, tex: 'giant', major: true, rings: true, off: [28, -46] },
  ];

  interface Tag { p: Planet; sx: number; sy: number; tx: number; ty: number; shown: boolean; }
  let tags = $state<Tag[]>(PLANETS.map((p) => ({ p, sx: 0, sy: 0, tx: 0, ty: 0, shown: false })));
  let filters = $state({ labels: true, orbits: true, routes: true, belt: true });

  let wrap: HTMLDivElement;
  let reduced = false;
  let raf = 0;
  let renderer: THREE.WebGLRenderer | undefined;
  let scene: THREE.Scene, camera: THREE.PerspectiveCamera, controls: OrbitControls;
  const clock = new THREE.Clock();
  let simTime = 0;

  let sunUniforms: { uTime: { value: number } };
  let sunRings: THREE.Group, orbitRings: THREE.Group, belt: THREE.InstancedMesh, routeGroup: THREE.Group;
  const pGroups: Record<string, THREE.Group> = {};
  const pMeshes: Record<string, THREE.Mesh> = {};
  let moon: THREE.Mesh, iss: THREE.Mesh, phobos: THREE.Mesh, transferArc: THREE.Line, ship: THREE.Mesh;

  // Procedural planet textures (token-derived, zero external assets)
  function planetTex(type: Planet['tex']): THREE.CanvasTexture {
    const c = document.createElement('canvas'); c.width = 512; c.height = 256;
    const x = c.getContext('2d')!;
    const R = (n: number) => Math.random() * n;
    if (type === 'earth') {
      x.fillStyle = '#2A6FB0'; x.fillRect(0, 0, 512, 256);
      x.fillStyle = '#009E73';
      for (let i = 0; i < 18; i++) { x.beginPath(); x.ellipse(R(512), 36 + R(184), 24 + R(44), 14 + R(26), R(1), 0, 6.28); x.fill(); }
      x.fillStyle = 'rgba(233,237,242,0.34)';
      for (let i = 0; i < 28; i++) { x.beginPath(); x.ellipse(R(512), R(256), 35 + R(50), 5 + R(9), 0.15, 0, 6.28); x.fill(); }
    } else if (type === 'mars') {
      x.fillStyle = '#A8420F'; x.fillRect(0, 0, 512, 256);
      for (let i = 0; i < 40; i++) { x.fillStyle = i % 2 ? 'rgba(58,36,24,0.35)' : 'rgba(238,138,60,0.28)'; x.beginPath(); x.ellipse(R(512), R(256), 18 + R(48), 8 + R(18), R(1), 0, 6.28); x.fill(); }
      x.fillStyle = 'rgba(233,237,242,0.72)'; x.fillRect(0, 0, 512, 12);
    } else if (type === 'giant') {
      const bands = ['#937A52', '#5E6B7D', '#363D47', '#B89B6A', '#5C3A26', '#4A5059', '#A97752'];
      for (let y = 0; y < 256; y += 16) { x.fillStyle = bands[(y / 16) % bands.length]; x.fillRect(0, y, 512, 18); }
      x.fillStyle = 'rgba(213,94,0,0.5)'; x.beginPath(); x.ellipse(320, 152, 34, 18, 0, 0, 6.28); x.fill();
    } else {
      x.fillStyle = '#6B737E'; x.fillRect(0, 0, 512, 256);
      for (let i = 0; i < 55; i++) { x.fillStyle = 'rgba(20,23,28,0.35)'; x.beginPath(); x.arc(R(512), R(256), 3 + R(14), 0, 6.28); x.fill(); }
    }
    return new THREE.CanvasTexture(c);
  }

  function glowTex(inner: string, outer: string): THREE.CanvasTexture {
    const c = document.createElement('canvas'); c.width = 256; c.height = 256;
    const x = c.getContext('2d')!;
    const g = x.createRadialGradient(128, 128, 6, 128, 128, 128);
    g.addColorStop(0, inner); g.addColorStop(0.35, outer); g.addColorStop(1, 'rgba(0,0,0,0)');
    x.fillStyle = g; x.fillRect(0, 0, 256, 256);
    return new THREE.CanvasTexture(c);
  }

  const SUN_VERT = `varying vec3 vN; varying vec3 vP;
    void main(){ vN = normalize(normalMatrix*normal); vP = position;
    gl_Position = projectionMatrix*modelViewMatrix*vec4(position,1.0); }`;
  const SUN_FRAG = `uniform float uTime; varying vec3 vN; varying vec3 vP;
    float hash(vec3 p){ p=fract(p*0.3183099+0.1); p*=17.0; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); }
    float noise(vec3 x){ vec3 i=floor(x); vec3 f=fract(x); f=f*f*(3.0-2.0*f);
      return mix(mix(mix(hash(i+vec3(0,0,0)),hash(i+vec3(1,0,0)),f.x),mix(hash(i+vec3(0,1,0)),hash(i+vec3(1,1,0)),f.x),f.y),
                 mix(mix(hash(i+vec3(0,0,1)),hash(i+vec3(1,0,1)),f.x),mix(hash(i+vec3(0,1,1)),hash(i+vec3(1,1,1)),f.x),f.y),f.z); }
    void main(){ float n=noise(vP*1.15+vec3(uTime*0.35,-uTime*0.22,uTime*0.18));
      float n2=noise(vP*2.6-vec3(uTime*0.45)); float pl=clamp(n*0.65+n2*0.45,0.0,1.0);
      vec3 col=mix(vec3(0.55,0.22,0.04),vec3(0.95,0.68,0.18),smoothstep(0.2,0.65,pl));
      col=mix(col,vec3(1.0,0.96,0.68),smoothstep(0.65,0.95,pl));
      float rim=pow(1.0-max(0.0,dot(vN,vec3(0.0,0.0,1.0))),2.2); col+=vec3(1.0,0.85,0.35)*rim*0.75;
      gl_FragColor=vec4(col,1.0); }`;

  function build() {
    const W = wrap.clientWidth, H = wrap.clientHeight;
    scene = new THREE.Scene();
    camera = new THREE.PerspectiveCamera(44, W / H, 0.1, 600);
    camera.position.set(22, 26, 46);
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setSize(W, H); renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.toneMapping = THREE.ACESFilmicToneMapping; renderer.toneMappingExposure = 1.05;
    wrap.appendChild(renderer.domElement);

    controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true; controls.dampingFactor = 0.06;
    controls.minDistance = 18; controls.maxDistance = 120;
    controls.autoRotate = !reduced; controls.autoRotateSpeed = 0.28;

    scene.add(new THREE.AmbientLight(0x4a6988, 0.55));
    const sunLight = new THREE.PointLight(0xffe2a8, 2.8, 220, 0.4); scene.add(sunLight);

    // Starfield
    const starPos: number[] = [];
    for (let i = 0; i < 1400; i++) {
      const r = 120 + Math.random() * 160, th = Math.random() * 6.28, ph = Math.acos(2 * Math.random() - 1);
      starPos.push(r * Math.sin(ph) * Math.cos(th), r * Math.cos(ph), r * Math.sin(ph) * Math.sin(th));
    }
    const starGeo = new THREE.BufferGeometry();
    starGeo.setAttribute('position', new THREE.Float32BufferAttribute(starPos, 3));
    scene.add(new THREE.Points(starGeo, new THREE.PointsMaterial({ color: 0xd8f0ff, size: 0.7, transparent: true, opacity: 0.8 })));

    // Shader sun + corona + rings
    sunUniforms = { uTime: { value: 0 } };
    scene.add(new THREE.Mesh(new THREE.SphereGeometry(5.2, 48, 48),
      new THREE.ShaderMaterial({ vertexShader: SUN_VERT, fragmentShader: SUN_FRAG, uniforms: sunUniforms })));
    const corona = new THREE.Sprite(new THREE.SpriteMaterial({
      map: glowTex('rgba(255,210,130,0.9)', 'rgba(240,130,30,0.5)'), transparent: true, opacity: 0.9, blending: THREE.AdditiveBlending }));
    corona.scale.set(26, 26, 1); scene.add(corona);
    sunRings = new THREE.Group();
    [6.4, 7.3].forEach((rad, i) => {
      const ring = new THREE.Mesh(new THREE.RingGeometry(rad, rad + 0.06, 96),
        new THREE.MeshBasicMaterial({ color: 0x9ceeff, side: THREE.DoubleSide, transparent: true, opacity: i === 0 ? 0.42 : 0.24 }));
      ring.rotation.x = Math.PI / 2 + (i === 1 ? 0.25 : 0); sunRings.add(ring);
    });
    scene.add(sunRings);

    // Orbits + planets
    orbitRings = new THREE.Group(); scene.add(orbitRings);
    PLANETS.forEach((p) => {
      const grp = new THREE.Group(); scene.add(grp); pGroups[p.id] = grp;
      const pts: THREE.Vector3[] = [];
      for (let i = 0; i <= 128; i++) { const a = (i / 128) * 6.28; pts.push(new THREE.Vector3(Math.cos(a) * p.orbitR, Math.sin(a) * p.orbitR * p.incl, Math.sin(a) * p.orbitR)); }
      const line = new THREE.Line(new THREE.BufferGeometry().setFromPoints(pts),
        new THREE.LineBasicMaterial({ color: p.major ? 0x56b4e9 : 0x456b82, transparent: true, opacity: p.major ? 0.6 : 0.3 }));
      orbitRings.add(line);

      const mesh = new THREE.Mesh(new THREE.SphereGeometry(p.radius, 32, 32),
        new THREE.MeshStandardMaterial({ map: planetTex(p.tex), roughness: 0.65, metalness: 0.1 }));
      grp.add(mesh); pMeshes[p.id] = mesh;

      if (p.moon) {
        const mRing = new THREE.Mesh(new THREE.RingGeometry(3.2, 3.25, 48),
          new THREE.MeshBasicMaterial({ color: 0x56b4e9, side: THREE.DoubleSide, transparent: true, opacity: 0.42 }));
        mRing.rotation.x = Math.PI / 2; grp.add(mRing);
        moon = new THREE.Mesh(new THREE.SphereGeometry(0.38, 16, 16), new THREE.MeshStandardMaterial({ color: 0xcbd5e1, roughness: 0.9 })); grp.add(moon);
        iss = new THREE.Mesh(new THREE.OctahedronGeometry(0.18, 0), new THREE.MeshBasicMaterial({ color: 0x009e73 })); grp.add(iss);
      }
      if (p.phobos) { phobos = new THREE.Mesh(new THREE.DodecahedronGeometry(0.2, 0), new THREE.MeshStandardMaterial({ color: 0xb09888, roughness: 0.9 })); grp.add(phobos); }
      if (p.rings) {
        const rings = new THREE.Mesh(new THREE.RingGeometry(p.radius * 1.4, p.radius * 2.35, 64),
          new THREE.MeshBasicMaterial({ color: 0xc2a988, side: THREE.DoubleSide, transparent: true, opacity: 0.42 }));
        rings.rotation.x = Math.PI / 2.3; grp.add(rings);
      }
    });

    // Instanced asteroid belt
    belt = new THREE.InstancedMesh(new THREE.DodecahedronGeometry(0.22, 0),
      new THREE.MeshStandardMaterial({ color: 0x6e7887, roughness: 0.85, flatShading: true }), 360);
    const dummy = new THREE.Object3D();
    for (let i = 0; i < 360; i++) {
      const a = Math.random() * 6.28, r = 38 + Math.random() * 4;
      dummy.position.set(Math.cos(a) * r, (Math.random() - 0.5) * 1.5, Math.sin(a) * r);
      dummy.rotation.set(Math.random() * 6, Math.random() * 6, Math.random() * 6);
      dummy.scale.setScalar(0.4 + Math.random() * 0.9); dummy.updateMatrix(); belt.setMatrixAt(i, dummy.matrix);
    }
    scene.add(belt);

    // Earth->Mars transfer arc + ship marker
    routeGroup = new THREE.Group(); scene.add(routeGroup);
    transferArc = new THREE.Line(new THREE.BufferGeometry(),
      new THREE.LineDashedMaterial({ color: 0xf0e442, dashSize: 0.8, gapSize: 0.5, transparent: true, opacity: 0.85 }));
    routeGroup.add(transferArc);
    ship = new THREE.Mesh(new THREE.OctahedronGeometry(0.42, 0), new THREE.MeshBasicMaterial({ color: 0xe69f00 }));
    routeGroup.add(ship);

    startLoop();
  }

  function updateArc() {
    const e = pGroups['earth'].position, m = pGroups['mars'].position;
    const mid = e.clone().add(m).multiplyScalar(0.5); mid.y += 8; mid.multiplyScalar(1.12);
    const curve = new THREE.QuadraticBezierCurve3(e.clone(), mid, m.clone());
    const pts = curve.getPoints(60);
    transferArc.geometry.setFromPoints(pts); transferArc.computeLineDistances();
    const tp = (Math.sin(simTime * 0.3) * 0.5 + 0.5);
    ship.position.copy(curve.getPoint(tp));
  }

  function project() {
    if (!renderer) return;
    const W = wrap.clientWidth, H = wrap.clientHeight, v = new THREE.Vector3();
    tags = tags.map((t) => {
      v.copy(pGroups[t.p.id].position).project(camera);
      const shown = filters.labels && v.z < 1;
      const sx = (v.x * 0.5 + 0.5) * W, sy = (-v.y * 0.5 + 0.5) * H;
      const tx = Math.max(12, Math.min(W - 182, sx + t.p.off[0]));
      const ty = Math.max(66, Math.min(H - 92, sy + t.p.off[1]));
      return { ...t, sx, sy, tx, ty, shown };
    });
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      if (!reduced) { simTime += dt; sunUniforms.uTime.value = clock.elapsedTime; sunRings.rotation.y = clock.elapsedTime * 0.08; belt.rotation.y = simTime * 0.03; }
      PLANETS.forEach((p) => {
        const a = p.angle + simTime * p.speed * 0.25;
        pGroups[p.id].position.set(Math.cos(a) * p.orbitR, Math.sin(a) * p.orbitR * p.incl, Math.sin(a) * p.orbitR);
        if (!reduced) pMeshes[p.id].rotation.y += dt * 0.25;
      });
      if (moon) moon.position.set(Math.cos(simTime * 1.4) * 3.2, 0, Math.sin(simTime * 1.4) * 3.2);
      if (iss) iss.position.set(Math.cos(simTime * 3.2) * 2.1, 0.35, Math.sin(simTime * 3.2) * 2.1);
      if (phobos) phobos.position.set(Math.cos(simTime * 2.1) * 2.0, 0.2, Math.sin(simTime * 2.1) * 2.0);
      updateArc();
      orbitRings.visible = filters.orbits; routeGroup.visible = filters.routes; belt.visible = filters.belt;
      controls.update();
      renderer!.render(scene, camera);
      project();
    };
    tick();
  }

  function toggle(k: keyof typeof filters) { filters = { ...filters, [k]: !filters[k] }; }

  onMount(() => {
    reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    build();
    const onResize = () => {
      if (!renderer) return;
      const W = wrap.clientWidth, H = wrap.clientHeight;
      camera.aspect = W / H; camera.updateProjectionMatrix(); renderer.setSize(W, H);
    };
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  });
  onDestroy(() => { cancelAnimationFrame(raf); renderer?.dispose(); renderer?.domElement.remove(); });
</script>

<div class="stage">
  <div class="viewport" bind:this={wrap}></div>

  <svg class="leaders" aria-hidden="true">
    {#each tags as t (t.p.id)}
      {#if t.shown}
        <line x1={t.sx} y1={t.sy} x2={t.tx} y2={t.ty + 18} stroke="rgba(86,180,233,0.55)" stroke-width="1" />
        <circle cx={t.sx} cy={t.sy} r="3" fill="none" stroke="var(--accent-sky-blue)" stroke-width="1" />
      {/if}
    {/each}
  </svg>

  {#each tags as t (t.p.id)}
    <button class={['tag', { hidden: !t.shown }]} style="left:{t.tx}px; top:{t.ty}px" type="button">
      <span class="tn">{t.p.name}</span>
      <span class="ts">{t.p.sub}</span>
      <span class="tm">VEL {t.p.vel}   {t.p.travel}</span>
    </button>
  {/each}

  <header class="ident">
    <h2>SYSTEM MAP</h2>
    <div class="sub"><span>SOL SYSTEM</span><span>4 BODIES</span><span>ROUTE #3 ACTIVE</span></div>
  </header>

  <!-- Left: trade route -->
  <aside class="panel route">
    <div class="ph"><i></i>TRADE ROUTE #3</div>
    <div class="rline"><span>CURRENT</span><b>Earth, low orbit</b></div>
    <div class="rline"><span>WAYPOINT</span><b>Lunar Gateway</b></div>
    <div class="rline"><span>BURN</span><b>Trans-Mars injection</b></div>
    <div class="rline"><span>ARRIVE</span><b>Mars, Jezero orbit</b></div>
    <div class="rfoot"><span>Δv TOTAL</span><b>4,280 m/s</b></div>
  </aside>

  <!-- Right: filters -->
  <aside class="panel filter">
    <div class="ph"><i></i>FILTER</div>
    {#each [['labels', 'Labels'], ['orbits', 'Orbits'], ['routes', 'Routes'], ['belt', 'Asteroid belt']] as [k, label]}
      <button class={['frow', { off: !filters[k as keyof typeof filters] }]} type="button" onclick={() => toggle(k as keyof typeof filters)}>
        <span class="box">{filters[k as keyof typeof filters] ? '✓' : ''}</span>{label}
      </button>
    {/each}
  </aside>

  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7" /><path d="M93 1 H99 V7" /><path d="M99 93 V99 H93" /><path d="M7 99 H1 V93" />
  </svg>

  <footer class="timeline">
    <span>T+000d</span>
    <div class="track"><i style="left:0%"></i><i style="left:34%"></i><i style="left:62%"></i><i class="now" style="left:18%"></i></div>
    <span>T+259d</span>
    <div class="sysmark">SOL SYSTEM</div>
  </footer>
</div>

<style>
  .stage {
    position: absolute; inset: 0; overflow: hidden;
    background: radial-gradient(circle at 52% 46%, #101e2d 0%, #09111a 48%, #05080d 100%);
    font-family: var(--font-ui, 'Inter', system-ui, sans-serif); color: var(--text-primary, #eaf6ff);
  }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .leaders { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 10; }

  .tag {
    position: absolute; z-index: 12; display: flex; flex-direction: column; gap: 2px;
    padding: 6px 9px; text-align: left; cursor: pointer;
    background: rgba(8, 17, 26, 0.7); border: 1px solid rgba(120, 150, 190, 0.26);
    clip-path: polygon(0 0, calc(100% - 9px) 0, 100% 9px, 100% 100%, 9px 100%, 0 calc(100% - 9px));
    font: inherit; color: inherit; white-space: nowrap;
  }
  .tag.hidden { display: none; }
  .tn { font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 11px; font-weight: 700; letter-spacing: 0.14em; color: #fff; }
  .ts { font-family: var(--font-mono, 'JetBrains Mono', monospace); font-size: 9px; color: var(--accent-sky-blue, #56b4e9); }
  .tm { font-family: var(--font-mono, monospace); font-size: 8.5px; color: var(--text-disabled, #7f9bb0); }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 { margin: 0; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.08em; color: var(--text-secondary, #7f9bb0); }

  .panel {
    position: absolute; z-index: 14; width: 212px; padding: 12px 13px;
    background: rgba(7, 12, 21, 0.86); border: 1px solid rgba(120, 150, 190, 0.22);
    clip-path: polygon(0 0, calc(100% - 12px) 0, 100% 12px, 100% 100%, 12px 100%, 0 calc(100% - 12px));
  }
  .route { left: 22px; top: 92px; }
  .filter { right: 22px; top: 92px; width: 170px; }
  .ph { display: flex; align-items: center; gap: 8px; font-family: var(--font-mono, monospace); font-size: 10px; font-weight: 700; letter-spacing: 0.16em; color: var(--text-secondary, #c9d3e2); margin-bottom: 10px; }
  .ph i { width: 16px; height: 2px; background: var(--accent-sky-blue, #56b4e9); }
  .rline { display: flex; flex-direction: column; gap: 1px; padding: 5px 0; border-block-end: 1px solid rgba(120, 150, 190, 0.12); }
  .rline span { font-family: var(--font-mono, monospace); font-size: 8.5px; letter-spacing: 0.12em; color: var(--text-disabled, #7f9bb0); }
  .rline b { font-size: 12px; font-weight: 500; color: #fff; }
  .rfoot { display: flex; justify-content: space-between; align-items: baseline; margin-top: 9px; }
  .rfoot span { font-family: var(--font-mono, monospace); font-size: 9px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .rfoot b { font-family: var(--font-mono, monospace); font-size: 16px; font-weight: 700; color: var(--accent-yellow, #f0e442); }

  .frow {
    display: flex; align-items: center; gap: 9px; width: 100%; padding: 7px 0;
    background: none; border: none; cursor: pointer; text-align: left;
    font-family: var(--font-ui, inherit); font-size: 11px; letter-spacing: 0.04em; color: var(--text-primary, #eaf6ff);
  }
  .frow .box { width: 15px; height: 15px; display: grid; place-items: center; font-size: 10px; color: var(--accent-sky-blue, #56b4e9); border: 1px solid rgba(120, 150, 190, 0.4); }
  .frow.off { color: var(--text-disabled, #64788a); }
  .frow.off .box { color: transparent; }

  .brackets { position: absolute; inset: 10px; width: calc(100% - 20px); height: calc(100% - 20px); z-index: 13; pointer-events: none; }
  .brackets path { fill: none; stroke: rgba(150, 180, 210, 0.5); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .timeline {
    position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; align-items: center; gap: 14px;
    padding: 14px 24px; background: linear-gradient(to top, rgba(5, 9, 14, 0.9), transparent);
  }
  .timeline > span { font-family: var(--font-mono, monospace); font-size: 10px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .track { position: relative; flex: 0 0 420px; height: 2px; background: rgba(120, 150, 190, 0.3); }
  .track i { position: absolute; top: -3px; width: 8px; height: 8px; background: var(--text-secondary, #7f9bb0); transform: translateX(-50%); }
  .track i.now { top: -5px; width: 12px; height: 12px; background: var(--accent-sky-blue, #56b4e9); }
  .sysmark { margin-left: auto; font-family: var(--font-display, 'Space Grotesk', sans-serif); font-size: 18px; font-weight: 700; letter-spacing: 0.18em; color: rgba(210, 230, 246, 0.7); }
</style>
