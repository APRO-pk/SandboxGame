<!-- The class gallery: share the design in the builder with your class, and open a classmate's. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type GalleryRow } from '../world/bridge';

  let { sharing, joined, fixture = null, onerror, onloaded }:
    { sharing: boolean; joined: boolean; fixture?: GalleryRow[] | null; onerror: (m: string) => void; onloaded: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let rows = $state<GalleryRow[]>(fixture ?? []);
  let name = $state('');
  let note = $state('');

  onMount(() => {
    if (!fixture && joined && sharing) void refresh();
  });
  async function refresh() {
    try {
      rows = (await call('gallery_list')) ?? rows;
    } catch (e) {
      onerror(String(e));
    }
  }
  async function share() {
    try {
      rows = (await call('gallery_share', { name: name.trim(), note: note.trim() })) ?? rows;
      name = '';
      note = '';
    } catch (e) {
      onerror(String(e));
    }
  }
  async function load(id: number) {
    try {
      await call('gallery_load', { id });
      onloaded();
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

{#if !joined && !fixture}
  <Frame label="Class gallery"><p class="sub">Join your class first (Class button on the toolbar). Designs are shared only inside your class.</p></Frame>
{:else if !sharing}
  <Frame label="Class gallery"><p class="sub">Your teacher has switched the class gallery off.</p></Frame>
{:else}
  <div class="cols">
    <Frame label={`Shared in your class · ${rows.length}`}>
      <ul>
        {#each rows as r (r.id)}
          <li>
            <div class="info"><span class="t">{r.name}</span><span class="m">{r.student} · {r.parts} parts · {r.shared}</span>{#if r.note}<span class="n">{r.note}</span>{/if}</div>
            <Button onclick={() => load(r.id)}>Open in builder</Button>
          </li>
        {:else}
          <li class="sub">Nothing shared yet. Be the first.</li>
        {/each}
      </ul>
      <div class="row"><Button onclick={refresh}>Refresh</Button></div>
    </Frame>
    <Frame label="Share your design">
      <p class="sub">Shares the rocket that is in the builder now. Your teacher can hide anything shared.</p>
      <label>Name <input bind:value={name} maxlength="40" /></label>
      <label>Note <textarea rows="2" bind:value={note} maxlength="280"></textarea></label>
      <div class="row"><Button primary disabled={!name.trim()} onclick={share}>Share with the class</Button></div>
    </Frame>
  </div>
{/if}

<style>
  @import './fields.css';
  .cols { display: grid; grid-template-columns: minmax(360px, 1.5fr) minmax(280px, 1fr); gap: 16px; align-items: start; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; max-height: 60vh; overflow: auto; }
  li { display: flex; gap: 10px; align-items: center; justify-content: space-between; }
  .info { display: grid; gap: 2px; }
  .t { font-weight: 600; font-size: 14px; }
  .m { font-size: 12px; color: var(--text-secondary); }
  .n { font-size: 13px; }
  .sub { margin: 0 0 8px; font-size: 13px; color: var(--text-secondary); }
  label { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); margin-top: 8px; }
  .row { display: flex; gap: 8px; margin-top: 12px; }
</style>
