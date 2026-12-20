<!-- The lab report: the flight's data table and graphs with the student's conclusion, saved as one page to print. -->
<script lang="ts">
  import Frame from '../vehicles/Frame.svelte';
  import Button from '../glass/Button.svelte';
  import { call } from '../world/bridge';

  let { flying, onerror }: { flying: boolean; onerror: (m: string) => void } = $props();
  let conclusion = $state('');
  let saved = $state('');

  async function save() {
    try {
      const w = await call('report_export', { conclusion });
      if (w) saved = w.path;
    } catch (e) {
      onerror(String(e));
    }
  }
</script>

<Frame label="Lab report from your last flight">
  <p class="sub">The page has a table of the flight every 10 seconds (height, speed, thrust, mass and the push of the air), graphs of height and speed, and your conclusion. Open it in a browser to print.</p>
  {#if !flying}<p class="warn">Launch a flight first: the report is made from the flight recorder.</p>{/if}
  <label>Conclusion <textarea rows="5" bind:value={conclusion} maxlength="4000" placeholder="What did you find, and what is your evidence?"></textarea></label>
  <div class="row"><Button primary disabled={!flying} onclick={save}>Save the report</Button></div>
  {#if saved}<p class="sub">Saved: {saved}</p>{/if}
</Frame>

<style>
  @import './fields.css';
  .sub { margin: 0 0 8px; font-size: 13px; color: var(--text-secondary); max-width: 70ch; overflow-wrap: anywhere; }
  .warn { margin: 0 0 8px; font-size: 13px; color: var(--status-warning); font-weight: 600; }
  label { display: grid; gap: 4px; font-size: 13px; color: var(--text-secondary); max-width: 70ch; }
  .row { display: flex; gap: 8px; margin-top: 12px; }
</style>
