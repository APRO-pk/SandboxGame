<!-- The design coach: looks at the rocket in the builder and asks questions. It never gives the answer. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Field from './Field.svelte';
  import type { Run } from './run';
  let { run, onerror }: { run: Run; onerror: (m: string) => void } = $props();

  type Q = { topic: string; ask: string; nudge: string; look_at: string };
  let aim = $state<'anything' | 'altitude' | 'orbit'>('orbit');
  let km = $state(10);
  let qs = $state<Q[] | null>(null);
  let open = $state<string[]>([]);
  async function go() { open = []; try { qs = (await run('coach', { aim, km })).questions; } catch (e) { onerror(String(e)); } }
  onMount(go);
</script>

<div class="cols">
  <Frame label="What is your rocket for?">
    <div class="row">
      <Button small pressed={aim === 'anything'} onclick={() => { aim = 'anything'; go(); }}>Just fly</Button>
      <Button small pressed={aim === 'altitude'} onclick={() => { aim = 'altitude'; go(); }}>Reach a height</Button>
      <Button small pressed={aim === 'orbit'} onclick={() => { aim = 'orbit'; go(); }}>Reach orbit</Button>
    </div>
    {#if aim === 'altitude'}<Field label="Height" bind:value={km} unit="km" step={5} min={1} />{/if}
    <div class="row"><Button primary onclick={go}>Ask the coach</Button></div>
    <p class="why">The coach reads the rocket in the builder. It asks questions and points at readings; working out the change is up to you.</p>
  </Frame>
  {#if qs}
    <Frame label="Questions about your rocket">
      <ol>
        {#each qs as q (q.topic)}
          <li>
            <span class="topic">{q.topic}</span>
            <p class="ask">{q.ask}</p>
            <p class="look">Look at: {q.look_at}</p>
            {#if open.includes(q.topic)}<p class="nudge">{q.nudge}</p>
            {:else}<Button small onclick={() => (open = [...open, q.topic])}>Stuck?</Button>{/if}
          </li>
        {/each}
      </ol>
    </Frame>
  {/if}
</div>

<style>
  .cols { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-start; }
  .row { display: flex; gap: 6px; margin: 8px 0; flex-wrap: wrap; }
  ol { margin: 0; padding-left: 20px; display: grid; gap: 14px; max-width: 60ch; }
  .topic { font-size: 11px; letter-spacing: 0.1em; text-transform: uppercase; color: var(--accent-sky-blue); font-weight: 600; }
  .ask { margin: 2px 0 4px; font-size: 16px; }
  .look { margin: 0 0 6px; font-size: 13px; color: var(--text-secondary); }
  .nudge { margin: 0; font-size: 14px; color: var(--accent-yellow); }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 40ch; margin: 6px 0 0; }
</style>
