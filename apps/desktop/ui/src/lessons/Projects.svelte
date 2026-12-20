<!-- The project bank and its notebook: ask, predict, test, chart, defend, review. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type Notebook, type ProjectView } from '../world/bridge';

  let { projects, onerror }: { projects: ProjectView[]; onerror: (m: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  let open = $state(projects[0]?.id ?? '');
  let book = $state<Notebook | null>(null);
  let note = $state('');
  const project = $derived(projects.find((p) => p.id === open));
  const steps: [keyof Notebook, string, string][] = [
    ['question', 'Ask', 'Your question, in your words.'],
    ['prediction', 'Predict', 'What you expect, before you run anything.'],
    ['method', 'Test', 'What you changed, what you kept the same, and the runs you did.'],
    ['results', 'Chart', 'Your table and what the graphs show.'],
    ['conclusion', 'Defend', 'Your answer, with the evidence, for a three-minute talk.'],
    ['review', 'Review', 'One question and one suggestion from each of two classmates.'],
  ];

  async function load(id: string) {
    open = id;
    note = '';
    try {
      book = await call('notebook_get', { id });
    } catch (e) {
      onerror(String(e));
    }
  }
  async function save() {
    if (!book) return;
    try {
      book = await call('notebook_save', $state.snapshot(book));
      note = 'Saved.';
    } catch (e) {
      onerror(String(e));
    }
  }
  async function exportIt() {
    if (!book) return;
    try {
      const w = await call('notebook_export', $state.snapshot(book));
      if (w) note = `Saved as a page to print: ${w.path}`;
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

<div class="cols">
  <Frame label={`Project bank · ${projects.length}`}>
    <ul>
      {#each projects as p (p.id)}
        <li><button type="button" class={['item', { on: open === p.id }]} onclick={() => load(p.id)}>
          <span class="t">{p.title}</span><span class="m">Classes {p.band}</span><span class="q">{p.question}</span>
        </button></li>
      {/each}
    </ul>
  </Frame>
  {#if project}
    <Frame label={project.title}>
      <p class="q big">{project.question}</p>
      <p class="sub"><strong>Hand in:</strong> {project.hand_in}</p>
      {#if book}
        <div class="steps">
          {#each steps as [key, title, help] (key)}
            <label><span class="st">{title}</span><span class="help">{help}</span>
              <textarea rows="2" bind:value={book[key]} maxlength="8000"></textarea></label>
          {/each}
        </div>
        <div class="row"><Button primary onclick={save}>Save notebook</Button><Button onclick={exportIt}>Save as a page</Button>{#if note}<span class="sub">{note}</span>{/if}</div>
      {:else}
        <div class="row"><Button primary onclick={() => load(project.id)}>Open notebook</Button></div>
      {/if}
    </Frame>
  {/if}
</div>

<style>
  @import './fields.css';
  .cols { display: grid; grid-template-columns: minmax(280px, 1fr) minmax(400px, 1.6fr); gap: 16px; align-items: start; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; max-height: 62vh; overflow: auto; }
  .item { all: unset; cursor: pointer; display: grid; gap: 2px; width: 100%; box-sizing: border-box; padding: 6px 8px; border-left: 2px solid transparent; }
  .item:hover, .item:focus-visible { background: rgba(120, 170, 230, 0.1); }
  .item.on { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.14); }
  .t { font-weight: 600; font-size: 14px; }
  .m { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .q { font-size: 13px; color: var(--text-secondary); }
  .q.big { font-size: 15px; color: var(--text-primary); margin: 0; }
  .sub { margin: 6px 0 0; font-size: 13px; color: var(--text-secondary); overflow-wrap: anywhere; }
  .steps { display: grid; gap: 10px; margin-top: 12px; }
  .steps label { display: grid; gap: 3px; }
  .st { font-weight: 600; font-size: 13px; }
  .help { font-size: 12px; color: var(--text-secondary); }
  .row { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; margin-top: 12px; }
</style>
