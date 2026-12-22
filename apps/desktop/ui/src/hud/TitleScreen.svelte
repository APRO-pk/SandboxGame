<!-- Title screen (reference 6): a calm 3D space scene with thin-line menu entries. -->
<script lang="ts">
  import Screen from './Screen.svelte';
  const menu = [
    ['BUILD', 'Assemble a craft from real parts'],
    ['FLY', 'Launch, orbit, land'],
    ['WORLDS', 'Planets, moons and their laws'],
    ['LABORATORY', 'Run reactions on the bench'],
    ['CLASSROOM', 'Missions, marks and the class'],
  ];
</script>

<Screen title="SANDBOX" sub={['A PHYSICS & CHEMISTRY SANDBOX', 'BUILD 0.1']} backdrop="/scenes/orbit.png">
  <nav class="menu">
    {#each menu as [name, desc], i (name)}
      <button class="entry" tabindex={i === 0 ? 0 : -1}>
        <span class="n">{name}</span>
        <span class="d">{desc}</span>
      </button>
    {/each}
  </nav>
  <div class="foot"><span>SELECT A DESTINATION</span><span class="mark">ORBITER 01 READY</span></div>
</Screen>

<style>
  .menu { position: absolute; inset-block-start: 36%; inset-inline-start: 10px; display: grid; gap: 2px; min-inline-size: 320px; }
  .entry {
    pointer-events: auto; display: grid; gap: 2px; text-align: start; cursor: pointer;
    background: rgba(7, 12, 21, 0.35); color: var(--text-primary);
    border: 0; border-block-end: 1px solid rgba(120, 150, 190, 0.25); padding: 9px 12px;
  }
  .entry:hover, .entry:focus-visible { background: rgba(10, 20, 34, 0.7); outline: none; }
  .entry:focus-visible { box-shadow: inset 0 0 0 1px var(--accent-sky-blue); }
  .n { font-size: 17px; font-weight: 400; letter-spacing: 0.1em; }
  .d { font-size: 11px; letter-spacing: 0.04em; color: var(--text-secondary); }
  .foot { position: absolute; inset-block-end: 12px; inset-inline-start: 12px; inset-inline-end: 12px; display: flex; justify-content: space-between; font-size: 11px; letter-spacing: 0.12em; color: var(--text-secondary); text-shadow: 0 1px 4px #05070b; }
  .foot .mark { color: var(--status-good); }
</style>
