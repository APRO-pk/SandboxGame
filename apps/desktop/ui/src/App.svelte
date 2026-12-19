<!-- Phase 0 placeholder HUD. The phase 1 spike puts the wgpu world under it. -->
<script lang="ts">
  import Panel from './glass/Panel.svelte';
</script>

<main>
  <div class="toolbar">
    <Panel title="Build">
      <button type="button">Parts</button>
      <button type="button">Stages</button>
      <button type="button" disabled>Launch</button>
    </Panel>
  </div>
</main>

<style>
  main {
    height: 100%;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    padding: 16px;
    box-sizing: border-box;
  }
  button {
    font: inherit;
    color: inherit;
    background: transparent;
    border: 1px solid var(--glass-edge);
    border-radius: 6px;
    padding: 6px 12px;
    margin-inline-end: 8px;
    cursor: pointer;
  }
  button:disabled {
    color: var(--text-disabled);
    cursor: default;
  }
</style>
