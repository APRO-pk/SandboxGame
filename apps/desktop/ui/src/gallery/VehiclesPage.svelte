<!--
  The Vehicles screen with saved results from the desktop crate's
  vehicles_fixture test. URL: gallery.html?view=vehicles&tab=satellite
  (or docking, aircraft, rover)
-->
<script lang="ts">
  import VehiclesScreen from '../vehicles/VehiclesScreen.svelte';
  import fixture from '../../tests/visual/fixtures/vehicles.json';
  import v2 from '../../tests/visual/fixtures/v2.json';

  const tab = (new URLSearchParams(location.search).get('tab') ?? 'satellite') as 'satellite' | 'docking' | 'aircraft' | 'rover' | 'base';
  const data = fixture as unknown as NonNullable<import('svelte').ComponentProps<typeof VehiclesScreen>['fixture']>;
</script>

<div class="page"><VehiclesScreen initialTab={tab} lowDetail fixture={{ ...data, base: v2 as any }} onerror={() => {}} /></div>

<style>
  .page { position: absolute; top: 24px; left: 16px; right: 16px; }
</style>
