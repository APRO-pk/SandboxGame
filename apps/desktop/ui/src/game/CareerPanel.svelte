<!-- Career: run a space agency on contracts. Launches cost the rocket's price; met goals pay. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Readout from '../vehicles/Readout.svelte';
  import Button from '../glass/Button.svelte';
  import type { CareerView } from '../world/bridge';

  let { career, onstart, onaccept, onabandon, onend }:
    { career: CareerView | null; onstart: (n: string) => void; onaccept: (idea: string) => void; onabandon: () => void; onend: () => void } = $props();
  let agency = $state('');
  const levels = ['', 'Starter', 'Stretch', 'Expert'];
</script>

{#if !career}
  <Frame label="Start a career">
    <p class="why">Run your own space agency. You start with 600 000 credits. Every launch costs what its parts cost; each contract you finish pays a reward and earns reputation, which opens harder contracts.</p>
    <form class="row" onsubmit={(e) => { e.preventDefault(); onstart(agency); }}>
      <input aria-label="Agency name" placeholder="Agency name" bind:value={agency} maxlength="40" />
      <Button primary onclick={() => onstart(agency)}>Start</Button>
    </form>
  </Frame>
{:else}
  <div class="cols">
    <Frame label={career.agency}>
      <div class="readouts">
        <Readout label="Funds" value={career.funds} unit="credits" />
        <Readout label="Reputation" value={String(career.reputation)} />
        <Readout label="Level" value={levels[career.level]} />
        <Readout label="Launches" value={String(career.launches)} />
        <Readout label="Contracts done" value={String(career.completed)} />
      </div>
      {#if career.last}<p class="last">{career.last}</p>{/if}
      {#if career.bankrupt}<p class="bad">Not enough money left to launch. End this career and start again.</p>{/if}
      <div class="row"><Button onclick={onend}>End career</Button></div>
    </Frame>
    {#if career.active}
      <Frame label="Active contract">
        <p class="t">{career.active.title}</p>
        <p class="why">{career.active.brief}</p>
        <p class="pay">Pays {career.active.reward} credits · +{career.active.reputation} reputation</p>
        <div class="row"><Button onclick={() => career?.active && onaccept(career.active.idea)}>Go to the builder</Button><Button onclick={onabandon}>Give up</Button></div>
      </Frame>
    {:else}
      <Frame label="Contracts on offer">
        <ul>
          {#each career.offers as o (o.idea)}
            <li>
              <p class="t">{o.title} <span class="m">{levels[o.level]}</span></p>
              <p class="why">{o.brief}</p>
              <div class="row"><span class="pay">{o.reward} credits · +{o.reputation}</span><Button onclick={() => onaccept(o.idea)}>Accept</Button></div>
            </li>
          {/each}
        </ul>
      </Frame>
    {/if}
  </div>
{/if}

<style>
  .cols { display: grid; grid-template-columns: minmax(280px, 1fr) minmax(340px, 1.4fr); gap: 16px; align-items: start; }
  .readouts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .row { display: flex; gap: 8px; align-items: center; margin-top: 10px; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 14px; }
  p { margin: 0; }
  .t { font-weight: 600; font-size: 15px; }
  .m { font-size: 11px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-secondary); font-weight: 500; }
  .why { color: var(--text-secondary); font-size: 13px; max-width: 52ch; margin-top: 2px; }
  .pay { color: var(--status-good); font-size: 13px; font-weight: 600; flex: 1; }
  .last { margin-top: 12px; font-size: 13px; }
  .bad { margin-top: 8px; color: var(--status-critical); font-size: 13px; font-weight: 600; }
  input { font: inherit; color: var(--text-primary); background: rgba(4, 10, 20, 0.7); border: 1px solid rgba(140, 180, 230, 0.35); padding: 6px 8px; flex: 1; }
</style>
