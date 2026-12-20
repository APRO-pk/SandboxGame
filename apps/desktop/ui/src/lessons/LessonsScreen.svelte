<!-- The Lessons screen: the lesson library by class band, the project bank, the class gallery and lab reports. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../glass/Button.svelte';
  import Toolbar from '../glass/Toolbar.svelte';
  import Library from './Library.svelte';
  import Projects from './Projects.svelte';
  import Gallery from './Gallery.svelte';
  import Report from './Report.svelte';
  import { call, type LessonsState, type GalleryRow } from '../world/bridge';

  type Tab = 'library' | 'projects' | 'gallery' | 'report';
  let { initialTab = 'library', fixture = null, gallery = null, joined = false, flying = false, onerror, onopen = () => {}, onloaded = () => {} }:
    { initialTab?: Tab; fixture?: LessonsState | null; gallery?: GalleryRow[] | null; joined?: boolean; flying?: boolean;
      onerror: (m: string) => void; onopen?: (target: string) => void; onloaded?: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let tab = $state<Tab>(initialTab);
  // svelte-ignore state_referenced_locally
  let st = $state<LessonsState | null>(fixture);
  onMount(() => {
    if (!fixture) void call('lessons_state').then((s) => (st = s)).catch((e) => onerror(String(e)));
  });
</script>

<div class="backdrop" aria-hidden="true"></div>
<div class="lessons">
  <Toolbar label="Lessons">
    <Button pressed={tab === 'library'} onclick={() => (tab = 'library')}>Library</Button>
    <Button pressed={tab === 'projects'} onclick={() => (tab = 'projects')}>Projects</Button>
    <Button pressed={tab === 'gallery'} onclick={() => (tab = 'gallery')}>Class gallery</Button>
    <Button pressed={tab === 'report'} onclick={() => (tab = 'report')}>Lab report</Button>
  </Toolbar>
  {#if st}
    {#if tab === 'library'}
      <Library lessons={st.lessons} teacher={st.teacher} {onerror} {onopen} />
    {:else if tab === 'projects'}
      <Projects projects={st.projects} {onerror} />
    {:else if tab === 'gallery'}
      <Gallery sharing={st.controls.sharing} {joined} fixture={gallery} {onerror} {onloaded} />
    {:else}
      <Report {flying} {onerror} />
    {/if}
  {/if}
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: -1; background: radial-gradient(ellipse at 20% 80%, #13233c 0%, #05080f 65%), #05080f; }
  .lessons { display: grid; gap: 16px; pointer-events: auto; color: var(--text-primary); }
</style>
