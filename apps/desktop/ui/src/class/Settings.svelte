<!--
  Access settings: text size, reduced motion, captions, and whether the app
  may look for updates. Saved on this computer by the app.
-->
<script lang="ts">
  import Panel from '../glass/Panel.svelte';
  import Button from '../glass/Button.svelte';
  import type { AccessSettings } from '../world/bridge';
  import { i18n, t } from '../i18n/lang.svelte';

  let {
    settings,
    onchange,
    onclose,
  }: { settings: AccessSettings; onchange: (s: AccessSettings) => void; onclose: () => void } = $props();

  const SIZES = [0.8, 0.9, 1, 1.15, 1.3, 1.45, 1.6];
  const set = (change: Partial<AccessSettings>) => onchange({ ...settings, ...change });
</script>

<Panel title={t('settings.title')} solid>
  <label class="field">
    <span>{t('settings.language')}</span>
    <select value={settings.language} onchange={(e) => { const l = (e.target as HTMLSelectElement).value === 'ur' ? 'ur' : 'en'; i18n.lang = l; set({ language: l }); }}>
      <option value="en" lang="en">{t('settings.english')}</option>
      <option value="ur" lang="ur">{t('settings.urdu')}</option>
    </select>
  </label>
  <label class="field">
    <span>{t('settings.text_size')}</span>
    <select value={settings.text_scale} onchange={(e) => set({ text_scale: Number((e.target as HTMLSelectElement).value) })}>
      {#each SIZES as s (s)}<option value={s}>{Math.round(s * 100)} %</option>{/each}
    </select>
  </label>
  <div class="toggles">
    <Button pressed={settings.reduced_motion} onclick={() => set({ reduced_motion: !settings.reduced_motion })}>{t('settings.reduced_motion')}</Button>
    <Button pressed={settings.captions} onclick={() => set({ captions: !settings.captions })}>{t('settings.captions')}</Button>
    <Button pressed={settings.updates} onclick={() => set({ updates: !settings.updates })}>{t('settings.updates')}</Button>
  </div>
  <p class="hint">{t('settings.about')}</p>
  <p class="hint">{t('settings.keys')}</p>
  <div class="actions"><Button onclick={onclose}>{t('common.close')}</Button></div>
</Panel>

<style>
  :global(:root) {
    /* An edge that shows on the light solid glass. */
    --solid-edge: rgba(20, 32, 46, 0.3);
  }
  .field {
    margin-block-start: 8px;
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
