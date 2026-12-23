<script lang="ts">
  /*
    Live rover scene: the rover on its real course. The hill is the course
    profile the app drives on (distance and height, to true scale, so a 15°
    slope looks like 15°), the rover sits at its simulated distance and tilts
    with the ground under it, and the line behind it is where it has been.
    The readings are the simulation's, with the slope shown against the
    angles where this rover tips over or loses grip. The ground takes the
    colour of the world it is on. Brackets come from the rover's 3D box.
    Token-derived colours; no motion beyond what the simulation moves.
  */
  import { onMount, onDestroy } from 'svelte';
  import * as THREE from 'three';
  import { createStage, projView, type Stage } from './three/stage';
  import type { VehicleSummary } from '../world/bridge';

  let { v }: { v: VehicleSummary } = $props();
  const r = $derived(v.rover!);
  const fmt = (x: number, d = 0) => x.toLocaleString('en-US', { maximumFractionDigits: d, minimumFractionDigits: d });
  const grip = $derived((Math.atan(r.friction) * 180) / Math.PI);
  const limit = $derived(Math.min(r.tip_slope_deg, grip));
  const progress = $derived(r.length_m > 0 ? Math.min(1, Math.max(0, r.x_m / r.length_m)) : 0);

  // Ground colours by world, from the token ramps (ground_pad, ablative, sand_coast).
  const GROUND: Record<string, number> = { moon: 0x7a766c, mars: 0x82553a, earth: 0xb89b6a };
  const SKY: Record<string, string> = {
    moon: 'linear-gradient(to bottom, #03050A 0%, #0C1220 60%, #141C2E 100%)',
    mars: 'linear-gradient(to bottom, #D9855C 0%, #9A5A62 40%, #5A3A5E 75%, #2B2140 100%)',
    earth: 'linear-gradient(to bottom, #2A6FB0 0%, #73A9DB 55%, #D2E6F6 100%)',
  };
  const world = $derived(r.world.toLowerCase().includes('mars') ? 'mars' : r.world.toLowerCase().includes('earth') ? 'earth' : 'moon');

  let wrap: HTMLDivElement;
  let raf = 0;
  let st: Stage | undefined;
  let rover: THREE.Group;
  let terrain: THREE.Mesh | undefined;
  let trail: THREE.Line;
  let heading = $state(0);
  let bbox = $state({ x: 0, y: 0, w: 0, h: 0, shown: false });
  let builtFor = '';
  const corners: THREE.Vector3[] = [];

  /** Height of the course at a distance, m, from the profile. */
  function heightAt(x: number): number {
    const p = v.profile;
    if (!p.length) return 0;
    if (x <= p[0][0]) return p[0][1];
    for (let i = 1; i < p.length; i++) {
      if (x <= p[i][0]) {
        const [x0, h0] = p[i - 1], [x1, h1] = p[i];
        return h0 + ((h1 - h0) * (x - x0)) / Math.max(1e-6, x1 - x0);
      }
    }
    return p[p.length - 1][1];
  }

  /** The course as a strip of ground 12 m wide, with flat ground around it. */
  function buildTerrain() {
    const scene = st!.scene;
    if (terrain) { scene.remove(terrain); terrain.geometry.dispose(); }
    const L = Math.max(10, r.length_m);
    const seg = Math.min(200, Math.max(20, v.profile.length * 2));
    const geo = new THREE.PlaneGeometry(L + 80, 60, seg, 12);
    const pos = geo.attributes.position as THREE.BufferAttribute;
    for (let i = 0; i < pos.count; i++) {
      const gx = pos.getX(i) + L / 2; // along the course, m
      const gz = pos.getY(i);
      const h = heightAt(Math.min(L, Math.max(0, gx)));
      // The course is exact within 6 m of its centre line; beyond, the ground eases back to the base.
      const off = Math.max(0, Math.abs(gz) - 6);
      pos.setZ(i, h * Math.exp(-off / 8));
    }
    geo.computeVertexNormals();
    terrain = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ color: GROUND[world], roughness: 0.98, metalness: 0.02, flatShading: true }));
    terrain.rotation.x = -Math.PI / 2;
    // Plane x runs from -(L+80)/2; shifting by L/2 puts course distance 0 at world x 0.
    terrain.position.x = L / 2;
    terrain.receiveShadow = true;
    scene.add(terrain);
    builtFor = `${world}|${L}|${v.profile.length}|${v.profile[v.profile.length - 1]?.[1] ?? 0}`;
  }

  function build() {
    st = createStage(wrap, { fov: 40, camPos: [-10, 6, 14], target: [0, 1, 0], minD: 5, maxD: 60, maxPolar: Math.PI * 0.48, shadows: true, exposure: 1.1, far: 600 });
    const { scene } = st;
    scene.add(new THREE.AmbientLight(world === 'moon' ? 0x8592a6 : 0xd9855c, 0.55));
    const key = new THREE.DirectionalLight(0xfff1c2, 1.6);
    key.position.set(-20, 26, 12); key.castShadow = true;
    key.shadow.mapSize.set(1024, 1024);
    const d = 20; key.shadow.camera.left = -d; key.shadow.camera.right = d; key.shadow.camera.top = d; key.shadow.camera.bottom = -d;
    key.shadow.camera.far = 120; key.shadow.bias = -0.0006;
    scene.add(key); scene.add(key.target);
    buildTerrain();

    // A six-wheeled rover about 3 m long: body, mast and wheels.
    rover = new THREE.Group(); scene.add(rover);
    const mBody = new THREE.MeshStandardMaterial({ color: 0xe9edf2, roughness: 0.45, metalness: 0.15 });
    const mDark = new THREE.MeshStandardMaterial({ color: 0x23282f, roughness: 0.8, metalness: 0.2 });
    const mPanel = new THREE.MeshStandardMaterial({ color: 0x0f3a50, roughness: 0.4, metalness: 0.4 });
    const add = (m: THREE.Mesh, x: number, y: number, z: number) => { m.position.set(x, y, z); m.castShadow = true; rover.add(m); return m; };
    add(new THREE.Mesh(new THREE.BoxGeometry(2.6, 0.55, 1.5), mBody), 0, 1.0, 0);
    add(new THREE.Mesh(new THREE.BoxGeometry(2.4, 0.05, 1.7), mPanel), 0, 1.3, 0);
    add(new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, 1.1, 8), mDark), 0.9, 1.85, 0);
    add(new THREE.Mesh(new THREE.BoxGeometry(0.35, 0.22, 0.3), mBody), 0.9, 2.45, 0);
    for (const x of [-1.05, 0, 1.05]) for (const z of [-0.95, 0.95]) {
      const w = add(new THREE.Mesh(new THREE.CylinderGeometry(0.4, 0.4, 0.3, 16), mDark), x, 0.4, z);
      w.rotation.x = Math.PI / 2;
    }
    const bb = new THREE.Box3().setFromObject(rover);
    for (const xx of [bb.min.x, bb.max.x]) for (const yy of [bb.min.y, bb.max.y]) for (const zz of [bb.min.z, bb.max.z]) corners.push(new THREE.Vector3(xx, yy, zz));

    trail = new THREE.Line(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: 0x56b4e9, transparent: true, opacity: 0.85 }));
    scene.add(trail);
    pose();
    startLoop();
  }

  /** Puts the rover where the simulation has it, tilted with the ground. */
  function pose() {
    if (!st || !rover) return;
    const want = `${world}|${Math.max(10, r.length_m)}|${v.profile.length}|${v.profile[v.profile.length - 1]?.[1] ?? 0}`;
    if (want !== builtFor) buildTerrain();
    const x = r.x_m;
    const h = heightAt(x);
    const ahead = heightAt(x + 0.5), behind = heightAt(x - 0.5);
    const tilt = Math.atan2(ahead - behind, 1);
    const prev = rover.position.clone();
    rover.position.set(x, h, 0);
    rover.rotation.z = tilt;
    // The camera follows by the same step, so the player's angle is kept.
    const step = rover.position.clone().sub(prev);
    st.camera.position.add(step);
    st.controls.target.add(step);
    const pts = v.trail.map(([d, ht]) => new THREE.Vector3(d, ht + 0.06, 0));
    if (pts.length > 1) trail.geometry.setFromPoints(pts);
  }

  $effect(() => {
    void v;
    pose();
  });

  function updateBrackets() {
    if (!st) return;
    const W = wrap.clientWidth, H = wrap.clientHeight;
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity, any = false;
    for (const c of corners) {
      const p = projView(c.clone().applyMatrix4(rover.matrixWorld), st.camera, W, H);
      if (!p.visible) continue;
      any = true;
      minX = Math.min(minX, p.x); minY = Math.min(minY, p.y); maxX = Math.max(maxX, p.x); maxY = Math.max(maxY, p.y);
    }
    bbox = any ? { x: minX - 12, y: minY - 12, w: maxX - minX + 24, h: maxY - minY + 24, shown: true } : { ...bbox, shown: false };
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
  }

  onMount(() => {
    build();
    const ro = new ResizeObserver(() => { if (wrap.clientWidth && wrap.clientHeight) st?.resize(); });
    ro.observe(wrap);
    return () => ro.disconnect();
  });
  onDestroy(() => { cancelAnimationFrame(raf); st?.dispose(); });
</script>

<div class="stage" style="background: {SKY[world]}">
  <div class="viewport" bind:this={wrap}></div>

  {#if bbox.shown}
    <svg class="brk" style="left:{bbox.x}px; top:{bbox.y}px; width:{bbox.w}px; height:{bbox.h}px" viewBox="0 0 {bbox.w} {bbox.h}" aria-hidden="true">
      <path d="M0 14 V0 H14" /><path d="M{bbox.w - 14} 0 H{bbox.w} V14" />
      <path d="M{bbox.w} {bbox.h - 14} V{bbox.h} H{bbox.w - 14}" /><path d="M14 {bbox.h} H0 V{bbox.h - 14}" />
    </svg>
    <div class="ctx" style="left:{bbox.x + bbox.w + 12}px; top:{bbox.y}px">
      <div class="ctitle">{v.outcome}</div>
      <div class="cdesc">{fmt(r.speed_m_s, 2)} m/s on a {fmt(r.slope_deg, 0)}° slope{r.slipping ? ', slipping' : ''}</div>
    </div>
  {/if}

  <header class="ident">
    <h2>Rover</h2>
    <div class="sub"><span>{r.world}</span><span>{r.surface}</span><span>{fmt(v.t_s, 0)} s</span></div>
  </header>

  <div class="minimap" role="img" aria-label="Course progress: {fmt(r.x_m, 0)} of {fmt(r.length_m, 0)} m">
    <span>Course</span>
    <div class="track"><i style="inline-size: {progress * 100}%"></i></div>
    <b>{fmt(r.x_m, 0)} / {fmt(r.length_m, 0)} m</b>
  </div>

  <div class="dial" aria-hidden="true">
    <svg viewBox="0 0 100 100">
      <circle cx="50" cy="50" r="44" class="d-ring" />
      {#each Array(12) as _, i (i)}
        <line x1="50" y1="8" x2="50" y2="14" class="d-tick" transform="rotate({i * 30} 50 50)" />
      {/each}
      <line x1="50" y1="50" x2="50" y2="14" class="d-needle" transform="rotate({heading} 50 50)" />
    </svg>
    <b>{heading}</b><span>Camera</span>
  </div>

  <div class="band">
    <div class="r"><span>Speed</span><b>{fmt(r.speed_m_s, 2)}<small>m/s</small></b></div>
    <div class="r"><span>Slope</span><b class={{ warn: r.slope_deg > limit * 0.8 }}>{fmt(r.slope_deg, 0)}<small>° of {fmt(limit, 0)}° limit</small></b></div>
    <div class="r"><span>Tips over at</span><b>{fmt(r.tip_slope_deg, 0)}<small>°</small></b></div>
    <div class="r"><span>Grip lost at</span><b class={{ warn: r.slipping }}>{fmt(grip, 0)}<small>°{r.slipping ? ' slipping' : ''}</small></b></div>
    <div class="r"><span>Battery</span><b class={{ warn: r.battery_pct < 15 }}>{fmt(r.battery_pct, 0)}<small>%</small></b></div>
    <div class="r"><span>Gravity</span><b>{fmt(r.gravity_m_s2, 2)}<small>m/s²</small></b></div>
    <span class="hint">Drag to look around. Heights and slopes are to scale.</span>
  </div>
</div>

<style>
  .stage { position: absolute; inset: 0; overflow: hidden; font-family: inherit; color: var(--text-primary); }
  .viewport { position: absolute; inset: 0; z-index: 1; }
  .viewport :global(canvas) { display: block; width: 100%; height: 100%; }
  .brk { position: absolute; z-index: 11; pointer-events: none; overflow: visible; }
  .brk path { fill: none; stroke: var(--text-primary); stroke-width: 2; opacity: 0.9; }
  .ctx { position: absolute; z-index: 13; inline-size: 200px; pointer-events: none; padding: 6px 9px; background: var(--surface-scrim-strong); }
  .ctitle { font-size: 13px; font-weight: 600; }
  .cdesc { font-size: 12px; color: var(--text-secondary); }
  .ident { position: absolute; top: 14px; left: 18px; z-index: 14; padding: 6px 10px; background: var(--surface-scrim); }
  .ident h2 { margin: 0; font-size: 20px; font-weight: 600; letter-spacing: 0.04em; }
  .ident .sub { display: flex; gap: 14px; margin-top: 2px; font-size: 12px; color: var(--text-secondary); }
  .minimap { position: absolute; top: 14px; right: 18px; z-index: 14; inline-size: 200px; display: grid; gap: 6px; padding: 8px 10px; background: var(--surface-scrim-strong); font-size: 12px; }
  .minimap span { color: var(--text-secondary); }
  .track { block-size: 6px; background: var(--surface-track); }
  .track i { display: block; block-size: 100%; background: var(--accent-sky-blue); }
  .dial { position: absolute; right: 26px; bottom: 76px; z-index: 14; inline-size: 84px; text-align: center; }
  .dial svg { inline-size: 84px; block-size: 84px; }
  .d-ring, .d-tick { fill: none; stroke: var(--text-secondary); stroke-width: 1.5; }
  .d-needle { stroke: var(--text-primary); stroke-width: 2.5; }
  .dial b { position: absolute; top: 30px; left: 0; right: 0; font-size: 18px; font-weight: 600; }
  .dial span { display: block; font-size: 11px; color: var(--text-secondary); margin-top: -4px; }
  .band { position: absolute; left: 0; right: 0; bottom: 0; z-index: 14; display: flex; flex-wrap: wrap; align-items: center; gap: 10px 26px; padding: 10px 20px; background: var(--surface-scrim-strong); }
  .band .r { display: flex; flex-direction: column; gap: 1px; }
  .band .r span { font-size: 11px; color: var(--text-secondary); }
  .band .r b { font-size: 17px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .band .r b.warn { color: var(--status-warning); }
  .band .r b small { font-size: 11px; font-weight: 400; margin-left: 3px; color: var(--text-secondary); }
  .band .hint { margin-left: auto; font-size: 11px; color: var(--text-secondary); }
</style>
