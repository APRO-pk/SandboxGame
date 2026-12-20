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
    small = false,
    label,
    children,
  }: {
    onclick?: () => void;
    disabled?: boolean;
    pressed?: boolean;
    primary?: boolean;
    /** A compact button for table rows. */
    small?: boolean;
    /** Accessible name when the content is only an icon. */
    label?: string;
    children: Snippet;
  } = $props();
</script>

<button type="button" class={{ primary, small }} {disabled} aria-pressed={pressed} aria-label={label} {onclick}>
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
  button.small {
    min-height: 24px;
    padding: 1px 10px;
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
  :global(.solid) button {
    border-color: rgba(20, 32, 46, 0.3);
  }
  :global(.solid) button.primary,
  :global(.solid) button[aria-pressed='true'] {
    border-color: var(--accent-blue);
  }
  /* On solid glass the disabled tone is too faint over a dark world; the
     dashed border says "disabled" instead. */
  :global(.solid) button:disabled {
    color: var(--text-solid-secondary);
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
