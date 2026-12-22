<!--
  A short explanation that shows on hover or keyboard focus, after a moment,
  and hides on Escape. The wrapped control is described by it for screen
  readers.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { text, open = $bindable(false), children }: { text: string; open?: boolean; children: Snippet } = $props();
  const id = `tip-${Math.random().toString(36).slice(2, 8)}`;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function show() {
    clearTimeout(timer);
    timer = setTimeout(() => (open = true), 400);
  }
  function hide() {
    clearTimeout(timer);
    open = false;
  }
</script>

<span
  class="wrap"
  aria-describedby={id}
  role="presentation"
  onpointerenter={show}
  onpointerleave={hide}
  onfocusin={show}
  onfocusout={hide}
  onkeydown={(e) => e.key === 'Escape' && hide()}
>
  {@render children()}
  <span {id} role="tooltip" class={['tip', 'panel', { open }]}>{text}</span>
</span>

<style>
  .wrap {
    position: relative;
    display: inline-block;
  }
  .tip {
    position: absolute;
    inset-block-start: calc(100% + 6px);
    inset-inline-start: 0;
    z-index: 10;
    inline-size: max-content;
    max-inline-size: 240px;
    padding: 6px 10px;
    border-radius: 6px;
    background: var(--glass-panel);
    box-shadow: inset 0 0 0 1px var(--glass-edge);
    color: var(--text-primary);
    font-size: 13px;
    /* Stay in the accessibility tree while closed (unlike visibility:hidden or
       display:none) so aria-describedby is announced on focus; hide only to the
       eye. */
    opacity: 0;
    pointer-events: none;
    transition: opacity 120ms ease-out;
  }
  .tip.open {
    opacity: 1;
  }
</style>
