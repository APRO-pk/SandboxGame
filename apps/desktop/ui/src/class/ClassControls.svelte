<!-- The teacher's controls for one class: lock the laws, hazards, screens, the gallery, and the parts free play may use. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import { call, type ClassControls, type GalleryRow } from '../world/bridge';

  let { classId, onerror }: { classId: number; onerror: (m: string) => void } = $props();
  let c = $state<ClassControls | null>(null);
  let gallery = $state<GalleryRow[]>([]);
  let saved = $state(false);
  const screens: [string, string][] = [['lab', 'Lab'], ['vehicles', 'Vehicles'], ['worlds', 'Worlds'], ['game', 'Game']];

  onMount(async () => {
    try {
      c = await call('teacher_controls', { id: classId });
      gallery = (await call('teacher_gallery', { id: classId })) ?? [];
    } catch (e) {
      onerror(String(e));
    }
  });
  function toggleScreen(s: string) {
    if (!c) return;
    c.hidden = c.hidden.includes(s) ? c.hidden.filter((x) => x !== s) : [...c.hidden, s];
    saved = false;
  }
  async function save() {
    if (!c) return;
    try {
      c = await call('teacher_set_controls', { class_id: classId, controls: $state.snapshot(c) });
      saved = true;
    } catch (e) {
      onerror(String(e));
    }
  }
  async function hide(r: GalleryRow) {
    try {
      gallery = (await call('gallery_hide', { id: r.id, class_id: classId, hidden: !r.hidden })) ?? gallery;
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

{#if c}
  <div class="controls">
    <label class="check"><input type="checkbox" bind:checked={c.lock_laws} onchange={() => (saved = false)} /> Lock the laws to Earth's in free play</label>
    <label class="check"><input type="checkbox" bind:checked={c.hazards} onchange={() => (saved = false)} /> Rockets can break apart in free play (always on in missions)</label>
    <label class="check"><input type="checkbox" bind:checked={c.sharing} onchange={() => (saved = false)} /> Class gallery on</label>
    <fieldset><legend>Screens students can open</legend>
      {#each screens as [id, name] (id)}<label class="check"><input type="checkbox" checked={!c.hidden.includes(id)} onchange={() => toggleScreen(id)} /> {name}</label>{/each}
    </fieldset>
    <div class="row"><Button primary onclick={save}>Save controls</Button>{#if saved}<span class="ok">Saved. Students get them when they refresh.</span>{/if}</div>
    <h3>Gallery · {gallery.length}</h3>
    <ul>
      {#each gallery as r (r.id)}
        <li class={{ hidden: r.hidden }}><span>{r.name} · {r.student}{r.hidden ? ' · hidden' : ''}</span><Button onclick={() => hide(r)}>{r.hidden ? 'Show' : 'Hide'}</Button></li>
      {:else}
        <li class="muted">Nothing shared yet.</li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .controls { display: grid; gap: 8px; font-size: 13px; }
  .check { display: flex; gap: 8px; align-items: center; }
  fieldset { border: 1px solid rgba(140, 180, 230, 0.3); padding: 6px 10px; display: flex; gap: 14px; flex-wrap: wrap; }
  legend { color: var(--text-secondary); }
  .row { display: flex; gap: 8px; align-items: center; }
  .ok { color: var(--status-good); }
  h3 { margin: 8px 0 0; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: var(--text-secondary); }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  li { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  li.hidden span { color: var(--text-secondary); }
  .muted { color: var(--text-secondary); }
</style>
