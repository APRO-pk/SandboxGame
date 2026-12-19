<!--
  The HUD over the native wgpu world, built from the glass kit.
  - A click on empty space picks a part; a drag on empty space turns the view,
    and the wheel zooms. Neither ever lands on a panel.
  - The inspector follows the selected part every frame (`frame` event).
  - The flight gauges update from the 20 Hz `summary` event.
  - Panel rectangles are reported so wgpu can blur the world under them.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Panel from './glass/Panel.svelte';
  import Button from './glass/Button.svelte';
  import Toolbar from './glass/Toolbar.svelte';
  import Gauge from './glass/Gauge.svelte';
  import List from './glass/List.svelte';
  import Tooltip from './glass/Tooltip.svelte';
  import TierRow from './glass/TierRow.svelte';
  import Inspector from './glass/Inspector.svelte';
  import { MATERIALS } from './materials';
  import { call, inApp, on, reportPanels, type FlightSummary, type FrameInfo, type View } from './world/bridge';

  let frame = $state<FrameInfo | null>(null);
  let summary = $state<FlightSummary | null>(null);
  let blur = $state(true);
  let lowDetail = $state(false);
  let fps = $state(0);
  let crafts = $state<string[]>([]);
  let saveName = $state('My rocket');
  let message = $state('');
  let material = $state(0);
  let viewport = $state({ width: window.innerWidth, height: window.innerHeight, rtl: false });
  let view: View = { yaw_deg: 37, pitch_deg: 2, distance_m: 70 };

  async function refreshCrafts() {
    crafts = (await call('list_crafts')) ?? [];
  }

  async function save() {
    try {
      const info = await call('save_craft', { name: saveName.trim() });
      if (info) message = `Saved “${info.name}” (${info.parts} parts).`;
      await refreshCrafts();
    } catch (e) {
      message = String(e);
    }
  }

  async function load(name: string) {
    try {
      const info = await call('load_craft', { name });
      if (info) message = `Loaded “${info.name}”.`;
    } catch (e) {
      message = String(e);
    }
  }

  onMount(() => {
    let times: number[] = [];
    const stops = [
      on('frame', (f) => {
        frame = f;
        times.push(f.frame_ms);
        if (times.length > 30) times = times.slice(-30);
        fps = Math.round(1000 / (times.reduce((a, b) => a + b, 0) / times.length));
      }),
      on('summary', (s) => (summary = s)),
      on('autosaved', (c) => (message = `Autosaved ${c.parts} parts.`)),
    ];
    void refreshCrafts();

    const observer = new ResizeObserver(reportPanels);
    document.querySelectorAll('.panel').forEach((p) => observer.observe(p));
    const resize = () => {
      viewport = { ...viewport, width: window.innerWidth, height: window.innerHeight };
      reportPanels();
    };
    window.addEventListener('resize', resize);
    reportPanels();

    // Empty space belongs to the 3D world: a click picks, a drag turns the
    // view, the wheel zooms.
    let drag: { x: number; y: number; moved: boolean } | null = null;
    const onWorld = (e: Event) => !(e.target as Element).closest('.panel');
    const down = (e: PointerEvent) => {
      if (onWorld(e)) drag = { x: e.clientX, y: e.clientY, moved: false };
    };
    const move = async (e: PointerEvent) => {
      if (!drag) return;
      const dx = e.clientX - drag.x;
      const dy = e.clientY - drag.y;
      if (!drag.moved && Math.hypot(dx, dy) < 4) return;
      drag = { x: e.clientX, y: e.clientY, moved: true };
      view = { ...view, yaw_deg: view.yaw_deg - dx * 0.4, pitch_deg: view.pitch_deg + dy * 0.3 };
      view = (await call('set_view', view)) ?? view;
    };
    const up = (e: PointerEvent) => {
      if (drag && !drag.moved) void call('pick', { x: e.clientX, y: e.clientY });
      drag = null;
    };
    const wheel = async (e: WheelEvent) => {
      if (!onWorld(e)) return;
      view = { ...view, distance_m: view.distance_m * Math.exp(e.deltaY * 0.001) };
      view = (await call('set_view', view)) ?? view;
    };
    window.addEventListener('pointerdown', down);
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('wheel', wheel, { passive: true });
    return () => {
      stops.forEach((s) => s());
      observer.disconnect();
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointerdown', down);
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('wheel', wheel);
    };
  });

  // The inspector moves every frame, so its rectangle is reported after each move.
  $effect(() => {
    void frame?.anchor;
    void tick().then(reportPanels);
  });

  const phase = $derived(summary?.phase ?? 'building');
  const apsides = $derived(summary?.apsides_km ?? null);
  const inOrbit = $derived(apsides !== null && apsides[0] > 140);
</script>

<main>
  <div class="top">
    <Panel title="Build">
      <Toolbar label="Build">
        <Button primary disabled={phase !== 'ready'} onclick={() => call('launch')}>Launch</Button>
        <Tooltip text="Blurs the world behind the panels. Off is faster on slow computers.">
          <Button pressed={blur} onclick={() => { blur = !blur; void call('set_blur', { on: blur }); }}>Blur</Button>
        </Tooltip>
        <Tooltip text="No shadows and no blur, for slow computers.">
          <Button pressed={lowDetail} onclick={() => { lowDetail = !lowDetail; void call('set_low_detail', { on: lowDetail }); }}>Low detail</Button>
        </Tooltip>
      </Toolbar>
    </Panel>
  </div>

  <div class="library">
    <Panel title="Crafts">
      <List label="Saved crafts" items={crafts.map((c) => ({ id: c, label: c }))} onpick={(c) => load(c.id)} empty="No saved crafts yet." />
      <form class="save" onsubmit={(e) => { e.preventDefault(); void save(); }}>
        <input aria-label="Craft name" bind:value={saveName} maxlength="64" />
        <Button onclick={save}>Save</Button>
      </form>
      {#if message}<p class="message" role="status">{message}</p>{/if}
    </Panel>
  </div>

  {#if frame?.selected}
    <Inspector anchor={frame.anchor} visible={frame.anchor_visible} title="Inspector" {viewport}>
      <p class="name">{frame.selected}</p>
      <TierRow
        current={MATERIALS[material]}
        next={MATERIALS[material + 1] ?? null}
        onprev={material > 0 ? () => material-- : undefined}
        onnext={() => material++}
      />
    </Inspector>
  {/if}

  <div class="gauges">
    <Panel title="Flight">
      {#if summary}
        <p class="phase" data-bad={phase === 'crashed' || phase === 'failed'}><span>Phase</span><span>{phase}</span></p>
        <Gauge label="Altitude" value={summary.altitude_m / 1000} unit="km" digits={1} min={0} max={300} />
        <Gauge label="Speed" value={summary.speed_m_s} unit="m/s" min={0} max={7800} />
        <Gauge label="Orbit low point" value={apsides ? apsides[0] : null} unit="km" status={inOrbit ? 'good' : 'normal'} />
        <Gauge label="Frame rate" value={fps} unit="fps" status={fps > 0 && fps < 30 ? 'warning' : 'normal'} />
      {:else}
        <p class="hint">{inApp ? 'Starting the world…' : 'Open in the app to see the world.'}</p>
      {/if}
    </Panel>
  </div>
</main>

<style>
  main {
    position: relative;
    height: 100%;
  }
  .top {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-start: 16px;
  }
  .library {
    position: absolute;
    inset-block-start: 16px;
    inset-inline-end: 16px;
    inline-size: 240px;
  }
  .gauges {
    position: absolute;
    inset-inline-start: 16px;
    inset-block-end: 16px;
    inline-size: 260px;
    display: grid;
    gap: 4px;
  }
  .gauges :global(.panel) {
    display: grid;
    gap: 6px;
  }
  .phase {
    display: flex;
    justify-content: space-between;
    margin: 0;
  }
  .phase span:first-child {
    color: var(--text-secondary);
  }
  .phase span:last-child {
    text-transform: capitalize;
  }
  .phase[data-bad='true'] span:last-child {
    color: var(--status-critical);
    font-weight: 600;
  }
  .name {
    margin: 0 0 6px;
    font-weight: 600;
  }
  .hint,
  .message {
    margin: 0;
    font-size: 13px;
    color: var(--text-secondary);
  }
  .message {
    margin-block-start: 8px;
  }
  .save {
    display: flex;
    gap: 8px;
    margin-block-start: 8px;
  }
  input {
    flex: 1;
    min-inline-size: 0;
    font: inherit;
    color: inherit;
    background: rgba(0, 0, 0, 0.25);
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 4px 8px;
  }
  input:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
