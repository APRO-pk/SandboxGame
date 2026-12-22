<!-- The idea bank and the goal editor: pick an idea, change any slot, play it or keep it. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type GameState, type MissionForm, type RollView } from '../world/bridge';

  let { game, onplay, onsave, ondelete, roll: initialRoll = null, onerror = () => {} }:
    { game: GameState; onplay: (f: MissionForm) => void; onsave: (name: string, f: MissionForm) => void; ondelete: (name: string) => void; roll?: RollView | null; onerror?: (m: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  let roll = $state<RollView | null>(initialRoll);
  // svelte-ignore state_referenced_locally
  let code = $state(initialRoll?.code ?? '');
  async function doRoll(ask: { code: string | null; daily: boolean }) {
    try {
      const r = await call('roll_scenario', ask);
      if (r) { roll = r; code = r.code; }
    } catch (e) {
      onerror(String(e));
    }
  }

  // svelte-ignore state_referenced_locally
  let form = $state<MissionForm>(structuredClone($state.snapshot(game.ideas[0].form)));
  // svelte-ignore state_referenced_locally
  let picked = $state(game.ideas[0].id);
  let name = $state('');
  let topic = $state('all');

  const topics = $derived(['all', ...new Set(game.ideas.map((i) => i.topic))]);
  const shown = $derived(game.ideas.filter((i) => topic === 'all' || i.topic === topic));
  const levels = ['', 'Starter', 'Stretch', 'Expert'];

  function pick(id: string, f: MissionForm) {
    picked = id;
    form = structuredClone($state.snapshot(f));
    name = '';
  }
  const goals: [string, string][] = [['reach_altitude', 'Reach a height'], ['reach_speed', 'Reach a speed'], ['reach_orbit', 'Reach an orbit'], ['carry_payload', 'Carry a payload to orbit']];
  const judges: [string, string][] = [['pass_fail', 'Pass or fail'], ['least_mass', 'Lightest wins'], ['fewest_parts', 'Fewest parts wins'], ['within_time', 'Within a time']];
</script>

<div class="cols">
  <div class="left">
  <Frame label="Scenario roller">
    <form class="roller" onsubmit={(e) => { e.preventDefault(); void doRoll({ code, daily: false }); }}>
      <label>Seed code <input bind:value={code} maxlength="12" placeholder="7K3QX2MD" spellcheck="false" /></label>
      <Button small onclick={() => void doRoll({ code, daily: false })} disabled={!code.trim()}>Roll this code</Button>
      <Button small onclick={() => void doRoll({ code: null, daily: false })}>New roll</Button>
      <Button small onclick={() => void doRoll({ code: null, daily: true })}>Today's</Button>
    </form>
    {#if roll}
      <div class="rolled">
        <span class="t">{roll.title}</span>
        <span class="b">{roll.brief}</span>
        <Button small primary onclick={() => roll && pick('roll:' + roll.code, roll.form)}>Open in the goal editor</Button>
      </div>
    {:else}
      <p class="b">Every code makes the same mission on any computer: share yours, or try today's.</p>
    {/if}
  </Frame>
  <Frame label="Idea bank">
    <div class="filter">
      {#each topics as t (t)}<Button pressed={topic === t} onclick={() => (topic = t)}>{t}</Button>{/each}
    </div>
    <ul class="ideas">
      {#each shown as i (i.id)}
        <li><button type="button" class={['idea', { on: picked === i.id }]} onclick={() => pick(i.id, i.form)}>
          <span class="t">{i.title}</span><span class="m">{levels[i.level]} · {i.topic}</span>
          <span class="b">{i.brief}</span>
        </button></li>
      {/each}
    </ul>
    {#if game.challenges.length}
      <h3>My challenges</h3>
      <ul class="mine">
        {#each game.challenges as c (c.name)}
          <li>
            <button type="button" class={['idea', { on: picked === 'mine:' + c.name }]} onclick={() => { pick('mine:' + c.name, c.form); name = c.name; }}>{c.name}</button>
            <Button onclick={() => ondelete(c.name)}>Delete</Button>
          </li>
        {/each}
      </ul>
    {/if}
  </Frame>
  </div>

  <Frame label="Goal editor">
    <form class="editor" onsubmit={(e) => { e.preventDefault(); onplay(form); }}>
      <label class="wide">Title <input bind:value={form.title} maxlength="80" /></label>
      <label class="wide">Brief <textarea bind:value={form.brief} rows="2" maxlength="400"></textarea></label>
      <label>Goal
        <select bind:value={form.goal}>{#each goals as [v, l] (v)}<option value={v}>{l}</option>{/each}</select>
      </label>
      {#if form.goal === 'reach_speed'}
        <label>Speed, m/s <input type="number" min="1" step="10" bind:value={form.speed_m_s} /></label>
      {:else}
        <label>Height, km <input type="number" min="1" step="1" bind:value={form.altitude_km} /></label>
      {/if}
      {#if form.goal === 'reach_orbit' || form.goal === 'carry_payload'}
        <label>Give or take, km <input type="number" min="1" step="1" bind:value={form.tolerance_km} /></label>
      {/if}
      {#if form.goal === 'carry_payload'}
        <label>Payload, kg <input type="number" min="1" step="10" bind:value={form.payload_kg} /></label>
      {/if}
      <label>Judged by
        <select bind:value={form.judge}>{#each judges as [v, l] (v)}<option value={v}>{l}</option>{/each}</select>
      </label>
      {#if form.judge === 'within_time'}
        <label>Seconds <input type="number" min="1" step="10" bind:value={form.seconds} /></label>
      {/if}
      <label>Gravity × <input type="number" min="0.1" max="3" step="0.1" bind:value={form.gravity} /></label>
      <label>Air × <input type="number" min="0" max="5" step="0.1" bind:value={form.air} /></label>
      <label>Mass limit, t <input type="number" min="0" step="1" value={form.mass_limit_t ?? ''} oninput={(e) => (form.mass_limit_t = e.currentTarget.value ? Number(e.currentTarget.value) : null)} /></label>
      <label>Budget, credits <input type="number" min="0" step="10000" value={form.budget ?? ''} oninput={(e) => (form.budget = e.currentTarget.value ? Number(e.currentTarget.value) : null)} /></label>
      <label class="check"><input type="checkbox" bind:checked={form.autopilot} /> Autopilot allowed</label>
      <div class="go wide">
        <Button primary onclick={() => onplay(form)}>Play this challenge</Button>
        <input aria-label="Name to keep it under" placeholder="Name to keep it under" bind:value={name} maxlength="40" />
        <Button disabled={!name.trim()} onclick={() => onsave(name.trim(), form)}>Keep</Button>
      </div>
    </form>
  </Frame>
</div>

<style>
  .left { display: grid; gap: 16px; align-content: start; }
  .roller { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; margin-bottom: 8px; }
  .roller label { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--text-secondary); }
  .roller input { width: 110px; font: inherit; letter-spacing: 0.08em; text-transform: uppercase; }
  .rolled { display: grid; gap: 6px; justify-items: start; }
  .cols { display: grid; grid-template-columns: minmax(300px, 1fr) minmax(360px, 1.2fr); gap: 16px; align-items: start; }
  .filter { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; max-height: 52vh; overflow: auto; }
  .idea { all: unset; cursor: pointer; display: grid; gap: 2px; width: 100%; box-sizing: border-box; padding: 6px 8px; border-left: 2px solid transparent; }
  .idea:hover, .idea:focus-visible { background: var(--surface-row-hover); }
  .idea.on { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.14); }
  .t { font-weight: 600; font-size: 14px; }
  .m { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .b { font-size: 13px; color: var(--text-secondary); }
  h3 { margin: 12px 0 4px; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: var(--text-secondary); }
  .mine li { display: flex; gap: 6px; align-items: center; }
  .editor { display: grid; grid-template-columns: 1fr 1fr; gap: 10px 14px; font-size: 13px; }
  .editor label { display: grid; gap: 4px; color: var(--text-secondary); }
  .editor .wide { grid-column: 1 / -1; }
  .editor .check { display: flex; align-items: center; gap: 8px; }
  input, select, textarea { font: inherit; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 6px 8px; }
  .go { display: flex; gap: 8px; align-items: center; }
  .go input { flex: 1; }
</style>
