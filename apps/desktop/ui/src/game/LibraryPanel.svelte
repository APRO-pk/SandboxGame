<!-- The school's public library. Share your challenges, program or planet;
     the teacher approves before anyone else sees it. Download, rate, remix
     with credit, or report. The teacher also sees the queue and builds
     collections. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type LibraryState, type LibRow, type ChallengeRow } from '../world/bridge';

  let { fixture = null, challenges = [], onerror }: { fixture?: LibraryState | null; challenges?: ChallengeRow[]; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let lib = $state<LibraryState | null>(fixture);
  let share = $state({ name: '', about: '', challenges: [] as string[], include_program: false, remix_of: null as number | null });
  let reasons = $state<Record<number, string>>({});
  let coll = $state({ title: '', about: '' });
  let target = $state<Record<number, number>>({});
  let note = $state('');

  async function run<T>(p: Promise<T | null>): Promise<T | null> {
    try { return await p; } catch (e) { onerror(String(e)); return null; }
  }
  async function set(p: Promise<LibraryState | null>, msg = '') { const r = await run(p); if (r) { lib = r; note = msg; } }
  onMount(() => { if (!fixture) void set(call('library_state')); });

  const act = (id: number, act: string, extra: Partial<{ stars: number; reason: string; collection: number }> = {}, msg = '') =>
    set(call('library_act', { id, act, stars: 0, reason: '', collection: 0, ...extra }), msg);
  async function get(id: number) { const r = await run(call('library_get', { id })); if (r) note = 'Installed. Open it in the Packs tab.'; }
  function send() {
    void set(call('library_share', { ...share, planet: null }), lib?.teacher ? 'Shared on the shelf.' : 'Sent. It shows on the shelf once your teacher approves it.');
    share = { name: '', about: '', challenges: [], include_program: false, remix_of: null };
  }
  const counts = (r: LibRow) =>
    [[r.counts[0], 'challenge'], [r.counts[1], 'planet'], [r.counts[2], 'script'], [r.counts[3], 'plug-in']]
      .filter(([n]) => (n as number) > 0).map(([n, w]) => `${n} ${w}${n === 1 ? '' : 's'}`).join(' · ');
  const stars = (r: LibRow) => (r.ratings ? `${r.stars.toFixed(1)} of 5 from ${r.ratings}` : 'Not rated yet');
  const statusWord: Record<string, string> = { pending: 'Waiting for the teacher', approved: 'On the shelf', rejected: 'Sent back' };
</script>

{#if lib}
<div class="library">
  <div class="col">
    <Frame label="On the shelf">
      {#if note}<p class="note" role="status">{note}</p>{/if}
      {#if lib.items.length === 0}<p class="quiet">Nothing shared yet.</p>{/if}
      {#each lib.items as r (r.id)}
        <article>
          <header><b>{r.name}</b> <span class="quiet">by {r.author}</span>{#if r.mine}<span class={["tag", r.status]}>{statusWord[r.status]}</span>{/if}</header>
          <p>{r.about}</p>
          <p class="quiet small">{counts(r)} · {stars(r)}{#if r.credits.length} · Remixed from {r.credits.join(', then ')}{/if}</p>
          {#if r.status === 'rejected' && r.reason}<p class="warn small">Your teacher says: {r.reason}</p>{/if}
          {#if r.status === 'approved'}
            <div class="acts">
              <Button small onclick={() => get(r.id)}>Download</Button>
              <span class="rate" role="group" aria-label="Rate {r.name}"><span class="quiet small">Rate</span>{#each [1, 2, 3, 4, 5] as n (n)}<Button small onclick={() => act(r.id, 'rate', { stars: n }, 'Thanks for rating.')}>{n}</Button>{/each}</span>
              <Button small onclick={() => { share.remix_of = r.id; share.name = `${r.name} remix`; }}>Remix</Button>
              {#if lib.teacher && lib.collections.length}
                <select aria-label="Collection for {r.name}" bind:value={target[r.id]}>{#each lib.collections as c (c.id)}<option value={c.id}>{c.title}</option>{/each}</select>
                <Button small onclick={() => act(r.id, 'collect', { collection: target[r.id] ?? lib!.collections[0].id }, 'Added to the collection.')}>Add to collection</Button>
              {/if}
            </div>
            {#if !r.mine}
              <div class="acts">
                <input aria-label="What is wrong with {r.name}" placeholder="What is wrong?" bind:value={reasons[r.id]} />
                <Button small disabled={!reasons[r.id]?.trim()} onclick={() => act(r.id, 'report', { reason: reasons[r.id] }, 'Reported. Your teacher will look at it.')}>Report</Button>
              </div>
            {/if}
          {/if}
        </article>
      {/each}
    </Frame>

    {#if lib.collections.length}
      <Frame label="Collections from your teacher">
        {#each lib.collections as c (c.id)}
          <article>
            <header><b>{c.title}</b></header>
            {#if c.about}<p class="quiet">{c.about}</p>{/if}
            <ul>{#each c.items as it (it.id)}<li>{it.name} <span class="quiet">by {it.author}</span> <Button small onclick={() => get(it.id)}>Download</Button></li>{/each}</ul>
          </article>
        {/each}
      </Frame>
    {/if}
  </div>

  <div class="col">
    <Frame label={share.remix_of ? 'Share a remix' : 'Share your work'}>
      <div class="form">
        <label>Name <input bind:value={share.name} maxlength="60" /></label>
        <label>What it is <textarea rows="2" bind:value={share.about} maxlength="400"></textarea></label>
        {#if challenges.length}
          <fieldset><legend>Your challenges</legend>
            {#each challenges as c (c.name)}<label class="tick"><input type="checkbox" value={c.name} bind:group={share.challenges} /> {c.name}</label>{/each}
          </fieldset>
        {/if}
        <label class="tick"><input type="checkbox" bind:checked={share.include_program} /> Include my text program</label>
        <div class="acts">
          <Button primary disabled={!share.name.trim() || (!share.challenges.length && !share.include_program)} onclick={send}>Share</Button>
          {#if share.remix_of}<Button small onclick={() => { share.remix_of = null; share.name = ''; }}>Not a remix</Button>{/if}
        </div>
        <p class="quiet small">{lib.teacher ? 'Your own shares go straight on the shelf.' : 'Your teacher checks everything before others can see it.'}</p>
      </div>
    </Frame>

    {#if lib.teacher}
      <Frame label="Waiting for you">
        {#if lib.queue.length === 0}<p class="quiet">Nothing to check.</p>{/if}
        {#each lib.queue as r (r.id)}
          <article>
            <header><b>{r.name}</b> <span class="quiet">by {r.author}</span><span class="tag">{r.reason === 'reported' ? 'Reported' : statusWord[r.status]}</span></header>
            <p>{r.about}</p>
            <p class="quiet small">{counts(r)}</p>
            {#if r.reports.length}<ul class="reports">{#each r.reports as rep, i (i)}<li>“{rep}”</li>{/each}</ul>{/if}
            <div class="acts">
              <Button small primary onclick={() => act(r.id, 'approve', {}, 'Approved.')}>Approve</Button>
              <input aria-label="Why {r.name} goes back" placeholder="Why it goes back" bind:value={reasons[r.id]} />
              <Button small disabled={!reasons[r.id]?.trim()} onclick={() => act(r.id, 'reject', { reason: reasons[r.id] }, 'Sent back with your reason.')}>Send back</Button>
            </div>
          </article>
        {/each}
      </Frame>
      <Frame label="New collection">
        <div class="form">
          <label>Title <input bind:value={coll.title} maxlength="60" /></label>
          <label>For <input bind:value={coll.about} maxlength="400" /></label>
          <Button small disabled={!coll.title.trim()} onclick={() => { void set(call('collection_create', { ...coll }), 'Collection made.'); coll = { title: '', about: '' }; }}>Make collection</Button>
        </div>
      </Frame>
    {/if}
  </div>
</div>
{/if}

<style>
  .library { display: grid; grid-template-columns: minmax(380px, 1fr) minmax(320px, 420px); gap: 16px; align-items: start; color: var(--text-primary); }
  .col { display: grid; gap: 16px; }
  article { padding: 8px 0 10px; border-bottom: 1px solid rgba(255, 255, 255, 0.08); }
  article:last-child { border-bottom: 0; }
  header { display: flex; gap: 8px; align-items: baseline; flex-wrap: wrap; }
  article p { margin: 4px 0; max-width: 64ch; }
  .tag { margin-left: auto; font-size: 12px; font-weight: 600; color: var(--status-warning); }
  .tag.approved { color: var(--status-good); }
  .acts { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; margin-top: 6px; }
  .rate { display: inline-flex; gap: 2px; align-items: center; }
  .rate > .quiet { margin-right: 4px; }
  .form { display: grid; gap: 8px; }
  label { display: grid; gap: 3px; font-size: 12px; color: var(--text-secondary); }
  label.tick { display: flex; gap: 6px; align-items: center; font-size: 13px; color: var(--text-primary); }
  fieldset { border: 1px solid rgba(255, 255, 255, 0.12); border-radius: 6px; padding: 6px 10px; display: grid; gap: 4px; }
  legend { font-size: 12px; color: var(--text-secondary); padding: 0 4px; }
  input, textarea, select { font: inherit; font-size: 14px; color: var(--text-primary); background: rgba(255, 255, 255, 0.06); border: 1px solid rgba(255, 255, 255, 0.18); border-radius: 6px; padding: 4px 6px; min-width: 0; }
  ul { list-style: none; padding: 0; margin: 4px 0; display: grid; gap: 4px; }
  .reports li { color: var(--text-secondary); font-size: 13px; }
  .quiet { color: var(--text-secondary); }
  .small { font-size: 12px; }
  .warn { color: var(--status-warning); }
  .note { color: var(--status-good); font-weight: 600; margin: 0 0 6px; }
</style>
