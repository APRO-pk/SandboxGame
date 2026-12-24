<!--
  The Vehicles screen: Satellite (worked out in one go), and Docking,
  Aircraft and Rover flying live. Keys while a live vehicle runs:
  docking W/S along the orbit, R/F up and down, A/D sideways;
  aircraft W/S stick, Shift/Ctrl throttle; rover W/S drive, Space brake.
-->
<script lang="ts">
  import { onMount, type ComponentProps } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import Frame from './Frame.svelte';
  import Satellite from './Satellite.svelte';
  import Docking from './Docking.svelte';
  import Aircraft from './Aircraft.svelte';
  import Rover from './Rover.svelte';
  import Base from './Base.svelte';
  import { call, on, type SatAsk, type SatReport, type VehicleControl, type VehicleStart, type VehicleSummary } from '../world/bridge';
  import { clock } from './fmt';

  type Tab = 'satellite' | 'docking' | 'aircraft' | 'rover' | 'base';
  let {
    initialTab = 'satellite',
    fixture = null,
    lowDetail = false,
    onerror,
  }: {
    initialTab?: Tab;
    /** Keeps the flat drawings for slow computers. */
    lowDetail?: boolean;
    fixture?: { sat: { ask: SatAsk; report: SatReport }; live: Partial<Record<Tab, VehicleSummary>>; base?: ComponentProps<typeof Base>['fixture'] } | null;
    onerror: (m: string) => void;
  } = $props();

  let tab = $state<Tab>(initialTab);
  let live = $state<VehicleSummary | null>(fixture?.live[initialTab] ?? null);
  const first = (t: Tab): VehicleStart['kind'] => (t === 'satellite' || t === 'base' ? 'docking' : t);
  const firstScenario = (t: Tab) => (t === 'aircraft' ? 'runway' : t === 'rover' ? '' : 'behind');
  // svelte-ignore state_referenced_locally
  let start = $state<VehicleStart>({ kind: first(initialTab), scenario: firstScenario(initialTab), design: 'trainer', world: 'moon', surface: 'regolith', slope_deg: 15 });
  let ctl = $state<VehicleControl>({ autopilot: false, warp: 1, thrust: [0, 0, 0], throttle: 0, stick: 0, brake: false, drive: 0, hold_altitude_m: 1500, hold_speed_m_s: 60 });

  const scenarios: Record<string, [string, string][]> = {
    docking: [['behind', '150 m behind'], ['below', '400 m behind and below'], ['drifting', 'Drifting past']],
    aircraft: [['runway', 'On the runway'], ['cruise', 'Cruising']],
  };

  onMount(() => (fixture ? undefined : on('vehicle', (s) => { if (s.kind === tab) live = s; })));

  function pick(t: Tab) {
    tab = t;
    live = fixture?.live[t] ?? null;
    if (t !== 'satellite' && t !== 'base') {
      start.kind = first(t);
      start.scenario = firstScenario(t);
    }
  }

  async function go() {
    try {
      live = await call('vehicle_start', $state.snapshot(start));
      ctl = { ...ctl, autopilot: false, warp: 1, thrust: [0, 0, 0], throttle: 0, stick: 0, brake: false, drive: 0 };
      if (live?.air && !live.air.on_ground) {
        ctl.throttle = 0.6;
        ctl.hold_altitude_m = Math.round(live.air.altitude_m);
        ctl.hold_speed_m_s = Math.round(live.air.speed_m_s);
      }
      send();
    } catch (e) {
      onerror(String(e));
    }
  }

  function send() {
    if (fixture) return;
    void call('vehicle_control', $state.snapshot(ctl)).catch((e) => onerror(String(e)));
  }

  const held = new Set<string>();
  function keys(e: KeyboardEvent, down: boolean) {
    if (!live || (e.target as HTMLElement)?.tagName === 'INPUT') return;
    const k = e.key.toLowerCase();
    if (down) held.add(k); else held.delete(k);
    const axis = (p: string, n: string) => (held.has(p) ? 1 : 0) - (held.has(n) ? 1 : 0);
    if (tab === 'docking') ctl.thrust = [axis('r', 'f'), axis('w', 's'), axis('d', 'a')];
    if (tab === 'aircraft') {
      ctl.stick = Math.max(-1, Math.min(1, ctl.stick + 0.05 * axis('s', 'w')));
      if (held.has('shift')) ctl.throttle = Math.min(1, ctl.throttle + 0.05);
      if (held.has('control')) ctl.throttle = Math.max(0, ctl.throttle - 0.05);
    }
    if (tab === 'rover') { ctl.drive = axis('w', 's'); ctl.brake = held.has(' '); }
    send();
  }
</script>

<svelte:window onkeydown={(e) => keys(e, true)} onkeyup={(e) => keys(e, false)} />

<div class="backdrop" aria-hidden="true"></div>
<div class="vehicles">
  <div class="bar">
    <Toolbar label="Vehicles">
      {#each [['satellite', 'Satellite'], ['docking', 'Docking'], ['aircraft', 'Aircraft'], ['rover', 'Rover'], ['base', 'Base']] as [id, name] (id)}
        <Button pressed={tab === id} onclick={() => pick(id as Tab)}>{name}</Button>
      {/each}
    </Toolbar>
    {#if live}<span class={["status", { failed: live.failed, ended: live.ended && !live.failed }]}>{live.outcome} · {clock(live.t_s)}</span>{/if}
  </div>

  {#if tab === 'satellite'}
    <Satellite fixture={fixture?.sat ?? null} {onerror} />
  {:else if tab === 'base'}
    <Base fixture={fixture?.base ?? null} {onerror} />
  {:else}
    <div class="setup">
      <Frame label="Start">
        <div class="row">
          {#if tab === 'docking' || tab === 'aircraft'}
            <label>Start <select bind:value={start.scenario}>{#each scenarios[tab] as [id, name] (id)}<option value={id}>{name}</option>{/each}</select></label>
          {/if}
          {#if tab === 'aircraft'}
            <label>Aircraft <select bind:value={start.design}><option value="trainer">Light trainer</option><option value="airliner">Airliner</option></select></label>
          {/if}
          {#if tab === 'rover'}
            <label>World <select bind:value={start.world}><option value="earth">Earth</option><option value="moon">Moon</option><option value="mars">Mars</option></select></label>
            <label>Ground <select bind:value={start.surface}><option value="rock">Rock</option><option value="regolith">Regolith</option><option value="sand">Sand</option></select></label>
            <label>Hill <input type="number" min="0" max="45" step="1" bind:value={start.slope_deg} /> °</label>
            <label>Motor torque <input type="number" min="50" max="2000" step="50" bind:value={start.rover_torque_nm} placeholder="400" /> N·m</label>
            <label>Centre of mass height <input type="number" min="0.3" max="2.5" step="0.1" bind:value={start.rover_com_height_m} placeholder="1.0" /> m</label>
          {/if}
          <Button primary onclick={go}>{live ? 'Start again' : 'Start'}</Button>
        </div>
      </Frame>
      {#if live}
        <Frame label="Controls">
          <div class="row">
            <Button pressed={ctl.autopilot} onclick={() => { ctl.autopilot = !ctl.autopilot; send(); }}>{tab === 'rover' ? 'Drive to the end' : 'Autopilot'}</Button>
            {#each [1, 4, 16] as w (w)}<Button pressed={ctl.warp === w} onclick={() => { ctl.warp = w; send(); }}>{w}×</Button>{/each}
            {#if tab === 'aircraft'}
              <label>Throttle <input type="range" min="0" max="1" step="0.05" bind:value={ctl.throttle} oninput={send} /></label>
              <label>Stick <input type="range" min="-1" max="1" step="0.05" bind:value={ctl.stick} oninput={send} /></label>
              <Button pressed={ctl.brake} onclick={() => { ctl.brake = !ctl.brake; send(); }}>Brakes</Button>
              {#if ctl.autopilot}
                <label>Hold height <input type="number" step="100" bind:value={ctl.hold_altitude_m} onchange={send} /> m</label>
                <label>Hold speed <input type="number" step="5" bind:value={ctl.hold_speed_m_s} onchange={send} /> m/s</label>
              {/if}
            {/if}
            {#if tab === 'rover'}
              <label>Drive <input type="range" min="-1" max="1" step="0.1" bind:value={ctl.drive} oninput={send} /></label>
              <Button pressed={ctl.brake} onclick={() => { ctl.brake = !ctl.brake; send(); }}>Brake</Button>
            {/if}
          </div>
          <p class="keys">
            {#if tab === 'docking'}Keys: W/S toward or away along the orbit, R/F up or down, A/D sideways.
            {:else if tab === 'aircraft'}Keys: W/S nose down or up, Shift/Ctrl throttle up or down.
            {:else}Keys: W/S drive forward or back, Space to brake.{/if}
          </p>
        </Frame>
      {/if}
    </div>
    {#if live?.dock}<Docking v={live} />{/if}
    {#if live?.air}<Aircraft v={live} />{/if}
    {#if live?.rover}
      {#if !lowDetail}
        <div class="scene3d" aria-label="The rover on its course, in 3D">
          {#await import('../hud/RoverScene.svelte') then m}<m.default v={live} />{:catch e}<p class="keys">The 3D view could not start here ({String(e)}).</p>{/await}
        </div>
      {/if}
      <Rover v={live} />
    {/if}
  {/if}
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: -1;
    background: radial-gradient(ellipse at 70% 20%, #12263f 0%, #070c15 60%), #070c15;
    background-image: linear-gradient(rgba(86, 180, 233, 0.05) 1px, transparent 1px), linear-gradient(90deg, rgba(86, 180, 233, 0.05) 1px, transparent 1px), radial-gradient(ellipse at 70% 20%, #12263f 0%, #070c15 60%);
    background-size: 40px 40px, 40px 40px, auto;
  }
  .vehicles { display: grid; gap: 16px; pointer-events: auto; color: var(--text-primary); }
  .bar { display: flex; align-items: center; gap: 16px; }
  .status { font-size: 14px; font-weight: 600; color: var(--text-secondary); }
  .status.failed { color: var(--status-critical); }
  .status.ended { color: var(--status-good); }
  .setup { display: grid; grid-template-columns: auto 1fr; gap: 16px; align-items: start; }
  .row { display: flex; flex-wrap: wrap; gap: 10px 14px; align-items: center; }
  label { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--text-secondary); }
  input[type='number'] { width: 70px; }
  input, select { font: inherit; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid var(--glass-edge); padding: 2px 4px; }
  option { background: #0e1a2b; }
  .keys { font-size: 12px; color: var(--text-secondary); margin: 8px 0 0; }
  .scene3d { position: relative; block-size: min(48vh, 440px); min-block-size: 300px; overflow: hidden; border-radius: 6px; }
</style>
