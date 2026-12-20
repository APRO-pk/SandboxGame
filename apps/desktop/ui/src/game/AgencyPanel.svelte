<!-- The classroom space agency: departments, role cards and design reviews.
     A design is cleared to launch only when every staffed department signs. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call, type AgencyState } from '../world/bridge';

  let { fixture = null, onerror }: { fixture?: AgencyState | null; onerror: (m: string) => void } = $props();

  // svelte-ignore state_referenced_locally
  let agency = $state<AgencyState | null>(fixture);
  let title = $state('');
  let reasons = $state<Record<number, string>>({});

  async function act(p: Promise<AgencyState | null>) {
    try {
      const a = await p;
      if (a) agency = a;
    } catch (e) { onerror(String(e)); }
  }
  onMount(() => { if (!fixture) void act(call('agency_state')); });
  const statusWord: Record<string, string> = { cleared: 'Cleared to launch', refused: 'Refused', waiting: 'Waiting' };
</script>

{#if agency}
  <div class="cols">
    <Frame label="Departments">
      <ul class="depts">
        {#each agency.departments as d (d.id)}
          <li class={{ mine: agency.department === d.id }}>
            <div class="head"><span class="t">{d.name}</span>
              {#if agency.department === d.id}<span class="you">Your department</span>{:else}<Button small onclick={() => void act(call('agency_join', { name: d.id }))}>Join</Button>{/if}
            </div>
            <p class="card">{d.card}</p>
            <p class="m">{d.members.length ? d.members.join(', ') : 'Nobody yet: it does not hold up reviews.'}</p>
          </li>
        {/each}
      </ul>
      <form class="send" onsubmit={(e) => { e.preventDefault(); void act(call('review_submit', { title })); title = ''; }}>
        <input bind:value={title} maxlength="60" placeholder="Name the design" aria-label="Design name" />
        <Button small primary disabled={!title.trim()} onclick={() => { void act(call('review_submit', { title })); title = ''; }}>Send the builder's craft for review</Button>
      </form>
    </Frame>

    <Frame label={`Design reviews · ${agency.reviews.length}`}>
      <ul class="reviews">
        {#each agency.reviews as r (r.id)}
          <li class={['review', r.status]}>
            <div class="head"><span class="t">{r.title}</span><span class={['badge', r.status]}>{statusWord[r.status]}</span></div>
            <p class="m">By {r.by} · {r.created} · design <code>{r.craft_hash}</code></p>
            {#if r.waiting.length}<p class="m">Waiting for: {r.waiting.join(', ')}</p>{/if}
            {#each r.signoffs as s, i (i)}
              <p class={['so', { no: !s.ok }]}>{s.ok ? '✓' : '✗'} {s.department} · {s.by}{s.reason ? `: ${s.reason}` : ''}</p>
            {/each}
            {#each r.evidence.filter((e) => e.department === agency?.department) as ev (ev.department)}
              <table>
                <tbody>
                  {#each ev.items as [label, value, ok] (label)}
                    <tr><td>{label}</td><td class="v">{value}</td><td class={ok ? 'ok' : 'bad'}>{ok ? 'In range' : 'Check'}</td></tr>
                  {/each}
                </tbody>
              </table>
            {/each}
            {#if agency.department}
              <div class="sign">
                <Button small onclick={() => void act(call('review_sign', { id: r.id, ok: true, reason: reasons[r.id] ?? '' }))}>Sign off</Button>
                <input bind:value={reasons[r.id]} maxlength="400" placeholder="Reason (needed to refuse)" aria-label={`Reason for ${r.title}`} />
                <Button small onclick={() => void act(call('review_sign', { id: r.id, ok: false, reason: reasons[r.id] ?? '' }))}>Refuse</Button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </Frame>
  </div>
{/if}

<style>
  .cols { display: grid; grid-template-columns: 1fr 1.3fr; gap: 16px; align-items: start; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  li { padding: 8px 10px; background: rgba(120, 170, 230, 0.05); border-left: 3px solid transparent; }
  .depts li.mine { border-left-color: var(--accent-sky-blue); background: rgba(120, 170, 230, 0.12); }
  .head { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .t { font-size: 14px; font-weight: 600; }
  .you { font-size: 12px; color: var(--accent-sky-blue); font-weight: 600; }
  .card { font-size: 13px; margin: 4px 0; color: var(--text-primary); }
  .m { font-size: 12px; color: var(--text-secondary); margin: 2px 0; }
  .send { display: flex; gap: 8px; margin-top: 12px; flex-wrap: wrap; }
  input { font: inherit; font-size: 13px; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 3px 6px; flex: 1; min-width: 140px; }
  .review.cleared { border-left-color: var(--status-good); }
  .review.refused { border-left-color: var(--status-critical); }
  .review.waiting { border-left-color: var(--status-warning); }
  .badge { font-size: 12px; font-weight: 600; }
  .badge.cleared { color: var(--status-good); }
  .badge.refused { color: var(--status-critical); }
  .badge.waiting { color: var(--status-warning); }
  .so { font-size: 13px; margin: 2px 0; }
  .so.no { color: var(--status-critical); }
  table { border-collapse: collapse; font-size: 13px; margin: 6px 0; }
  td { padding: 2px 10px 2px 0; }
  .v { font-variant-numeric: tabular-nums; }
  .ok { color: var(--status-good); font-weight: 600; }
  .bad { color: var(--status-warning); font-weight: 600; }
  .sign { display: flex; gap: 6px; margin-top: 6px; align-items: center; }
  code { font-family: var(--font-mono, ui-monospace, monospace); font-size: 12px; }
</style>
