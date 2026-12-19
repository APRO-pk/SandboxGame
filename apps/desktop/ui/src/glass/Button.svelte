<!--
  Glass button. Text, never colour alone, says what it does; `pressed` makes it
  a toggle (aria-pressed). Disabled buttons stay readable at the disabled tone.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    onclick,
    disabled = false,
    pressed,
    primary = false,
    label,
    children,
  }: {
    onclick?: () => void;
    disabled?: boolean;
    pressed?: boolean;
    primary?: boolean;
    /** Accessible name when the content is only an icon. */
    label?: string;
    children: Snippet;
  } = $props();
</script>

<button type="button" class={{ primary }} {disabled} aria-pressed={pressed} aria-label={label} {onclick}>
  {@render children()}
</button>

<style>
  button {
    font: inherit;
    color: inherit;
    background: transparent;
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 6px 12px;
    min-height: 32px;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.08);
  }
  button.primary {
    border-color: var(--glass-focus);
  }
  button[aria-pressed='true'] {
    background: rgba(86, 180, 233, 0.22);
    border-color: var(--glass-focus);
  }
  button:disabled {
    color: var(--text-disabled);
    border-style: dashed;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--glass-focus);
    outline-offset: 2px;
  }
</style>
