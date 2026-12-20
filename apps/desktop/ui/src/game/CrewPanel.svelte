<!-- Crew flights: one craft, several computers in lockstep. The pilot flies,
     the engineer stages, mission control's commands arrive after the delay. -->
<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type CrewRow, type CrewState } from '../world/bridge';

  let { fixture = null, onerror }:
    { fixture?: { list: CrewRow[]; crew: CrewState | null } | null; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let list = $state<CrewRow[]>(fixture?.list ?? []);
  // svelte-ignore state_referenced_locally
  let crew = $state<CrewState | null>(fixture?.crew ?? null);
  let title = $state('Our crew');
  let delay = $state(2);
  let flying = $state(false);
  let throttle = $state(100);
  let pitch = $state(0);
  let note = $state('');
  let timer: ReturnType<typeof setInterval> | null = null;
  let busy = false;

  const roles: [string, string][] = [['pilot', 'Pilot'], ['engineer', 'Engineer'], ['control', 'Mission control'], ['observer', 'Observer']];
  const roleName = (r: string | null) => roles.find((x) => x[0] === r)?.[1] ?? 'Not joined';

  async function refresh() {
    try { list = (await call('crew_list')) ?? []; } catch (e) { onerror(String(e)); }
  }
  async function open(p: Promise<CrewState | null>) {
    try {
      const c = await p;
      if (c) { crew = c; start(); }
    } catch (e) { onerror(String(e)); }
  }
  async function beat() {
    if (!crew || busy) return;
    busy = true;
    try {
      const pilot = crew.role === 'pilot';
      const c = await call('crew_step', { seal: pilot && flying, throttle_pct: throttle, pitch_deg: pitch });
      if (c) crew = c;
    } catch (e) {
      flying = false;
      onerror(String(e));
    } finally {
      busy = false;
    }
  }
  function start() {
    stop();
    timer = setInterval(() => void beat(), 100);
  }
  function stop() {
    if (timer) clearInterval(timer);
    timer = null;
  }
  async function command(c: string) {
    try {
      const due = await call('crew_command', { command: c });
      note = `${c === 'stage' ? 'Stage' : 'Cut engines'} lands on turn ${due}.`;
    } catch (e) { onerror(String(e)); }
  }
  async function leave() {
    stop();
    flying = false;
    try { await call('crew_leave'); } catch (e) { onerror(String(e)); }
    crew = null;
    void refresh();
  }
  onMount(() => { if (!fixture) void refresh(); });
  onDestroy(stop);
  const f = (x: number, d = 1) => x.toLocaleString('en-GB', { maximumFractionDigits: d, minimumFractionDigits: d });
</script>

{#if !crew}
  <div class="cols">
    <Frame label="Crew flights in your class">
      {#if list.length}
        <ul class="list">
          {#each list as c (c.id)}
            <li>
              <span class="t">{c.title}</span>
              <span class="m">{c.members.map((m) => `${m.name} (${roleName(m.role)})`).join(' · ')} · turn {c.sealed}</span>
              <span class="join">{#each roles as [r, n] (r)}<Button small onclick={() => void open(call('crew_join', { id: c.id, role: r }))}>{n}</Button>{/each}</span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="why">No crew flights yet. Start one, or ask a classmate to.</p>
      {/if}
      <Button small onclick={() => void refresh()}>Refresh</Button>
    </Frame>
    <Frame label="Start a crew flight">
      <p class="why">Flies the craft in the builder, under your current gravity and air. You are the pilot; classmates join as engineer, mission control or observers.</p>
      <label>Title <input bind:value={title} maxlength="60" /></label>
      <label>Mission control's signal delay <input type="number" min="0" max="60" step="0.5" bind:value={delay} /> s</label>
      <Button primary onclick={() => void open(call('crew_create', { title, delay_s: delay }))}>Start as pilot</Button>
    </Frame>
  </div>
{:else}
  <div class="cols three">
    <Frame label={`${crew.title} · ${roleName(crew.role)}`}>
      <ul class="members">{#each crew.members as m (m.name)}<li><span>{m.name}</span><span class="m">{roleName(m.role)}</span></li>{/each}</ul>
      <div class="readouts">
        <Readout label="Time" value={f(crew.time_s, 1)} unit="s" />
        <Readout label="Height" value={f(crew.altitude_km, 1)} unit="km" />
        <Readout label="Speed" value={f(crew.speed_m_s, 0)} unit="m/s" />
        <Readout label="Climb" value={f(crew.vertical_m_s, 0)} unit="m/s" />
        <Readout label="Throttle" value={f(crew.throttle_pct, 0)} unit="%" />
      </div>
      {#if !crew.flying}<p class="warn">The flight is over.</p>{/if}
      <Button small onclick={() => void leave()}>Leave the crew</Button>
    </Frame>

    <Frame label="Lockstep">
      <div class="readouts">
        <Readout label="Turns sealed" value={String(crew.sealed)} />
        <Readout label="Replayed here" value={String(crew.applied)} />
      </div>
      {#if crew.in_step}
        <p class="good">In step: every computer's world matched at turn {crew.checked_turn}.</p>
      {:else}
        <p class="warn" role="alert">Out of step: {crew.drifted.join(', ')} drifted. Their copy no longer matches.</p>
      {/if}
      <p class="hash">World hash here: <code>{crew.hash}</code></p>
      <p class="why">Every computer replays the same turns from the same seed. A tenth of a second is one turn.</p>
    </Frame>

    <Frame label="Controls">
      {#if crew.role === 'pilot'}
        <label>Throttle <input type="range" min="0" max="100" bind:value={throttle} /> {throttle} %</label>
        <label>Point <input type="range" min="0" max="90" bind:value={pitch} /> {pitch}° from up</label>
        <div class="row">
          <Button primary pressed={flying} onclick={() => (flying = !flying)}>{flying ? 'Hold (stop sealing turns)' : 'Fly: seal turns'}</Button>
          <Button onclick={() => void command('stage')}>Fire next stage</Button>
        </div>
        <p class="why">Nobody's flight moves until you seal turns. The first stage lights the engines.</p>
      {:else if crew.role === 'engineer' || crew.role === 'control'}
        <div class="row">
          <Button onclick={() => void command('stage')}>Fire next stage</Button>
          <Button onclick={() => void command('cut_engines')}>Cut engines</Button>
        </div>
        <p class="why">The first stage lights the engines; the pilot then flies.</p>
        {#if crew.role === 'control'}<p class="why">Your commands take {f(crew.delay_s, 1)} s to reach the craft.</p>{/if}
      {:else}
        <p class="why">Observers watch the flight.</p>
      {/if}
      {#if note}<p class="m">{note}</p>{/if}
    </Frame>
  </div>
{/if}

<style>
  .cols { display: grid; grid-template-columns: 1.3fr 1fr; gap: 16px; align-items: start; }
  .cols.three { grid-template-columns: 1.2fr 1fr 1fr; }
  ul { list-style: none; margin: 0 0 10px; padding: 0; display: grid; gap: 6px; }
  .list li { display: grid; gap: 4px; padding: 6px 8px; background: rgba(120, 170, 230, 0.05); }
  .join { display: flex; gap: 4px; flex-wrap: wrap; }
  .members li { display: flex; justify-content: space-between; font-size: 14px; }
  .t { font-size: 14px; font-weight: 600; }
  .m { font-size: 12px; color: var(--text-secondary); }
  .readouts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin: 8px 0 10px; }
  label { display: flex; gap: 8px; align-items: center; font-size: 13px; color: var(--text-secondary); margin-bottom: 8px; }
  input { font: inherit; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 3px 6px; }
  input[type='number'] { width: 70px; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 8px; }
  .why { font-size: 13px; color: var(--text-secondary); margin: 0 0 10px; }
  .good { color: var(--status-good); font-size: 13px; font-weight: 600; }
  .warn { color: var(--status-warning); font-size: 13px; font-weight: 600; }
  .hash { font-size: 13px; }
  code { font-family: var(--font-mono, ui-monospace, monospace); }
</style>
