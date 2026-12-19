<!--
  A row of buttons. One stop on Tab; the arrow keys move between buttons, in
  reading order (so ArrowLeft goes forward in Urdu). Home and End jump.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  let { label, children }: { label: string; children: Snippet } = $props();
  let bar: HTMLElement;

  function buttons(): HTMLButtonElement[] {
    return [...bar.querySelectorAll('button')].filter((b) => !b.disabled);
  }

  // Only the active button is a Tab stop.
  function sync(active?: HTMLButtonElement) {
    const all = buttons();
    const current = active ?? all.find((b) => b.tabIndex === 0) ?? all[0];
    for (const b of bar.querySelectorAll('button')) b.tabIndex = b === current ? 0 : -1;
  }

  function keydown(e: KeyboardEvent) {
    const all = buttons();
    const i = all.indexOf(document.activeElement as HTMLButtonElement);
    if (i < 0) return;
    const rtl = getComputedStyle(bar).direction === 'rtl';
    const forward = rtl ? 'ArrowLeft' : 'ArrowRight';
    const back = rtl ? 'ArrowRight' : 'ArrowLeft';
    let next = i;
    if (e.key === forward) next = (i + 1) % all.length;
    else if (e.key === back) next = (i - 1 + all.length) % all.length;
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = all.length - 1;
    else return;
    e.preventDefault();
    sync(all[next]);
    all[next].focus();
  }

  $effect(() => {
    sync();
    const observer = new MutationObserver(() => sync());
    observer.observe(bar, { subtree: true, attributes: true, attributeFilter: ['disabled'], childList: true });
    return () => observer.disconnect();
  });
</script>

<div bind:this={bar} class="toolbar" role="toolbar" aria-label={label} tabindex="-1" onkeydown={keydown} onfocusin={(e) => sync(e.target as HTMLButtonElement)}>
  {@render children()}
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
