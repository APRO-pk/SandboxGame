<!-- The lesson library: missions by class band and chapter, with hints, a printable worksheet and (for teachers) notes and answers. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type LessonView } from '../world/bridge';

  let { lessons, teacher, onerror, onopen }:
    { lessons: LessonView[]; teacher: boolean; onerror: (m: string) => void; onopen: (t: string) => void } = $props();

  const bands: [string, string][] = [['6-8', 'Classes 6–8'], ['9-10', 'Classes 9–10'], ['11-12', 'Classes 11–12'], ['pakistan', 'Made in Pakistan']];
  // svelte-ignore state_referenced_locally
  let band = $state(lessons.find((l) => l.featured)?.band ?? '6-8');
  // svelte-ignore state_referenced_locally
  let open = $state(lessons.find((l) => l.featured)?.id ?? lessons[0]?.id ?? '');
  let shown = $state(0);
  let saved = $state('');
  const list = $derived(lessons.filter((l) => l.band === band));
  const lesson = $derived(lessons.find((l) => l.id === open));
  const featured = $derived(lessons.find((l) => l.featured));
  const kind = (o: string) => (o === 'build' ? 'Flight' : o.startsWith('lab') ? 'Lab' : o.startsWith('vehicles') ? 'Vehicles' : 'Worlds');

  function pickBand(b: string) {
    band = b;
    open = lessons.find((l) => l.band === b)?.id ?? '';
    shown = 0;
  }
  async function start(l: LessonView) {
    try {
      const t = await call('lesson_play', { id: l.id });
      if (t) onopen(t);
    } catch (e) {
      onerror(String(e));
    }
  }
  async function sheet(l: LessonView) {
    try {
      const w = await call('worksheet_export', { id: l.id });
      if (w) saved = w.path;
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

{#if featured}
  <p class="featured">This week: <button type="button" class="link" onclick={() => { band = featured.band; open = featured.id; shown = 0; }}>{featured.title}</button></p>
{/if}
<div class="bands" role="group" aria-label="Class band">
  {#each bands as [b, label] (b)}<Button pressed={band === b} onclick={() => pickBand(b)}>{label}</Button>{/each}
</div>
<div class="cols">
  <Frame label={bands.find((b) => b[0] === band)?.[1] ?? 'Lessons'}>
    <ul>
      {#each list as l (l.id)}
        <li><button type="button" class={['item', { on: open === l.id }]} onclick={() => { open = l.id; shown = 0; saved = ''; }}>
          <span class="t">{l.title}{#if l.featured}<span class="star"> · this week</span>{/if}</span>
          <span class="m">{l.chapter} · {kind(l.opens)}</span>
        </button></li>
      {/each}
    </ul>
  </Frame>
  {#if lesson}
    <Frame label={lesson.title}>
      <p class="task">{lesson.task}</p>
      <p class="sub"><strong>Hand in:</strong> {lesson.hand_in}</p>
      <div class="row">
        <Button primary onclick={() => start(lesson)}>Start</Button>
        <Button onclick={() => sheet(lesson)}>Save worksheet</Button>
        <Button disabled={shown >= lesson.hints.length} onclick={() => (shown += 1)}>Hint {Math.min(shown + 1, lesson.hints.length)} of {lesson.hints.length}</Button>
      </div>
      {#if saved}<p class="sub">Worksheet saved: {saved}</p>{/if}
      {#if shown}
        <ol class="hints">{#each lesson.hints.slice(0, shown) as h, i (i)}<li>{h}</li>{/each}</ol>
      {/if}
      {#if lesson.sources.length}
        <h3>Sources</h3>
        <ul class="src">{#each lesson.sources as s (s)}<li>{s}</li>{/each}</ul>
        <p class="sub">A teaching story based on reported facts.</p>
      {/if}
      {#if teacher}
        <h3>For the teacher</h3>
        <p class="sub">{lesson.notes}</p>
        <p class="sub"><strong>Answer:</strong> {lesson.answer}</p>
      {/if}
    </Frame>
  {/if}
</div>

<style>
  .featured { margin: 0; font-size: 14px; color: var(--status-good); font-weight: 600; }
  .link { all: unset; cursor: pointer; text-decoration: underline; }
  .bands { display: flex; gap: 6px; flex-wrap: wrap; }
  .cols { display: grid; grid-template-columns: minmax(280px, 1fr) minmax(380px, 1.6fr); gap: 16px; align-items: start; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; max-height: 58vh; overflow: auto; }
  .item { all: unset; cursor: pointer; display: grid; gap: 2px; width: 100%; box-sizing: border-box; padding: 6px 8px; border-left: 2px solid transparent; }
  .item:hover, .item:focus-visible { background: var(--surface-row-hover); }
  .item.on { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.14); }
  .t { font-weight: 600; font-size: 14px; }
  .star { color: var(--status-good); font-weight: 500; }
  .m { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); }
  .task { margin: 0 0 8px; font-size: 15px; max-width: 60ch; }
  .sub { margin: 6px 0 0; font-size: 13px; color: var(--text-secondary); max-width: 62ch; overflow-wrap: anywhere; }
  .row { display: flex; gap: 8px; flex-wrap: wrap; margin-top: 12px; }
  .hints { margin: 10px 0 0; padding-left: 20px; font-size: 13px; display: grid; gap: 4px; }
  h3 { margin: 14px 0 4px; font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; color: var(--text-secondary); }
  .src { font-size: 12px; color: var(--text-secondary); overflow-wrap: anywhere; }
</style>
