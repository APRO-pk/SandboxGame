<!--
  Phase 1 spike HUD: glass panels over the native wgpu world.
  - Clicks on empty space go to the world (`pick`), never to the panels.
  - The inspector follows the selected part's screen anchor every frame.
  - Panel rectangles are reported so wgpu can blur the world under them.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Panel from './glass/Panel.svelte';
  import { call, inApp, onFrame, reportPanels, type Frame } from './world/bridge';

  let frame: Frame | null = $state(null);
  let blur = $state(true);
  let fps = $state(0);

  const km = (m: number) => (m / 1000).toFixed(1);

  onMount(() => {
    let times: number[] = [];
    const stop = onFrame((f) => {
      frame = f;
      times.push(f.frame_ms);
      if (times.length > 30) times = times.slice(-30);
      fps = Math.round(1000 / (times.reduce((a, b) => a + b, 0) / times.length));
    });
    const observer = new ResizeObserver(reportPanels);
    document.querySelectorAll('.panel').forEach((p) => observer.observe(p));
    window.addEventListener('resize', reportPanels);
    reportPanels();
    // A click that lands on no panel belongs to the 3D world.
    const down = (e: PointerEvent) => {
      if ((e.target as Element).closest('.panel')) return;
      void call<string | null>('pick', { x: e.clientX, y: e.clientY });
    };
    window.addEventListener('pointerdown', down);
    return () => {
      stop();
      observer.disconnect();
      window.removeEventListener('pointerdown', down);
    };
  });

  // The inspector moves every frame, so its rectangle is reported after each move.
  $effect(() => {
    void frame?.anchor;
    void tick().then(reportPanels);
  });

  function toggleBlur() {
    blur = !blur;
    void call('set_blur', { on: blur });
  }

  const inspectorStyle = $derived.by(() => {
    const a = frame?.anchor;
    if (!a) return 'display: none';
    // Sit to the right of the part, kept on screen.
    const x = Math.min(Math.max(a[0] + 24, 8), window.innerWidth - 248);
    const y = Math.min(Math.max(a[1] - 40, 80), window.innerHeight - 160);
    return `left: ${x}px; top: ${y}px`;
  });
</script>

<main>
  <div class="toolbar">
    <Panel title="Build">
      <button type="button" disabled={frame?.phase !== 'ready'} onclick={() => call('launch')}>Launch</button>
      <button type="button" aria-pressed={blur} onclick={toggleBlur}>Blur {blur ? 'on' : 'off'}</button>
    </Panel>
  </div>

  {#if frame?.selected}
    <div class="inspector" style={inspectorStyle}>
      <Panel title="Inspector">
        <p class="name">{frame.selected}</p>
        <p class="hint">Click empty space to deselect.</p>
      </Panel>
    </div>
  {/if}

  <div class="gauges">
    <Panel title="Flight">
      {#if frame}
        <dl>
          <dt>Phase</dt><dd>{frame.phase}</dd>
          <dt>Altitude</dt><dd>{km(frame.altitude_m)} km</dd>
          <dt>Speed</dt><dd>{frame.speed_m_s.toFixed(0)} m/s</dd>
          <dt>Frame rate</dt><dd>{fps} fps</dd>
        </dl>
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
  .toolbar {
    position: absolute;
    top: 16px;
    left: 16px;
  }
  .gauges {
    position: absolute;
    left: 16px;
    bottom: 16px;
    min-width: 240px;
  }
  .inspector {
    position: absolute;
    width: 240px;
  }
  dl {
    display: grid;
    grid-template-columns: auto auto;
    gap: 4px 16px;
    margin: 0;
  }
  dt {
    color: var(--text-secondary);
  }
  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
    text-align: end;
  }
  .name {
    margin: 0 0 4px;
    font-weight: 600;
  }
  .hint {
    margin: 0;
    font-size: 13px;
    color: var(--text-secondary);
  }
  button {
    font: inherit;
    color: inherit;
    background: transparent;
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 6px 12px;
    margin-inline-end: 8px;
    cursor: pointer;
  }
  button:disabled {
    color: var(--text-disabled);
    cursor: default;
  }
</style>
