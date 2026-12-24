<!--
  A handle that resizes the region beside it: drag it, or focus it and use
  the arrow keys (Shift for bigger steps), Home and End. Double-click puts
  the default size back.
-->
<script lang="ts">
  let {
    value = $bindable(),
    min,
    max,
    fallback,
    axis = 'x',
    invert = false,
    scale = 1,
    label,
  }: {
    value: number;
    min: number;
    max: number;
    fallback: number;
    /** x resizes a width, y a height. */
    axis?: 'x' | 'y';
    /** True when dragging toward the start makes the region bigger. */
    invert?: boolean;
    /** The page zoom (the text size), so a drag follows the pointer. */
    scale?: number;
    label: string;
  } = $props();

  let from: { at: number; value: number } | null = null;
  const clamp = (v: number) => Math.round(Math.min(max, Math.max(min, v)));

  function down(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    from = { at: axis === 'x' ? e.clientX : e.clientY, value };
    e.preventDefault();
  }
  function move(e: PointerEvent) {
    if (!from) return;
    const d = ((axis === 'x' ? e.clientX : e.clientY) - from.at) / scale;
    value = clamp(from.value + (invert ? -d : d));
  }
  function key(e: KeyboardEvent) {
    const step = e.shiftKey ? 48 : 16;
    const grow = axis === 'x' ? (invert ? 'ArrowLeft' : 'ArrowRight') : invert ? 'ArrowUp' : 'ArrowDown';
    const shrink = axis === 'x' ? (invert ? 'ArrowRight' : 'ArrowLeft') : invert ? 'ArrowDown' : 'ArrowUp';
    if (e.key === grow) value = clamp(value + step);
    else if (e.key === shrink) value = clamp(value - step);
    else if (e.key === 'Home') value = min;
    else if (e.key === 'End') value = max;
    else return;
    e.preventDefault();
  }
</script>

<!-- A focusable separator is a widget (WAI-ARIA window splitter): it takes keys. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={['splitter', axis]}
  role="separator"
  tabindex="0"
  aria-label={label}
  aria-orientation={axis === 'x' ? 'vertical' : 'horizontal'}
  aria-valuenow={value}
  aria-valuemin={min}
  aria-valuemax={max}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={() => (from = null)}
  onpointercancel={() => (from = null)}
  ondblclick={() => (value = clamp(fallback))}
  onkeydown={key}
></div>

<style>
  .splitter {
    pointer-events: auto;
    position: relative;
    z-index: 5;
    touch-action: none;
    background: transparent;
  }
  .splitter.x { inline-size: 8px; cursor: col-resize; margin-inline: -4px; }
  .splitter.y { block-size: 8px; cursor: row-resize; margin-block: -4px; }
  .splitter::after {
    content: '';
    position: absolute;
    background: var(--glass-edge);
    opacity: 0;
    transition: opacity 120ms ease-out;
  }
  .splitter.x::after { inset-block: 0; inset-inline-start: 3px; inline-size: 2px; }
  .splitter.y::after { inset-inline: 0; inset-block-start: 3px; block-size: 2px; }
  .splitter:hover::after,
  .splitter:focus-visible::after { opacity: 1; background: var(--glass-focus); }
  .splitter:focus-visible { outline: none; }
</style>
