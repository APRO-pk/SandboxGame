<script lang="ts">
  /*
    Live orbital map of the real Solar System on a date: the planets sit where
    the app's ephemeris puts them (`world_solar`), each orbit is drawn at its
    mean distance, and the dashed arc is the Hohmann transfer from Earth to the
    picked planet with the trip time and Δv the app works out. Distances are
    squeezed on a log scale so Mercury and Neptune fit on one screen, and the
    planets are not drawn to size (the panel says so). The sun's surface and
    the camera drift are the only motion, and both stop under reduced motion.
    All colours derive from assets/tokens/colors.json.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
  import type { SolarView, PlanetView } from '../world/bridge';

  let {
    view,
    picked = 'mars',
    onpick = () => {},
  }: { view: SolarView; picked?: string; onpick?: (id: string) => void } = $props();

  type Tex = 'earth' | 'mars' | 'giant' | 'rock';
  const texOf = (id: string): Tex =>
    id === 'earth' ? 'earth' : id === 'mars' ? 'mars' : ['jupiter', 'saturn', 'uranus', 'neptune'].includes(id) ? 'giant' : 'rock';
  /** Squeezes 0.4 to 30 AU into 13 to 66 scene units, keeping the order and the widening gaps. */
  const R = (au: number) => 8 + 58 * (Math.log10(1 + au * 3) / Math.log10(1 + 31 * 3));
  /** Planet sizes on a gentle log scale: not to size, but bigger planets look bigger. */
  const size = (km: number) => 0.55 + 0.55 * Math.max(0, Math.log10(km / 1000));
  const fmt = (v: number, d = 0) => v.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d });
  const date = $derived(new Date(Date.UTC(2000, 0, 1, 12) + view.days_since_j2000 * 86_400_000).toISOString().slice(0, 10));
  const target = $derived(view.planets.find((p) => p.id === picked && p.id !== 'earth') ?? null);
  const earth = $derived(view.planets.find((p) => p.id === 'earth') ?? null);

  interface Tag { p: PlanetView; sx: number; sy: number; tx: number; ty: number; shown: boolean; }
  let tags = $state<Tag[]>([]);
  let filters = $state({ labels: true, orbits: true, routes: true, belt: true });

  let wrap: HTMLDivElement;
  let reduced = false;
  let raf = 0;
  let renderer: THREE.WebGLRenderer | undefined;
  let scene: THREE.Scene, camera: THREE.PerspectiveCamera, controls: OrbitControls;
  const clock = new THREE.Clock();

  let sunUniforms: { uTime: { value: number } };
  let sunRings: THREE.Group, orbitRings: THREE.Group, belt: THREE.InstancedMesh, routeGroup: THREE.Group;
  const pGroups: Record<string, THREE.Group> = {};
  const pMeshes: Record<string, THREE.Mesh> = {};
  let transferArc: THREE.Line;

  /** Where a planet is in the scene: its real direction from the Sun, its distance squeezed. */
  function place(p: PlanetView): THREE.Vector3 {
    const [x, y] = p.at_au;
    const r = Math.hypot(x, y);
    const k = r > 0 ? R(r) / r : 0;
    return new THREE.Vector3(x * k, 0, -y * k);
  }

  function planetTex(type: Tex): THREE.CanvasTexture {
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
    camera = new THREE.PerspectiveCamera(44, W / H, 0.1, 800);
    camera.position.set(30, 62, 96);
    renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setSize(W, H); renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.toneMapping = THREE.ACESFilmicToneMapping; renderer.toneMappingExposure = 1.05;
    wrap.appendChild(renderer.domElement);

    controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true; controls.dampingFactor = 0.06;
    controls.minDistance = 24; controls.maxDistance = 220;
    controls.autoRotate = !reduced; controls.autoRotateSpeed = 0.18;

    scene.add(new THREE.AmbientLight(0x4a6988, 0.6));
    scene.add(new THREE.PointLight(0xffe2a8, 2.8, 400, 0.25));

    const starPos: number[] = [];
    for (let i = 0; i < 1400; i++) {
      const r = 260 + Math.random() * 200, th = Math.random() * 6.28, ph = Math.acos(2 * Math.random() - 1);
      starPos.push(r * Math.sin(ph) * Math.cos(th), r * Math.cos(ph), r * Math.sin(ph) * Math.sin(th));
    }
    const starGeo = new THREE.BufferGeometry();
    starGeo.setAttribute('position', new THREE.Float32BufferAttribute(starPos, 3));
    scene.add(new THREE.Points(starGeo, new THREE.PointsMaterial({ color: 0xd8f0ff, size: 0.8, transparent: true, opacity: 0.8 })));

    sunUniforms = { uTime: { value: 0 } };
    scene.add(new THREE.Mesh(new THREE.SphereGeometry(4.2, 48, 48),
      new THREE.ShaderMaterial({ vertexShader: SUN_VERT, fragmentShader: SUN_FRAG, uniforms: sunUniforms })));
    const corona = new THREE.Sprite(new THREE.SpriteMaterial({
      map: glowTex('rgba(255,210,130,0.9)', 'rgba(240,130,30,0.5)'), transparent: true, opacity: 0.9, blending: THREE.AdditiveBlending }));
    corona.scale.set(20, 20, 1); scene.add(corona);
    sunRings = new THREE.Group(); scene.add(sunRings);

    orbitRings = new THREE.Group(); scene.add(orbitRings);
    for (const p of view.planets) {
      const grp = new THREE.Group(); scene.add(grp); pGroups[p.id] = grp;
      const ring = R(p.orbit_au);
      const pts: THREE.Vector3[] = [];
      for (let i = 0; i <= 160; i++) { const a = (i / 160) * 6.28; pts.push(new THREE.Vector3(Math.cos(a) * ring, 0, Math.sin(a) * ring)); }
      const major = p.id === 'earth' || p.id === picked;
      orbitRings.add(new THREE.Line(new THREE.BufferGeometry().setFromPoints(pts),
        new THREE.LineBasicMaterial({ color: major ? 0x56b4e9 : 0x456b82, transparent: true, opacity: major ? 0.65 : 0.32 })));
      const mesh = new THREE.Mesh(new THREE.SphereGeometry(size(p.radius_km), 32, 32),
        new THREE.MeshStandardMaterial({ map: planetTex(texOf(p.id)), roughness: 0.65, metalness: 0.1 }));
      grp.add(mesh); pMeshes[p.id] = mesh;
      if (p.id === 'saturn') {
        const rings = new THREE.Mesh(new THREE.RingGeometry(size(p.radius_km) * 1.4, size(p.radius_km) * 2.3, 64),
          new THREE.MeshBasicMaterial({ color: 0xc2a988, side: THREE.DoubleSide, transparent: true, opacity: 0.45 }));
        rings.rotation.x = Math.PI / 2.3; grp.add(rings);
      }
    }

    // The main asteroid belt lies between about 2.1 and 3.3 AU; the rocks are an illustration of where, not a count.
    belt = new THREE.InstancedMesh(new THREE.DodecahedronGeometry(0.22, 0),
      new THREE.MeshStandardMaterial({ color: 0x6e7887, roughness: 0.85, flatShading: true }), 420);
    const dummy = new THREE.Object3D();
    for (let i = 0; i < 420; i++) {
      const a = Math.random() * 6.28, r = R(2.1 + Math.random() * 1.2);
      dummy.position.set(Math.cos(a) * r, (Math.random() - 0.5) * 1.2, Math.sin(a) * r);
      dummy.rotation.set(Math.random() * 6, Math.random() * 6, Math.random() * 6);
      dummy.scale.setScalar(0.4 + Math.random() * 0.9); dummy.updateMatrix(); belt.setMatrixAt(i, dummy.matrix);
    }
    scene.add(belt);

    routeGroup = new THREE.Group(); scene.add(routeGroup);
    transferArc = new THREE.Line(new THREE.BufferGeometry(),
      new THREE.LineDashedMaterial({ color: 0xf0e442, dashSize: 1.2, gapSize: 0.7, transparent: true, opacity: 0.9 }));
    routeGroup.add(transferArc);

    placePlanets();
    startLoop();
  }

  /** Moves every planet to the date's position and redraws the transfer. */
  function placePlanets() {
    for (const p of view.planets) pGroups[p.id]?.position.copy(place(p));
    updateArc();
  }

  /** Half an ellipse from Earth's orbit, leaving from where Earth is now, to the target's orbit on the far side. */
  function updateArc() {
    if (!transferArc) return;
    if (!earth || !target) { transferArc.visible = false; return; }
    const r1 = Math.hypot(...earth.at_au), r2 = target.orbit_au;
    const a = (r1 + r2) / 2, e = Math.abs(r2 - r1) / (r1 + r2);
    const start = Math.atan2(-earth.at_au[1], earth.at_au[0]);
    const outward = r2 > r1;
    const pts: THREE.Vector3[] = [];
    for (let i = 0; i <= 90; i++) {
      const nu = (i / 90) * Math.PI;
      // From perihelion when going out, from aphelion when going in.
      const r = outward ? (a * (1 - e * e)) / (1 + e * Math.cos(nu)) : (a * (1 - e * e)) / (1 - e * Math.cos(nu));
      const th = start + nu;
      const k = R(r);
      pts.push(new THREE.Vector3(Math.cos(th) * k, 0.2, Math.sin(th) * k));
    }
    transferArc.geometry.setFromPoints(pts); transferArc.computeLineDistances();
    transferArc.visible = true;
  }

  function project() {
    if (!renderer) return;
    const W = wrap.clientWidth, H = wrap.clientHeight, v = new THREE.Vector3();
    tags = view.planets.map((p, i) => {
      v.copy(pGroups[p.id]?.position ?? new THREE.Vector3()).project(camera);
      const shown = filters.labels && v.z < 1;
      const sx = (v.x * 0.5 + 0.5) * W, sy = (-v.y * 0.5 + 0.5) * H;
      const tx = Math.max(12, Math.min(W - 190, sx + 22));
      const ty = Math.max(66, Math.min(H - 92, sy + (i % 2 ? 10 : -50)));
      return { p, sx, sy, tx, ty, shown };
    });
  }

  function startLoop() {
    const tick = () => {
      raf = requestAnimationFrame(tick);
      const dt = Math.min(0.05, clock.getDelta());
      if (!reduced) {
        sunUniforms.uTime.value = clock.elapsedTime;
        for (const id in pMeshes) pMeshes[id].rotation.y += dt * 0.25;
      }
      orbitRings.visible = filters.orbits; routeGroup.visible = filters.routes; belt.visible = filters.belt;
      controls.update();
      renderer!.render(scene, camera);
      project();
    };
    tick();
  }

  function toggle(k: keyof typeof filters) { filters = { ...filters, [k]: !filters[k] }; }

  // A new date or a new pick moves the planets and the arc without rebuilding the scene.
  $effect(() => {
    void view; void picked;
    if (renderer) placePlanets();
  });

  onMount(() => {
    reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches || document.documentElement.dataset.reducedMotion === 'true';
    build();
    const ro = new ResizeObserver(() => {
      if (!renderer) return;
      const W = wrap.clientWidth, H = wrap.clientHeight;
      if (!W || !H) return;
      camera.aspect = W / H; camera.updateProjectionMatrix(); renderer.setSize(W, H);
    });
    ro.observe(wrap);
    return () => ro.disconnect();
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
    <button class={['tag', { hidden: !t.shown, on: t.p.id === picked }]} style="left:{t.tx}px; top:{t.ty}px" type="button" aria-pressed={t.p.id === picked} onclick={() => onpick(t.p.id)}>
      <span class="tn">{t.p.name}</span>
      <span class="ts">{fmt(t.p.from_sun_au, 2)} AU from the Sun</span>
      <span class="tm">{t.p.id === 'earth' ? 'You are here' : `${fmt(t.p.light_minutes, 1)} light-minutes from Earth`}</span>
    </button>
  {/each}

  <header class="ident">
    <h2>Solar System</h2>
    <div class="sub"><span>{date}</span><span>{view.planets.length} planets</span><span>drag to turn, wheel to zoom</span></div>
  </header>

  <aside class="panel route" aria-label="Transfer from Earth">
    <div class="ph"><i></i>Transfer from Earth</div>
    {#if target}
      <div class="rline"><span>To</span><b>{target.name}</b></div>
      <div class="rline"><span>Trip, Hohmann</span><b>{fmt(target.transfer_days)} days</b></div>
      <div class="rline"><span>Distance now</span><b>{fmt(target.from_earth_au, 2)} AU</b></div>
      <div class="rline"><span>Radio delay now</span><b>{fmt(target.light_minutes, 1)} min</b></div>
      <div class="rfoot"><span>Δv, both burns</span><b>{fmt(target.transfer_dv_km_s, 1)} km/s</b></div>
      <p class="fine">The arc leaves from where Earth is today. To arrive, {target.name} must be the right distance ahead at launch.</p>
    {:else}
      <p class="fine">Pick a planet to see the trip from Earth.</p>
    {/if}
  </aside>

  <aside class="panel filter" aria-label="Show">
    <div class="ph"><i></i>Show</div>
    {#each [['labels', 'Labels'], ['orbits', 'Orbits'], ['routes', 'Transfer'], ['belt', 'Asteroid belt']] as [k, label] (k)}
      <button class={['frow', { off: !filters[k as keyof typeof filters] }]} type="button" aria-pressed={filters[k as keyof typeof filters]} onclick={() => toggle(k as keyof typeof filters)}>
        <span class="box">{filters[k as keyof typeof filters] ? '✓' : ''}</span>{label}
      </button>
    {/each}
  </aside>

  <svg class="brackets" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
    <path d="M1 7 V1 H7" /><path d="M93 1 H99 V7" /><path d="M99 93 V99 H93" /><path d="M7 99 H1 V93" />
  </svg>

  <footer class="timeline">
    <span>Distances squeezed to fit; directions from the Sun are real. Planets not to size.</span>
  </footer>
</div>

<style>
  .stage {
    position: absolute; inset: 0; overflow: hidden;
    background: radial-gradient(circle at 52% 46%, #101e2d 0%, #09111a 48%, #05080d 100%);
    font-family: inherit; color: var(--text-primary, #eaf6ff);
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
  .tn { font-family: inherit; font-size: 11px; font-weight: 700; letter-spacing: 0.06em; color: var(--text-primary); }
  .tag.on { border-color: var(--accent-orange); }
  .fine { margin: 10px 0 0; font-size: 11px; line-height: 1.4; color: var(--text-secondary); }
  .ts { font-family: inherit; font-size: 11px; color: var(--accent-sky-blue, #56b4e9); }
  .tm { font-family: inherit; font-size: 11px; color: var(--text-disabled, #7f9bb0); }

  .ident { position: absolute; top: 18px; left: 22px; z-index: 14; }
  .ident h2 { margin: 0; font-family: inherit; font-size: 22px; font-weight: 700; letter-spacing: 0.08em; color: #fff; }
  .ident .sub { display: flex; gap: 16px; margin-top: 4px; }
  .ident .sub span { font-family: inherit; font-size: 11px; letter-spacing: 0.08em; color: var(--text-secondary, #7f9bb0); }

  .panel {
    position: absolute; z-index: 14; width: 212px; padding: 12px 13px;
    background: rgba(7, 12, 21, 0.86); border: 1px solid rgba(120, 150, 190, 0.22);
    clip-path: polygon(0 0, calc(100% - 12px) 0, 100% 12px, 100% 100%, 12px 100%, 0 calc(100% - 12px));
  }
  .route { left: 22px; top: 92px; }
  .filter { right: 22px; top: 92px; width: 170px; }
  .ph { display: flex; align-items: center; gap: 8px; font-family: inherit; font-size: 11px; font-weight: 700; letter-spacing: 0.16em; color: var(--text-secondary, #c9d3e2); margin-bottom: 10px; }
  .ph i { width: 16px; height: 2px; background: var(--accent-sky-blue, #56b4e9); }
  .rline { display: flex; flex-direction: column; gap: 1px; padding: 5px 0; border-block-end: 1px solid rgba(120, 150, 190, 0.12); }
  .rline span { font-family: inherit; font-size: 11px; letter-spacing: 0.12em; color: var(--text-disabled, #7f9bb0); }
  .rline b { font-size: 12px; font-weight: 500; color: #fff; }
  .rfoot { display: flex; justify-content: space-between; align-items: baseline; margin-top: 9px; }
  .rfoot span { font-family: inherit; font-size: 11px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
  .rfoot b { font-family: inherit; font-size: 16px; font-weight: 700; color: var(--accent-yellow, #f0e442); }

  .frow {
    display: flex; align-items: center; gap: 9px; width: 100%; padding: 7px 0;
    background: none; border: none; cursor: pointer; text-align: left;
    font-family: inherit; font-size: 11px; letter-spacing: 0.04em; color: var(--text-primary, #eaf6ff);
  }
  .frow .box { width: 15px; height: 15px; display: grid; place-items: center; font-size: 11px; color: var(--accent-sky-blue, #56b4e9); border: 1px solid rgba(120, 150, 190, 0.4); }
  .frow.off { color: var(--text-disabled, #64788a); }
  .frow.off .box { color: transparent; }

  .brackets { position: absolute; inset: 10px; width: calc(100% - 20px); height: calc(100% - 20px); z-index: 13; pointer-events: none; }
  .brackets path { fill: none; stroke: rgba(150, 180, 210, 0.5); stroke-width: 0.4; vector-effect: non-scaling-stroke; }

  .timeline {
    position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; align-items: center; gap: 14px;
    padding: 14px 24px; background: linear-gradient(to top, rgba(5, 9, 14, 0.9), transparent);
  }
  .timeline > span { font-family: inherit; font-size: 11px; letter-spacing: 0.1em; color: var(--text-disabled, #7f9bb0); }
</style>
