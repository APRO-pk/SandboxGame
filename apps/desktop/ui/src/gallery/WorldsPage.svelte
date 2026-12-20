<!-- The Worlds screen with saved data (worlds_fixture). URL: gallery.html?view=worlds&tab=solar (or rules, sky) -->
<script lang="ts">
  import WorldsScreen from '../worlds/WorldsScreen.svelte';
  import fixture from '../../tests/visual/fixtures/worlds.json';
  import v2 from '../../tests/visual/fixtures/v2.json';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'solar') as 'solar' | 'rules' | 'sky' | 'planets';
  const data = { ...fixture, planets: v2.planets } as unknown as NonNullable<import('svelte').ComponentProps<typeof WorldsScreen>['fixture']>;
</script>

<div class="page"><WorldsScreen initialTab={tab} fixture={data} onerror={() => {}} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
