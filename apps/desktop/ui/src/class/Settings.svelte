<!--
  Access settings: text size, reduced motion, captions, and whether the app
  may look for updates. Saved on this computer by the app.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import type { AccessSettings } from '../world/bridge';

  let {
    settings,
    onchange,
    onclose,
  }: { settings: AccessSettings; onchange: (s: AccessSettings) => void; onclose: () => void } = $props();

  const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.45, 1.6];
  const set = (change: Partial<AccessSettings>) => onchange({ ...settings, ...change });
</script>

<Panel title="Settings" solid>
  <label class="field">
    <span>Text size</span>
    <select value={settings.text_scale} onchange={(e) => set({ text_scale: Number((e.target as HTMLSelectElement).value) })}>
      {#each SIZES as s (s)}<option value={s}>{Math.round(s * 100)} %</option>{/each}
    </select>
  </label>
  <div class="toggles">
    <Button pressed={settings.reduced_motion} onclick={() => set({ reduced_motion: !settings.reduced_motion })}>Reduced motion</Button>
    <Button pressed={settings.captions} onclick={() => set({ captions: !settings.captions })}>Captions</Button>
    <Button pressed={settings.updates} onclick={() => set({ updates: !settings.updates })}>Look for updates</Button>
  </div>
  <p class="hint">
    Reduced motion skips the build animation and the moving title art. Captions show in words what the game would
    sound like. Updates are off unless your school turns them on.
  </p>
  <p class="hint">Every button works with the keyboard: Tab moves, Enter or Space presses.</p>
  <div class="actions"><Button onclick={onclose}>Close</Button></div>
</Panel>

<style>
  :global(:root) {
    /* An edge that shows on the light solid glass. */
    --solid-edge: rgba(20, 32, 46, 0.3);
  }
  .field {
    display: grid;
    gap: 2px;
    font-size: 13px;
  }
  .field span,
  .hint {
    color: var(--text-solid-secondary);
  }
  .toggles,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-block-start: 10px;
  }
  .hint {
    margin: 8px 0 0;
    font-size: 13px;
  }
  select {
    font: inherit;
    color: inherit;
    background: rgba(255, 255, 255, 0.85);
    border: 1px solid var(--solid-edge);
    border-radius: 6px;
    padding: 4px 8px;
  }
</style>
